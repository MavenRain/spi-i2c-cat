//! Project-wide error type.

use comp_cat_rs::collapse::free_category::FreeCategoryError;

/// Unified error type for all operations in this crate.
#[derive(Debug)]
pub enum Error {
    /// SPI protocol error.
    Spi(String),
    /// I2C protocol error.
    I2c(String),
    /// Free category graph construction error.
    Graph(FreeCategoryError),
    /// HDL simulation error.
    Simulation(String),
    /// I2C bus arbitration lost.
    ArbitrationLost,
    /// I2C address NACK (slave did not acknowledge).
    AddressNack { address: u8 },
    /// IO error.
    Io(std::io::Error),
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Spi(msg) => write!(f, "SPI error: {msg}"),
            Self::I2c(msg) => write!(f, "I2C error: {msg}"),
            Self::Graph(e) => write!(f, "graph error: {e}"),
            Self::Simulation(msg) => write!(f, "simulation error: {msg}"),
            Self::ArbitrationLost => write!(f, "I2C arbitration lost"),
            Self::AddressNack { address } => {
                write!(f, "I2C address NACK: {address:#04x}")
            }
            Self::Io(e) => write!(f, "IO error: {e}"),
        }
    }
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Io(e) => Some(e),
            Self::Graph(e) => Some(e),
            Self::Spi(_)
            | Self::I2c(_)
            | Self::Simulation(_)
            | Self::ArbitrationLost
            | Self::AddressNack { .. } => None,
        }
    }
}

impl From<std::io::Error> for Error {
    fn from(e: std::io::Error) -> Self {
        Self::Io(e)
    }
}

impl From<FreeCategoryError> for Error {
    fn from(e: FreeCategoryError) -> Self {
        Self::Graph(e)
    }
}
