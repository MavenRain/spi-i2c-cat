//! Multi-master I2C arbitration loss detection.
//!
//! A master loses arbitration when it tries to drive SDA HIGH
//! but another master is holding it LOW.

use rust_hdl::prelude::*;

/// Arbitration loss detector.
///
/// Compares what the master intends to drive on SDA with the
/// actual bus state.  If the master releases SDA (intends HIGH)
/// but the bus reads LOW, arbitration is lost.
#[derive(Clone, Debug, Default, LogicBlock)]
pub struct ArbitrationDetector {
    /// Clock input.
    pub clock: Signal<In, Clock>,
    /// What this master is driving on SDA (true = released/high).
    pub sda_intended: Signal<In, Bit>,
    /// Actual SDA bus state.
    pub sda_actual: Signal<In, Bit>,
    /// Whether SCL is high (arbitration only checked when SCL high).
    pub scl_high: Signal<In, Bit>,
    /// Whether the master is currently active on the bus.
    pub active: Signal<In, Bit>,
    /// Asserted when arbitration is lost.
    pub arbitration_lost: Signal<Out, Bit>,
    lost: DFF<Bit>,
}

impl Logic for ArbitrationDetector {
    fn update(&mut self) {
        self.lost.clock.next = self.clock.val();
        self.lost.d.next = self.lost.q.val();

        // Check arbitration: master wants SDA high but bus is low
        if self.active.val()
            && self.scl_high.val()
            && self.sda_intended.val()
            && !self.sda_actual.val()
        {
            self.lost.d.next = true;
        }

        // Clear when not active
        if !self.active.val() {
            self.lost.d.next = false;
        }

        self.arbitration_lost.next = self.lost.q.val();
    }
}
