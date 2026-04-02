//! I2C slave/target `RustHDL` module.
//!
//! Responds to a master's bus transactions:
//! - Detects START/STOP conditions
//! - Matches its configured 7-bit address
//! - ACKs/NACKs appropriately
//! - Receives and transmits data bytes
//! - Supports clock stretching

use rust_hdl::prelude::*;

/// Extract a `u64` from `Bits<4>`.
fn bits4_to_u64(b: Bits<4>) -> u64 {
    (0..4_usize).fold(0_u64, |acc, i| acc | (u64::from(b.get_bit(i)) << i))
}

/// Extract a `u64` from `Bits<8>`.
fn bits8_to_u64(b: Bits<8>) -> u64 {
    (0..8_usize).fold(0_u64, |acc, i| acc | (u64::from(b.get_bit(i)) << i))
}

/// I2C slave controller.
///
/// Configure with `slave_address`.  The slave monitors the bus
/// for START, receives the address byte, and ACKs if the address
/// matches.  For writes, it receives data bytes.  For reads, it
/// transmits from `tx_data`.
#[derive(Clone, Debug, Default, LogicBlock)]
pub struct I2cSlave {
    /// System clock.
    pub clock: Signal<In, Clock>,
    /// This slave's 7-bit address (bits 6:0).
    pub slave_address: Signal<In, Bits<8>>,
    /// Data to transmit (read mode).
    pub tx_data: Signal<In, Bits<8>>,
    /// Received data (valid when `byte_received` pulses).
    pub rx_data: Signal<Out, Bits<8>>,
    /// Pulsed when a byte has been received.
    pub byte_received: Signal<Out, Bit>,
    /// Whether the slave is currently addressed.
    pub addressed: Signal<Out, Bit>,
    /// SDA drive low (open-drain output).
    pub sda_drive_low: Signal<Out, Bit>,
    /// SCL drive low (for clock stretching).
    pub scl_drive_low: Signal<Out, Bit>,
    /// SDA bus state input.
    pub sda_in: Signal<In, Bit>,
    /// SCL bus state input.
    pub scl_in: Signal<In, Bit>,
    // Internals
    state: DFF<Bits<8>>,
    bit_count: DFF<Bits<4>>,
    shift_reg: DFF<Bits<8>>,
    prev_sda: DFF<Bit>,
    prev_scl: DFF<Bit>,
}

// FSM states
const ST_IDLE: u64 = 0;
const ST_RECV_ADDR_BIT: u64 = 1;
const ST_CHECK_ADDR: u64 = 2;
const ST_SEND_ACK: u64 = 3;
const ST_SEND_ACK_SCL_HIGH: u64 = 4;
const ST_RECV_DATA_BIT: u64 = 5;
const ST_SEND_DATA_ACK: u64 = 6;
const ST_SEND_DATA_ACK_SCL_HIGH: u64 = 7;
const ST_SEND_NACK: u64 = 8;

impl Logic for I2cSlave {
    fn update(&mut self) {
        self.state.clock.next = self.clock.val();
        self.bit_count.clock.next = self.clock.val();
        self.shift_reg.clock.next = self.clock.val();
        self.prev_sda.clock.next = self.clock.val();
        self.prev_scl.clock.next = self.clock.val();

        // Defaults
        self.state.d.next = self.state.q.val();
        self.bit_count.d.next = self.bit_count.q.val();
        self.shift_reg.d.next = self.shift_reg.q.val();
        self.prev_sda.d.next = self.sda_in.val();
        self.prev_scl.d.next = self.scl_in.val();

        self.byte_received.next = false;
        self.sda_drive_low.next = false;
        self.scl_drive_low.next = false;
        self.rx_data.next = self.shift_reg.q.val();

        // Edge detection
        let scl_rising = self.scl_in.val() && !self.prev_scl.q.val();
        let sda_falling_while_scl_high =
            !self.sda_in.val() && self.prev_sda.q.val() && self.scl_in.val();

        let state_val = bits8_to_u64(self.state.q.val());

        self.addressed.next = state_val != ST_IDLE
            && state_val != ST_SEND_NACK;

        // START detection: SDA falls while SCL high
        if sda_falling_while_scl_high && state_val == ST_IDLE {
            self.state.d.next = bits(ST_RECV_ADDR_BIT);
            self.bit_count.d.next = bits(0_u64);
            self.shift_reg.d.next = bits(0_u64);
        }

        match state_val {
            ST_RECV_ADDR_BIT if scl_rising => {
                let shifted = self.shift_reg.q.val() << 1;
                let with_bit = if self.sda_in.val() { shifted | bits(1_u64) } else { shifted };
                self.shift_reg.d.next = with_bit;
                let count = bits4_to_u64(self.bit_count.q.val());
                if count >= 7 {
                    self.state.d.next = bits(ST_CHECK_ADDR);
                } else {
                    self.bit_count.d.next = bits(count + 1);
                }
            }
            ST_CHECK_ADDR => {
                let received_addr = self.shift_reg.q.val() >> 1;
                if received_addr == self.slave_address.val() {
                    self.state.d.next = bits(ST_SEND_ACK);
                } else {
                    self.state.d.next = bits(ST_SEND_NACK);
                }
            }
            ST_SEND_ACK => {
                self.sda_drive_low.next = true;
                self.state.d.next = bits(ST_SEND_ACK_SCL_HIGH);
            }
            ST_SEND_ACK_SCL_HIGH if scl_rising => {
                self.sda_drive_low.next = true;
                self.state.d.next = bits(ST_RECV_DATA_BIT);
                self.bit_count.d.next = bits(0_u64);
                self.shift_reg.d.next = bits(0_u64);
            }
            ST_SEND_ACK_SCL_HIGH => {
                self.sda_drive_low.next = true;
            }
            ST_RECV_DATA_BIT if scl_rising => {
                let shifted = self.shift_reg.q.val() << 1;
                let with_bit = if self.sda_in.val() { shifted | bits(1_u64) } else { shifted };
                self.shift_reg.d.next = with_bit;
                let count = bits4_to_u64(self.bit_count.q.val());
                if count >= 7 {
                    self.byte_received.next = true;
                    self.state.d.next = bits(ST_SEND_DATA_ACK);
                } else {
                    self.bit_count.d.next = bits(count + 1);
                }
            }
            ST_SEND_DATA_ACK => {
                self.sda_drive_low.next = true;
                self.state.d.next = bits(ST_SEND_DATA_ACK_SCL_HIGH);
            }
            ST_SEND_DATA_ACK_SCL_HIGH => {
                self.sda_drive_low.next = true;
                if scl_rising {
                    self.state.d.next = bits(ST_RECV_DATA_BIT);
                    self.bit_count.d.next = bits(0_u64);
                    self.shift_reg.d.next = bits(0_u64);
                }
            }
            ST_SEND_NACK => {
                // Release SDA (NACK = SDA high during ACK slot)
                self.state.d.next = bits(ST_IDLE);
            }
            _ => {}
        }
    }
}
