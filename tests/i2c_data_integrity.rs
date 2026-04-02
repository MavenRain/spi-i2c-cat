//! Property-based tests for I2C data integrity.
//!
//! For any byte sequence, data written by master arrives at slave
//! identically, and data read back matches what was written.

use proptest::prelude::*;

use spi_i2c_cat::i2c::sim::golden::{i2c_frame_golden, i2c_write_readback_golden};
use spi_i2c_cat::i2c::transaction::I2cFrame;
use spi_i2c_cat::primitives::address::I2cAddress7;

fn arb_i2c_address() -> impl Strategy<Value = I2cAddress7> {
    (0x08_u8..0x78).prop_filter_map("valid I2C address", |a| I2cAddress7::new(a).ok())
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(256))]

    /// Data written by master is received by slave exactly.
    #[test]
    fn write_data_integrity(
        addr in arb_i2c_address(),
        data in prop::collection::vec(any::<u8>(), 1..32),
    ) {
        let frame = I2cFrame::write(addr, data.clone());
        let result = i2c_frame_golden(&frame, addr, &[]);
        prop_assert!(result.address_acked());
        prop_assert_eq!(result.slave_rx(), data.as_slice());
    }

    /// Data read by master matches what slave provides.
    #[test]
    fn read_data_integrity(
        addr in arb_i2c_address(),
        data in prop::collection::vec(any::<u8>(), 1..32),
    ) {
        let frame = I2cFrame::read(addr, data.len());
        let result = i2c_frame_golden(&frame, addr, &data);
        prop_assert!(result.address_acked());
        prop_assert_eq!(result.master_rx(), data.as_slice());
    }

    /// Write-then-readback round-trip preserves data.
    #[test]
    fn write_readback_round_trip(
        addr in arb_i2c_address(),
        data in prop::collection::vec(any::<u8>(), 1..32),
    ) {
        let readback = i2c_write_readback_golden(addr, &data);
        prop_assert!(readback.is_ok());
        prop_assert_eq!(
            readback.ok().unwrap_or_default(),
            data,
        );
    }
}
