//! SCLK generator for SPI master.
//!
//! Divides the system clock by a configurable ratio to produce
//! the SPI serial clock.  Supports all four SPI modes via
//! configurable idle polarity.

use rust_hdl::prelude::*;

/// SPI clock generator.
///
/// Produces a divided clock output with configurable polarity.
/// The `active` signal gates clock generation; when deasserted,
/// the output holds at the idle level determined by `cpol`.
///
/// The `divider` input sets the half-period in system clock cycles.
/// The SPI clock period is `2 * divider` system clocks.
#[derive(Clone, Debug, Default, LogicBlock)]
pub struct SpiClockGen {
    /// System clock input.
    pub clock: Signal<In, Clock>,
    /// Assert to enable clock generation.
    pub active: Signal<In, Bit>,
    /// Clock polarity: false = idle low, true = idle high.
    pub cpol: Signal<In, Bit>,
    /// Clock divider half-period (in system clock cycles).
    pub divider: Signal<In, Bits<16>>,
    /// The generated SPI clock output.
    pub sclk: Signal<Out, Bit>,
    /// Asserted on the rising edge of the internal divider.
    pub rising_edge: Signal<Out, Bit>,
    /// Asserted on the falling edge of the internal divider.
    pub falling_edge: Signal<Out, Bit>,
    counter: DFF<Bits<16>>,
    clock_state: DFF<Bit>,
}

impl Logic for SpiClockGen {
    fn update(&mut self) {
        self.counter.clock.next = self.clock.val();
        self.clock_state.clock.next = self.clock.val();

        // Defaults
        self.rising_edge.next = false;
        self.falling_edge.next = false;
        self.counter.d.next = self.counter.q.val();
        self.clock_state.d.next = self.clock_state.q.val();

        if self.active.val() {
            let next_count = self.counter.q.val() + 1;

            if next_count >= self.divider.val() {
                self.counter.d.next = bits(0_u64);
                let new_state = !self.clock_state.q.val();
                self.clock_state.d.next = new_state;

                if new_state {
                    self.rising_edge.next = true;
                } else {
                    self.falling_edge.next = true;
                }
            } else {
                self.counter.d.next = next_count;
            }
        } else {
            self.counter.d.next = bits(0_u64);
            self.clock_state.d.next = self.cpol.val();
        }

        self.sclk.next = self.clock_state.q.val() ^ self.cpol.val();
    }
}
