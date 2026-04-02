//! I2C bus signal types for `RustHDL`.
//!
//! I2C uses open-drain signals: each participant can only pull
//! a line LOW.  The bus value is the wired-AND of all participants.

use rust_hdl::prelude::*;

/// I2C bus driver interface (master or slave).
///
/// Each participant drives `sda_drive_low` and `scl_drive_low`
/// to pull the respective lines LOW.  The bus resolves the actual
/// line state via wired-AND.
#[derive(Clone, Debug, Default, LogicBlock)]
pub struct I2cBusDriver {
    /// Assert to pull SDA low (open-drain).
    pub sda_drive_low: Signal<Out, Bit>,
    /// Assert to pull SCL low (open-drain).
    pub scl_drive_low: Signal<Out, Bit>,
    /// Sampled SDA line state (from bus resolver).
    pub sda_in: Signal<In, Bit>,
    /// Sampled SCL line state (from bus resolver).
    pub scl_in: Signal<In, Bit>,
}

impl Logic for I2cBusDriver {
    fn update(&mut self) {}
}
