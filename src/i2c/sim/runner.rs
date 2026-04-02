//! `Io`-wrapped behavioral I2C simulation.

use comp_cat_rs::effect::io::Io;

use crate::error::Error;
use crate::i2c::sim::golden::{I2cSimResult, i2c_frame_golden};
use crate::i2c::transaction::I2cFrame;
use crate::primitives::address::I2cAddress7;

/// Configuration for an I2C behavioral simulation.
#[derive(Debug, Clone)]
pub struct I2cSimConfig {
    frame: I2cFrame,
    slave_address: I2cAddress7,
    slave_response: Vec<u8>,
}

impl I2cSimConfig {
    /// Create a new I2C simulation config.
    #[must_use]
    pub fn new(
        frame: I2cFrame,
        slave_address: I2cAddress7,
        slave_response: Vec<u8>,
    ) -> Self {
        Self {
            frame,
            slave_address,
            slave_response,
        }
    }
}

/// Build an `Io` that simulates a single I2C frame exchange.
///
/// Nothing executes until [`Io::run`](comp_cat_rs::effect::io::Io::run).
#[must_use]
pub fn simulate_i2c_frame(config: I2cSimConfig) -> Io<Error, I2cSimResult> {
    Io::suspend(move || {
        Ok(i2c_frame_golden(
            &config.frame,
            config.slave_address,
            &config.slave_response,
        ))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sim_write_via_io() -> Result<(), Error> {
        let addr = I2cAddress7::new(0x50)?;
        let frame = I2cFrame::write(addr, vec![0x42]);
        let config = I2cSimConfig::new(frame, addr, vec![]);
        let result = simulate_i2c_frame(config).run()?;
        assert!(result.address_acked());
        assert_eq!(result.slave_rx(), &[0x42]);
        Ok(())
    }

    #[test]
    fn sim_read_via_io() -> Result<(), Error> {
        let addr = I2cAddress7::new(0x50)?;
        let frame = I2cFrame::read(addr, 2);
        let config = I2cSimConfig::new(frame, addr, vec![0xAA, 0xBB]);
        let result = simulate_i2c_frame(config).run()?;
        assert!(result.address_acked());
        assert_eq!(result.master_rx(), &[0xAA, 0xBB]);
        Ok(())
    }
}
