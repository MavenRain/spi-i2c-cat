//! SPI slave `RustHDL` module.
//!
//! Responds to a master's clock and chip select, shifting data
//! in on MOSI and out on MISO.

use rust_hdl::prelude::*;

use crate::spi::hdl::shift_register::ShiftRegister8;

fn bits4_to_u64(b: Bits<4>) -> u64 {
    (0..4_usize).fold(0_u64, |acc, i| acc | (u64::from(b.get_bit(i)) << i))
}

/// SPI slave controller.
///
/// When CS# goes low, the slave loads `tx_data` into its shift
/// register and begins clocking data.  After 8 bits, `done` is
/// pulsed and `rx_data` contains the received byte.
#[derive(Clone, Debug, Default, LogicBlock)]
pub struct SpiSlave {
    /// System clock (for synchronization).
    pub clock: Signal<In, Clock>,
    /// Data to transmit to the master.
    pub tx_data: Signal<In, Bits<8>>,
    /// Received data (valid when `done` is asserted).
    pub rx_data: Signal<Out, Bits<8>>,
    /// Pulsed when 8 bits have been exchanged.
    pub done: Signal<Out, Bit>,
    /// MOSI input from master.
    pub mosi: Signal<In, Bit>,
    /// MISO output to master.
    pub miso: Signal<Out, Bit>,
    /// Serial clock input from master.
    pub sclk: Signal<In, Bit>,
    /// Chip select input (active low).
    pub cs_n: Signal<In, Bit>,
    /// Clock polarity configuration.
    pub cpol: Signal<In, Bit>,
    /// Clock phase configuration.
    pub cpha: Signal<In, Bit>,
    // Internals
    tx_shift: ShiftRegister8,
    rx_shift: ShiftRegister8,
    bit_count: DFF<Bits<4>>,
    prev_sclk: DFF<Bit>,
    prev_cs_n: DFF<Bit>,
    active: DFF<Bit>,
}

impl Logic for SpiSlave {
    fn update(&mut self) {
        self.tx_shift.clock.next = self.clock.val();
        self.rx_shift.clock.next = self.clock.val();
        self.bit_count.clock.next = self.clock.val();
        self.prev_sclk.clock.next = self.clock.val();
        self.prev_cs_n.clock.next = self.clock.val();
        self.active.clock.next = self.clock.val();

        // Defaults
        self.done.next = false;
        self.tx_shift.load.next = false;
        self.tx_shift.shift.next = false;
        self.tx_shift.serial_in.next = false;
        self.tx_shift.data_in.next = self.tx_data.val();
        self.rx_shift.load.next = false;
        self.rx_shift.shift.next = false;
        self.rx_shift.serial_in.next = self.mosi.val();
        self.rx_shift.data_in.next = bits(0_u64);
        self.bit_count.d.next = self.bit_count.q.val();
        self.active.d.next = self.active.q.val();

        // Track previous SCLK and CS# for edge detection
        self.prev_sclk.d.next = self.sclk.val();
        self.prev_cs_n.d.next = self.cs_n.val();

        // Edge detection
        let sclk_rising = self.sclk.val() && !self.prev_sclk.q.val();
        let sclk_falling = !self.sclk.val() && self.prev_sclk.q.val();
        let cs_falling = !self.cs_n.val() && self.prev_cs_n.q.val();

        // Outputs
        self.miso.next = self.tx_shift.serial_out.val();
        self.rx_data.next = self.rx_shift.data_out.val();

        // CS# falling edge: load TX data, reset counter
        if cs_falling {
            self.tx_shift.load.next = true;
            self.bit_count.d.next = bits(0_u64);
            self.active.d.next = true;
        }

        // CS# high: deactivate
        if self.cs_n.val() {
            self.active.d.next = false;
        }

        if self.active.q.val() && !self.cs_n.val() {
            // Determine sample and drive edges based on CPHA
            let sample_edge = if self.cpha.val() {
                sclk_falling
            } else {
                sclk_rising
            };
            let drive_edge = if self.cpha.val() {
                sclk_rising
            } else {
                sclk_falling
            };

            if sample_edge {
                self.rx_shift.shift.next = true;
            }

            if drive_edge {
                self.tx_shift.shift.next = true;

                let count = bits4_to_u64(self.bit_count.q.val());

                if count >= 7 {
                    self.done.next = true;
                    self.bit_count.d.next = bits(0_u64);
                } else {
                    self.bit_count.d.next = bits(count + 1);
                }
            }
        }
    }
}
