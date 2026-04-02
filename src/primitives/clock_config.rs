//! Clock configuration newtypes.

/// Clock divider ratio for baud rate generation.
///
/// The SPI/I2C bus clock is derived from the system clock
/// divided by this value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[must_use]
pub struct ClockDivider(u32);

impl ClockDivider {
    /// Create a new clock divider.  Minimum value is 2.
    pub fn new(ratio: u32) -> Self {
        Self(ratio.max(2))
    }

    /// The divider ratio.
    #[must_use]
    pub fn ratio(self) -> u32 {
        self.0
    }
}

impl std::fmt::Display for ClockDivider {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "div({})", self.0)
    }
}

/// Bus speed in Hz.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[must_use]
pub struct BaudRate(u64);

impl BaudRate {
    /// Standard I2C speed: 100 kHz.
    pub const I2C_STANDARD: Self = Self(100_000);

    /// Fast I2C speed: 400 kHz.
    pub const I2C_FAST: Self = Self(400_000);

    /// Common SPI speed: 1 MHz.
    pub const SPI_1MHZ: Self = Self(1_000_000);

    /// Create a new baud rate.
    pub fn new(hz: u64) -> Self {
        Self(hz)
    }

    /// The frequency in Hz.
    #[must_use]
    pub fn hz(self) -> u64 {
        self.0
    }

    /// Compute the clock divider needed to achieve this baud rate
    /// from a given system clock.
    pub fn divider_for(self, sys_clock_hz: u64) -> ClockDivider {
        sys_clock_hz
            .checked_div(self.0)
            .map_or(ClockDivider::new(2), |ratio| {
                ClockDivider::new(u32::try_from(ratio).unwrap_or(u32::MAX))
            })
    }
}

impl std::fmt::Display for BaudRate {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if self.0 >= 1_000_000 {
            write!(f, "{} MHz", self.0 / 1_000_000)
        } else if self.0 >= 1_000 {
            write!(f, "{} kHz", self.0 / 1_000)
        } else {
            write!(f, "{} Hz", self.0)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn divider_minimum_is_2() {
        assert_eq!(ClockDivider::new(0).ratio(), 2);
        assert_eq!(ClockDivider::new(1).ratio(), 2);
        assert_eq!(ClockDivider::new(2).ratio(), 2);
        assert_eq!(ClockDivider::new(10).ratio(), 10);
    }

    #[test]
    fn baud_rate_divider_for_100mhz() {
        let sys_clk = 100_000_000_u64;
        let baud = BaudRate::I2C_STANDARD;
        let div = baud.divider_for(sys_clk);
        assert_eq!(div.ratio(), 1000);
    }

    #[test]
    fn baud_rate_display() {
        assert_eq!(format!("{}", BaudRate::I2C_STANDARD), "100 kHz");
        assert_eq!(format!("{}", BaudRate::SPI_1MHZ), "1 MHz");
        assert_eq!(format!("{}", BaudRate::new(50)), "50 Hz");
    }
}
