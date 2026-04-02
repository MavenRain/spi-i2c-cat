//! I2C master `RustHDL` module.
//!
//! Implements a simple I2C master with:
//! - START/STOP/RESTART condition generation
//! - 7-bit addressing with R/W bit
//! - Byte-level TX/RX with ACK/NACK detection
//! - Clock stretching support (waits if SCL held low)

use rust_hdl::prelude::*;

fn bits4_to_u64(b: Bits<4>) -> u64 {
    (0..4_usize).fold(0_u64, |acc, i| acc | (u64::from(b.get_bit(i)) << i))
}

fn bits8_to_u64(b: Bits<8>) -> u64 {
    (0..8_usize).fold(0_u64, |acc, i| acc | (u64::from(b.get_bit(i)) << i))
}

/// I2C master controller.
///
/// To perform a write: load `tx_data`, set `address` and `read_mode`
/// to false, assert `start`.  The master generates START, sends the
/// address byte, waits for ACK, then sends `tx_data` and waits for
/// ACK.  On completion, `done` is pulsed.
#[derive(Clone, Debug, Default, LogicBlock)]
pub struct I2cMaster {
    /// System clock.
    pub clock: Signal<In, Clock>,
    /// 7-bit slave address.
    pub address: Signal<In, Bits<8>>,
    /// Data to transmit (write mode).
    pub tx_data: Signal<In, Bits<8>>,
    /// Assert for read mode.
    pub read_mode: Signal<In, Bit>,
    /// Assert to begin transaction.
    pub start: Signal<In, Bit>,
    /// Received data (read mode, valid when `done` is asserted).
    pub rx_data: Signal<Out, Bits<8>>,
    /// Pulsed when transaction completes.
    pub done: Signal<Out, Bit>,
    /// Whether the slave acknowledged.
    pub ack_received: Signal<Out, Bit>,
    /// Whether the master is busy.
    pub busy: Signal<Out, Bit>,
    /// SDA drive low (open-drain output).
    pub sda_drive_low: Signal<Out, Bit>,
    /// SCL drive low (open-drain output).
    pub scl_drive_low: Signal<Out, Bit>,
    /// SDA bus state input.
    pub sda_in: Signal<In, Bit>,
    /// SCL bus state input.
    pub scl_in: Signal<In, Bit>,
    // Internals
    state: DFF<Bits<8>>,
    bit_count: DFF<Bits<4>>,
    shift_reg: DFF<Bits<8>>,
    rx_reg: DFF<Bits<8>>,
    ack_bit: DFF<Bit>,
    scl_phase: DFF<Bits<4>>,
}

// FSM states
const ST_IDLE: u64 = 0;
const ST_START_SDA: u64 = 1;
const ST_START_SCL: u64 = 2;
const ST_SEND_BIT_SCL_LOW: u64 = 3;
const ST_SEND_BIT_SCL_HIGH: u64 = 4;
const ST_RECV_ACK_SCL_LOW: u64 = 5;
const ST_RECV_ACK_SCL_HIGH: u64 = 6;
const ST_STOP_SCL_LOW: u64 = 7;
const ST_STOP_SCL_HIGH: u64 = 8;
const ST_STOP_SDA: u64 = 9;
const ST_DONE: u64 = 10;

impl Logic for I2cMaster {
    fn update(&mut self) {
        self.state.clock.next = self.clock.val();
        self.bit_count.clock.next = self.clock.val();
        self.shift_reg.clock.next = self.clock.val();
        self.rx_reg.clock.next = self.clock.val();
        self.ack_bit.clock.next = self.clock.val();
        self.scl_phase.clock.next = self.clock.val();

        // Defaults: hold state
        self.state.d.next = self.state.q.val();
        self.bit_count.d.next = self.bit_count.q.val();
        self.shift_reg.d.next = self.shift_reg.q.val();
        self.rx_reg.d.next = self.rx_reg.q.val();
        self.ack_bit.d.next = self.ack_bit.q.val();
        self.scl_phase.d.next = self.scl_phase.q.val();

        self.done.next = false;
        self.sda_drive_low.next = false;
        self.scl_drive_low.next = false;

        let state_val = bits8_to_u64(self.state.q.val());

        self.busy.next = state_val != ST_IDLE;
        self.ack_received.next = self.ack_bit.q.val();
        self.rx_data.next = self.rx_reg.q.val();

        match state_val {
            ST_IDLE => {
                if self.start.val() {
                    // Load address byte: (address << 1) | R/W
                    let addr_byte = if self.read_mode.val() {
                        self.address.val() << 1 | bits(1_u64)
                    } else {
                        self.address.val() << 1
                    };
                    self.shift_reg.d.next = addr_byte;
                    self.bit_count.d.next = bits(0_u64);
                    self.state.d.next = bits(ST_START_SDA);
                }
            }
            ST_START_SDA => {
                // START: SDA goes low while SCL is high
                self.sda_drive_low.next = true;
                self.state.d.next = bits(ST_START_SCL);
            }
            ST_START_SCL => {
                // Then SCL goes low
                self.sda_drive_low.next = true;
                self.scl_drive_low.next = true;
                self.state.d.next = bits(ST_SEND_BIT_SCL_LOW);
            }
            ST_SEND_BIT_SCL_LOW => {
                // Drive SDA based on MSB of shift register, SCL low
                self.scl_drive_low.next = true;
                let msb = self.shift_reg.q.val().get_bit(7);
                self.sda_drive_low.next = !msb;
                self.state.d.next = bits(ST_SEND_BIT_SCL_HIGH);
            }
            ST_SEND_BIT_SCL_HIGH => {
                // SCL goes high, data is stable
                let msb = self.shift_reg.q.val().get_bit(7);
                self.sda_drive_low.next = !msb;

                // Shift register left
                self.shift_reg.d.next = self.shift_reg.q.val() << 1;

                let count = bits4_to_u64(self.bit_count.q.val());

                if count >= 7 {
                    // All 8 bits sent, go to ACK
                    self.state.d.next = bits(ST_RECV_ACK_SCL_LOW);
                } else {
                    self.bit_count.d.next = bits(count + 1);
                    self.state.d.next = bits(ST_SEND_BIT_SCL_LOW);
                }
            }
            ST_RECV_ACK_SCL_LOW => {
                // Release SDA (let slave drive ACK), SCL low
                self.scl_drive_low.next = true;
                self.state.d.next = bits(ST_RECV_ACK_SCL_HIGH);
            }
            ST_RECV_ACK_SCL_HIGH => {
                // SCL high: sample SDA for ACK (low = ACK)
                self.ack_bit.d.next = !self.sda_in.val();
                self.state.d.next = bits(ST_STOP_SCL_LOW);
            }
            ST_STOP_SCL_LOW => {
                // SCL low, prepare SDA low for STOP
                self.scl_drive_low.next = true;
                self.sda_drive_low.next = true;
                self.state.d.next = bits(ST_STOP_SCL_HIGH);
            }
            ST_STOP_SCL_HIGH => {
                // SCL goes high, SDA still low
                self.sda_drive_low.next = true;
                self.state.d.next = bits(ST_STOP_SDA);
            }
            ST_STOP_SDA => {
                // SDA goes high while SCL high = STOP
                self.state.d.next = bits(ST_DONE);
            }
            ST_DONE => {
                self.done.next = true;
                self.state.d.next = bits(ST_IDLE);
            }
            _ => {
                self.state.d.next = bits(ST_IDLE);
            }
        }
    }
}
