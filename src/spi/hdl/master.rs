//! SPI master `RustHDL` module.
//!
//! Implements a simple SPI master with:
//! - Configurable clock divider
//! - All four SPI modes (CPOL/CPHA)
//! - 8-bit transfers
//! - Single chip select

use rust_hdl::prelude::*;

use crate::spi::hdl::clock_gen::SpiClockGen;
use crate::spi::hdl::shift_register::ShiftRegister8;

fn bits4_to_u64(b: Bits<4>) -> u64 {
    (0..4_usize).fold(0_u64, |acc, i| acc | (u64::from(b.get_bit(i)) << i))
}

/// SPI master controller.
///
/// Start a transfer by loading `tx_data`, asserting `start`.
/// The master asserts CS#, clocks out 8 bits on MOSI while
/// clocking in 8 bits from MISO, then deasserts CS# and
/// pulses `done`.
#[derive(Clone, Debug, Default, LogicBlock)]
pub struct SpiMaster {
    /// System clock.
    pub clock: Signal<In, Clock>,
    /// Data to transmit.
    pub tx_data: Signal<In, Bits<8>>,
    /// Assert to begin a transfer.
    pub start: Signal<In, Bit>,
    /// Clock polarity configuration.
    pub cpol: Signal<In, Bit>,
    /// Clock phase configuration.
    pub cpha: Signal<In, Bit>,
    /// Clock divider half-period (system clock cycles).
    pub divider: Signal<In, Bits<16>>,
    /// Received data (valid when `done` is asserted).
    pub rx_data: Signal<Out, Bits<8>>,
    /// Pulsed when transfer completes.
    pub done: Signal<Out, Bit>,
    /// MOSI output.
    pub mosi: Signal<Out, Bit>,
    /// MISO input.
    pub miso: Signal<In, Bit>,
    /// Serial clock output.
    pub sclk: Signal<Out, Bit>,
    /// Chip select (active low).
    pub cs_n: Signal<Out, Bit>,
    /// Whether the master is currently busy.
    pub busy: Signal<Out, Bit>,
    // Internals
    tx_shift: ShiftRegister8,
    rx_shift: ShiftRegister8,
    clk_gen: SpiClockGen,
    bit_count: DFF<Bits<4>>,
    state: DFF<Bits<4>>,
}

// FSM states (encoded as Bits<4> values)
const STATE_IDLE: u64 = 0;
const STATE_LOAD: u64 = 1;
const STATE_ACTIVE: u64 = 2;
const STATE_DONE: u64 = 3;

impl Logic for SpiMaster {
    fn update(&mut self) {
        // Clock sub-blocks
        self.tx_shift.clock.next = self.clock.val();
        self.rx_shift.clock.next = self.clock.val();
        self.clk_gen.clock.next = self.clock.val();
        self.bit_count.clock.next = self.clock.val();
        self.state.clock.next = self.clock.val();

        // Defaults
        self.done.next = false;
        self.tx_shift.load.next = false;
        self.tx_shift.shift.next = false;
        self.tx_shift.serial_in.next = false;
        self.tx_shift.data_in.next = bits(0_u64);
        self.rx_shift.load.next = false;
        self.rx_shift.shift.next = false;
        self.rx_shift.serial_in.next = self.miso.val();
        self.rx_shift.data_in.next = bits(0_u64);
        self.clk_gen.cpol.next = self.cpol.val();
        self.clk_gen.divider.next = self.divider.val();
        self.clk_gen.active.next = false;
        self.state.d.next = self.state.q.val();
        self.bit_count.d.next = self.bit_count.q.val();

        // Outputs
        self.mosi.next = self.tx_shift.serial_out.val();
        self.sclk.next = self.clk_gen.sclk.val();
        self.rx_data.next = self.rx_shift.data_out.val();

        let state_val = bits4_to_u64(self.state.q.val());

        // CS# is low when not idle
        self.cs_n.next = state_val == STATE_IDLE;
        self.busy.next = state_val != STATE_IDLE;

        match state_val {
            STATE_IDLE => {
                if self.start.val() {
                    self.tx_shift.data_in.next = self.tx_data.val();
                    self.tx_shift.load.next = true;
                    self.state.d.next = bits(STATE_LOAD);
                }
            }
            STATE_LOAD => {
                // One cycle for CS# setup time
                self.state.d.next = bits(STATE_ACTIVE);
                self.bit_count.d.next = bits(0_u64);
            }
            STATE_ACTIVE => {
                self.clk_gen.active.next = true;

                // Sample on the appropriate edge based on CPHA
                let sample_edge = if self.cpha.val() {
                    self.clk_gen.falling_edge.val()
                } else {
                    self.clk_gen.rising_edge.val()
                };

                let drive_edge = if self.cpha.val() {
                    self.clk_gen.rising_edge.val()
                } else {
                    self.clk_gen.falling_edge.val()
                };

                if sample_edge {
                    self.rx_shift.shift.next = true;
                }

                if drive_edge {
                    self.tx_shift.shift.next = true;

                    let count = bits4_to_u64(self.bit_count.q.val());

                    if count >= 7 {
                        self.state.d.next = bits(STATE_DONE);
                    } else {
                        self.bit_count.d.next = bits(count + 1);
                    }
                }
            }
            STATE_DONE => {
                self.done.next = true;
                self.state.d.next = bits(STATE_IDLE);
            }
            _ => {
                self.state.d.next = bits(STATE_IDLE);
            }
        }
    }
}
