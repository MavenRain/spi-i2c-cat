//! Behavioral wired-AND open-drain I2C bus model.
//!
//! On a real I2C bus, SDA and SCL are open-drain with pull-up
//! resistors.  Each participant can only pull a line LOW; the
//! line is HIGH when no participant pulls it down.  This is a
//! wired-AND: the bus value is the AND of all participants'
//! drive states.

/// State of one I2C bus participant's drive outputs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct I2cDriveState {
    sda_low: bool,
    scl_low: bool,
}

impl I2cDriveState {
    /// Not driving either line (both released high).
    pub const IDLE: Self = Self {
        sda_low: false,
        scl_low: false,
    };

    /// Create a new drive state.
    #[must_use]
    pub fn new(sda_low: bool, scl_low: bool) -> Self {
        Self { sda_low, scl_low }
    }

    /// Whether this participant is pulling SDA low.
    #[must_use]
    pub fn sda_low(self) -> bool {
        self.sda_low
    }

    /// Whether this participant is pulling SCL low.
    #[must_use]
    pub fn scl_low(self) -> bool {
        self.scl_low
    }
}

/// The resolved state of the I2C bus lines.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct I2cBusState {
    sda: bool,
    scl: bool,
}

impl I2cBusState {
    /// Both lines high (idle).
    pub const IDLE: Self = Self {
        sda: true,
        scl: true,
    };

    /// The SDA line state (true = high, false = low).
    #[must_use]
    pub fn sda(self) -> bool {
        self.sda
    }

    /// The SCL line state (true = high, false = low).
    #[must_use]
    pub fn scl(self) -> bool {
        self.scl
    }
}

/// Resolve the bus state from multiple participants' drive states.
///
/// Wired-AND: a line is HIGH only if no participant pulls it LOW.
///
/// # Examples
///
/// ```
/// use spi_i2c_cat::i2c::sim::bus_model::{I2cDriveState, resolve_bus};
///
/// // No one driving: both lines high
/// let idle = resolve_bus(&[I2cDriveState::IDLE, I2cDriveState::IDLE]);
/// assert!(idle.sda());
/// assert!(idle.scl());
///
/// // One participant pulls SDA low
/// let sda_low = resolve_bus(&[
///     I2cDriveState::new(true, false),
///     I2cDriveState::IDLE,
/// ]);
/// assert!(!sda_low.sda());
/// assert!(sda_low.scl());
/// ```
#[must_use]
pub fn resolve_bus(participants: &[I2cDriveState]) -> I2cBusState {
    let any_sda_low = participants.iter().any(|p| p.sda_low);
    let any_scl_low = participants.iter().any(|p| p.scl_low);
    I2cBusState {
        sda: !any_sda_low,
        scl: !any_scl_low,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn idle_bus_is_high() {
        let bus = resolve_bus(&[I2cDriveState::IDLE]);
        assert!(bus.sda());
        assert!(bus.scl());
    }

    #[test]
    fn one_pulls_sda_low() {
        let bus = resolve_bus(&[
            I2cDriveState::new(true, false),
            I2cDriveState::IDLE,
        ]);
        assert!(!bus.sda());
        assert!(bus.scl());
    }

    #[test]
    fn both_pull_scl_low() {
        let bus = resolve_bus(&[
            I2cDriveState::new(false, true),
            I2cDriveState::new(false, true),
        ]);
        assert!(bus.sda());
        assert!(!bus.scl());
    }

    #[test]
    fn empty_participants_is_idle() {
        let bus = resolve_bus(&[]);
        assert!(bus.sda());
        assert!(bus.scl());
    }
}
