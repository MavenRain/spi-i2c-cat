//! Property-based tests for I2C address matching and ACK/NACK.

use proptest::prelude::*;

use spi_i2c_cat::i2c::sim::golden::i2c_frame_golden;
use spi_i2c_cat::i2c::transaction::I2cFrame;
use spi_i2c_cat::primitives::address::I2cAddress7;

fn arb_i2c_address() -> impl Strategy<Value = I2cAddress7> {
    (0x08_u8..0x78).prop_filter_map("valid I2C address", |a| I2cAddress7::new(a).ok())
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(256))]

    /// Slave ACKs only its own address.
    #[test]
    fn slave_acks_own_address(
        addr in arb_i2c_address(),
        data in prop::collection::vec(any::<u8>(), 1..8),
    ) {
        let frame = I2cFrame::write(addr, data);
        let result = i2c_frame_golden(&frame, addr, &[]);
        prop_assert!(result.address_acked());
    }

    /// Slave NACKs a different address.
    #[test]
    fn slave_nacks_different_address(
        bus_addr in arb_i2c_address(),
        slave_addr in arb_i2c_address(),
    ) {
        prop_assume!(bus_addr != slave_addr);
        let frame = I2cFrame::write(bus_addr, vec![0x00]);
        let result = i2c_frame_golden(&frame, slave_addr, &[]);
        prop_assert!(!result.address_acked());
    }
}
