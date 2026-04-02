//! `Io`-wrapped behavioral SPI simulation.

use comp_cat_rs::effect::io::Io;

use crate::error::Error;
use crate::spi::mode::SpiMode;
use crate::spi::sim::golden::{SpiSimResult, spi_loopback_golden};

/// Configuration for an SPI behavioral simulation.
#[derive(Debug, Clone)]
pub struct SpiSimConfig {
    master_tx: Vec<u8>,
    slave_tx: Vec<u8>,
    mode: SpiMode,
}

impl SpiSimConfig {
    /// Create a new SPI simulation config.
    #[must_use]
    pub fn new(master_tx: Vec<u8>, slave_tx: Vec<u8>, mode: SpiMode) -> Self {
        Self {
            master_tx,
            slave_tx,
            mode,
        }
    }

    /// The master's TX data.
    #[must_use]
    pub fn master_tx(&self) -> &[u8] {
        &self.master_tx
    }

    /// The slave's TX data.
    #[must_use]
    pub fn slave_tx(&self) -> &[u8] {
        &self.slave_tx
    }

    /// The SPI mode.
    /// The SPI mode.
    pub fn mode(&self) -> SpiMode {
        self.mode
    }
}

/// Build an `Io` that simulates an SPI master+slave loopback.
///
/// The simulation uses the golden model internally.  In later
/// phases, this will be replaced by a clock-cycle-accurate
/// behavioral simulation matching the HDL modules.
///
/// Nothing executes until [`Io::run`](comp_cat_rs::effect::io::Io::run).
#[must_use]
pub fn simulate_spi_loopback(config: SpiSimConfig) -> Io<Error, SpiSimResult> {
    Io::suspend(move || {
        Ok(spi_loopback_golden(
            &config.master_tx,
            &config.slave_tx,
            config.mode,
        ))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sim_loopback_via_io() -> Result<(), Error> {
        let config = SpiSimConfig::new(
            vec![0xAB, 0xCD],
            vec![0x12, 0x34],
            SpiMode::mode0(),
        );
        let result = simulate_spi_loopback(config).run()?;
        assert_eq!(result.master_rx(), &[0x12, 0x34]);
        assert_eq!(result.slave_rx(), &[0xAB, 0xCD]);
        Ok(())
    }
}
