//! Property-based tests for SPI protocol invariants.

use proptest::prelude::*;

use spi_i2c_cat::spi::mode::{ClockPhase, ClockPolarity, SpiMode};

fn arb_spi_mode() -> impl Strategy<Value = SpiMode> {
    (any::<bool>(), any::<bool>()).prop_map(|(cpol, cpha)| {
        SpiMode::new(
            if cpol { ClockPolarity::IdleHigh } else { ClockPolarity::IdleLow },
            if cpha { ClockPhase::SampleTrailing } else { ClockPhase::SampleLeading },
        )
    })
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(256))]

    /// Clock polarity: idle state matches CPOL for all modes.
    #[test]
    fn clock_idle_state_matches_cpol(mode in arb_spi_mode()) {
        // Mode 0/1: CPOL=0, idle low -> sample_on_rising depends on CPHA
        // Mode 2/3: CPOL=1, idle high
        match mode.cpol() {
            ClockPolarity::IdleLow => {
                prop_assert!(mode.idle_low());
            }
            ClockPolarity::IdleHigh => {
                prop_assert!(!mode.idle_low());
            }
        }
    }

    /// All four modes produce distinct configurations.
    #[test]
    fn mode_from_components_round_trips(cpol in any::<bool>(), cpha in any::<bool>()) {
        let polarity = if cpol { ClockPolarity::IdleHigh } else { ClockPolarity::IdleLow };
        let phase = if cpha { ClockPhase::SampleTrailing } else { ClockPhase::SampleLeading };
        let mode = SpiMode::new(polarity, phase);
        prop_assert_eq!(mode.cpol(), polarity);
        prop_assert_eq!(mode.cpha(), phase);
    }

    /// sample_on_rising is consistent: modes 0 and 3 sample on rising.
    #[test]
    fn sample_on_rising_is_consistent(mode in arb_spi_mode()) {
        let expected = matches!(
            (mode.cpol(), mode.cpha()),
            (ClockPolarity::IdleLow, ClockPhase::SampleLeading)
                | (ClockPolarity::IdleHigh, ClockPhase::SampleTrailing)
        );
        prop_assert_eq!(mode.sample_on_rising(), expected);
    }
}
