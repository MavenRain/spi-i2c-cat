//! SPI clock mode configuration.
//!
//! The four SPI modes are defined by the combination of clock
//! polarity (CPOL) and clock phase (CPHA).

/// Clock polarity: the idle state of SCLK.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ClockPolarity {
    /// SCLK is low when idle (CPOL = 0).
    IdleLow,
    /// SCLK is high when idle (CPOL = 1).
    IdleHigh,
}

/// Clock phase: which edge data is sampled on.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ClockPhase {
    /// Data sampled on the leading (first) clock edge (CPHA = 0).
    SampleLeading,
    /// Data sampled on the trailing (second) clock edge (CPHA = 1).
    SampleTrailing,
}

/// SPI mode: combination of clock polarity and phase.
///
/// # Examples
///
/// ```
/// use spi_i2c_cat::spi::mode::SpiMode;
///
/// let mode0 = SpiMode::mode0();
/// assert!(mode0.sample_on_rising());
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[must_use]
pub struct SpiMode {
    cpol: ClockPolarity,
    cpha: ClockPhase,
}

impl SpiMode {
    /// Mode 0: CPOL=0, CPHA=0.  Idle low, sample on rising edge.
    pub fn mode0() -> Self {
        Self {
            cpol: ClockPolarity::IdleLow,
            cpha: ClockPhase::SampleLeading,
        }
    }

    /// Mode 1: CPOL=0, CPHA=1.  Idle low, sample on falling edge.
    pub fn mode1() -> Self {
        Self {
            cpol: ClockPolarity::IdleLow,
            cpha: ClockPhase::SampleTrailing,
        }
    }

    /// Mode 2: CPOL=1, CPHA=0.  Idle high, sample on falling edge.
    pub fn mode2() -> Self {
        Self {
            cpol: ClockPolarity::IdleHigh,
            cpha: ClockPhase::SampleLeading,
        }
    }

    /// Mode 3: CPOL=1, CPHA=1.  Idle high, sample on rising edge.
    pub fn mode3() -> Self {
        Self {
            cpol: ClockPolarity::IdleHigh,
            cpha: ClockPhase::SampleTrailing,
        }
    }

    /// Construct from explicit polarity and phase.
    pub fn new(cpol: ClockPolarity, cpha: ClockPhase) -> Self {
        Self { cpol, cpha }
    }

    /// The clock polarity.
    #[must_use]
    pub fn cpol(self) -> ClockPolarity {
        self.cpol
    }

    /// The clock phase.
    #[must_use]
    pub fn cpha(self) -> ClockPhase {
        self.cpha
    }

    /// Whether SCLK idles low.
    #[must_use]
    pub fn idle_low(self) -> bool {
        self.cpol == ClockPolarity::IdleLow
    }

    /// Whether data is sampled on the rising edge.
    #[must_use]
    pub fn sample_on_rising(self) -> bool {
        matches!(
            (self.cpol, self.cpha),
            (ClockPolarity::IdleLow, ClockPhase::SampleLeading)
                | (ClockPolarity::IdleHigh, ClockPhase::SampleTrailing)
        )
    }
}

impl std::fmt::Display for SpiMode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let mode_num = match (self.cpol, self.cpha) {
            (ClockPolarity::IdleLow, ClockPhase::SampleLeading) => 0,
            (ClockPolarity::IdleLow, ClockPhase::SampleTrailing) => 1,
            (ClockPolarity::IdleHigh, ClockPhase::SampleLeading) => 2,
            (ClockPolarity::IdleHigh, ClockPhase::SampleTrailing) => 3,
        };
        write!(f, "SPI Mode {mode_num}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mode0_is_idle_low_sample_leading() {
        let m = SpiMode::mode0();
        assert_eq!(m.cpol(), ClockPolarity::IdleLow);
        assert_eq!(m.cpha(), ClockPhase::SampleLeading);
        assert!(m.idle_low());
        assert!(m.sample_on_rising());
    }

    #[test]
    fn mode3_is_idle_high_sample_trailing() {
        let m = SpiMode::mode3();
        assert_eq!(m.cpol(), ClockPolarity::IdleHigh);
        assert_eq!(m.cpha(), ClockPhase::SampleTrailing);
        assert!(!m.idle_low());
        assert!(m.sample_on_rising());
    }

    #[test]
    fn all_four_modes_are_distinct() {
        let modes = [
            SpiMode::mode0(),
            SpiMode::mode1(),
            SpiMode::mode2(),
            SpiMode::mode3(),
        ];
        // Each pair should differ
        (0..4).flat_map(|i| (i + 1..4).map(move |j| (i, j)))
            .for_each(|(i, j)| {
                assert_ne!(
                    modes.get(i),
                    modes.get(j),
                    "mode {i} and mode {j} should differ"
                );
            });
    }

    #[test]
    fn display_shows_mode_number() {
        assert_eq!(format!("{}", SpiMode::mode0()), "SPI Mode 0");
        assert_eq!(format!("{}", SpiMode::mode1()), "SPI Mode 1");
        assert_eq!(format!("{}", SpiMode::mode2()), "SPI Mode 2");
        assert_eq!(format!("{}", SpiMode::mode3()), "SPI Mode 3");
    }
}
