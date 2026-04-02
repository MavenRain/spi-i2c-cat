//! I2C bus conditions and direction.

/// I2C bus conditions.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum I2cCondition {
    /// START: SDA falls while SCL is high.
    Start,
    /// STOP: SDA rises while SCL is high.
    Stop,
    /// Repeated START: another START without an intervening STOP.
    Restart,
}

/// Direction of an I2C data transfer.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum I2cDirection {
    /// Master writes to slave.
    Write,
    /// Master reads from slave.
    Read,
}

impl std::fmt::Display for I2cCondition {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Start => write!(f, "START"),
            Self::Stop => write!(f, "STOP"),
            Self::Restart => write!(f, "RESTART"),
        }
    }
}

impl std::fmt::Display for I2cDirection {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Write => write!(f, "WRITE"),
            Self::Read => write!(f, "READ"),
        }
    }
}
