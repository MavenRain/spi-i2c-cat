//! Open-drain bus resolver `RustHDL` module.
//!
//! Resolves two participants' open-drain drive signals into
//! the actual bus state via wired-AND logic.

use rust_hdl::prelude::*;

/// Two-participant open-drain bus resolver.
///
/// Implements the wired-AND: a line is HIGH only if neither
/// participant pulls it LOW.
#[derive(Clone, Debug, Default, LogicBlock)]
pub struct OpenDrainBus {
    /// Participant A: pull SDA low.
    pub a_sda_low: Signal<In, Bit>,
    /// Participant A: pull SCL low.
    pub a_scl_low: Signal<In, Bit>,
    /// Participant B: pull SDA low.
    pub b_sda_low: Signal<In, Bit>,
    /// Participant B: pull SCL low.
    pub b_scl_low: Signal<In, Bit>,
    /// Resolved SDA line state.
    pub sda: Signal<Out, Bit>,
    /// Resolved SCL line state.
    pub scl: Signal<Out, Bit>,
}

impl Logic for OpenDrainBus {
    fn update(&mut self) {
        // Wired-AND: line is HIGH only if no one pulls it LOW
        self.sda.next = !self.a_sda_low.val() && !self.b_sda_low.val();
        self.scl.next = !self.a_scl_low.val() && !self.b_scl_low.val();
    }
}
