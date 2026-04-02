//! Property-based tests for SPI loopback correctness.
//!
//! For any byte sequence and any SPI mode, data sent by the master
//! arrives at the slave identically, and vice versa.

use proptest::prelude::*;

use spi_i2c_cat::spi::mode::{ClockPhase, ClockPolarity, SpiMode};
use spi_i2c_cat::spi::sim::golden::{spi_loopback_golden, spi_bit_level_exchange};

fn arb_spi_mode() -> impl Strategy<Value = SpiMode> {
    (any::<bool>(), any::<bool>()).prop_map(|(cpol, cpha)| {
        SpiMode::new(
            if cpol { ClockPolarity::IdleHigh } else { ClockPolarity::IdleLow },
            if cpha { ClockPhase::SampleTrailing } else { ClockPhase::SampleLeading },
        )
    })
}

fn arb_byte_vec() -> impl Strategy<Value = Vec<u8>> {
    prop::collection::vec(any::<u8>(), 1..32)
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(256))]

    #[test]
    fn master_tx_equals_slave_rx(
        data in arb_byte_vec(),
        mode in arb_spi_mode(),
    ) {
        // Slave TX is zeros (slave just echoes nothing special)
        let slave_tx: Vec<u8> = vec![0_u8; data.len()];
        let result = spi_loopback_golden(&data, &slave_tx, mode);
        prop_assert_eq!(result.slave_rx(), data.as_slice());
    }

    #[test]
    fn slave_tx_equals_master_rx(
        data in arb_byte_vec(),
        mode in arb_spi_mode(),
    ) {
        let master_tx: Vec<u8> = vec![0_u8; data.len()];
        let result = spi_loopback_golden(&master_tx, &data, mode);
        prop_assert_eq!(result.master_rx(), data.as_slice());
    }

    #[test]
    fn full_duplex_symmetry(
        master_tx in any::<u8>(),
        slave_tx in any::<u8>(),
        mode in arb_spi_mode(),
    ) {
        let result = spi_loopback_golden(&[master_tx], &[slave_tx], mode);
        // Master receives what slave sent
        prop_assert_eq!(
            result.master_rx().first().copied().unwrap_or(0),
            slave_tx,
        );
        // Slave receives what master sent
        prop_assert_eq!(
            result.slave_rx().first().copied().unwrap_or(0),
            master_tx,
        );
    }

    #[test]
    fn bit_level_matches_byte_level(
        master_tx in any::<u8>(),
        slave_tx in any::<u8>(),
        mode in arb_spi_mode(),
    ) {
        let byte_result = spi_loopback_golden(&[master_tx], &[slave_tx], mode);
        let bit_result = spi_bit_level_exchange(master_tx, slave_tx, mode);
        prop_assert_eq!(
            byte_result.master_rx().first().copied().unwrap_or(0),
            bit_result.master_rx(),
        );
        prop_assert_eq!(
            byte_result.slave_rx().first().copied().unwrap_or(0),
            bit_result.slave_rx(),
        );
    }
}
