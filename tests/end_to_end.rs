//! End-to-end integration tests: master+slave pairs via Io simulation.

use spi_i2c_cat::error::Error;
use spi_i2c_cat::i2c::sim::runner::{I2cSimConfig, simulate_i2c_frame};
use spi_i2c_cat::i2c::transaction::I2cFrame;
use spi_i2c_cat::primitives::address::I2cAddress7;
use spi_i2c_cat::spi::mode::SpiMode;
use spi_i2c_cat::spi::sim::runner::{SpiSimConfig, simulate_spi_loopback};

#[test]
fn spi_loopback_all_modes_via_io() -> Result<(), Error> {
    [
        SpiMode::mode0(),
        SpiMode::mode1(),
        SpiMode::mode2(),
        SpiMode::mode3(),
    ]
    .iter()
    .try_for_each(|mode| {
        let config = SpiSimConfig::new(
            vec![0xA5, 0x5A, 0xFF, 0x00],
            vec![0x12, 0x34, 0x56, 0x78],
            *mode,
        );
        let result = simulate_spi_loopback(config).run()?;
        assert_eq!(result.master_rx(), &[0x12, 0x34, 0x56, 0x78]);
        assert_eq!(result.slave_rx(), &[0xA5, 0x5A, 0xFF, 0x00]);
        Ok(())
    })
}

#[test]
fn i2c_write_via_io() -> Result<(), Error> {
    let addr = I2cAddress7::new(0x50)?;
    let frame = I2cFrame::write(addr, vec![0xCA, 0xFE, 0xBA, 0xBE]);
    let config = I2cSimConfig::new(frame, addr, vec![]);
    let result = simulate_i2c_frame(config).run()?;
    assert!(result.address_acked());
    assert_eq!(result.slave_rx(), &[0xCA, 0xFE, 0xBA, 0xBE]);
    Ok(())
}

#[test]
fn i2c_read_via_io() -> Result<(), Error> {
    let addr = I2cAddress7::new(0x50)?;
    let frame = I2cFrame::read(addr, 3);
    let config = I2cSimConfig::new(frame, addr, vec![0xDE, 0xAD, 0x42]);
    let result = simulate_i2c_frame(config).run()?;
    assert!(result.address_acked());
    assert_eq!(result.master_rx(), &[0xDE, 0xAD, 0x42]);
    Ok(())
}

#[test]
fn i2c_address_mismatch_nacks_via_io() -> Result<(), Error> {
    let bus_addr = I2cAddress7::new(0x50)?;
    let slave_addr = I2cAddress7::new(0x51)?;
    let frame = I2cFrame::write(bus_addr, vec![0x00]);
    let config = I2cSimConfig::new(frame, slave_addr, vec![]);
    let result = simulate_i2c_frame(config).run()?;
    assert!(!result.address_acked());
    Ok(())
}
