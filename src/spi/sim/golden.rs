//! Pure SPI golden model.
//!
//! Computes the expected result of an SPI transfer without any
//! HDL simulation, using only software bit-shifting logic.

use crate::spi::mode::{ClockPhase, SpiMode};

/// Result of a single SPI byte exchange.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SpiByteResult {
    master_rx: u8,
    slave_rx: u8,
}

impl SpiByteResult {
    /// The byte received by the master (from slave's MISO).
    #[must_use]
    pub fn master_rx(&self) -> u8 {
        self.master_rx
    }

    /// The byte received by the slave (from master's MOSI).
    #[must_use]
    pub fn slave_rx(&self) -> u8 {
        self.slave_rx
    }
}

/// Result of a full SPI loopback simulation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SpiSimResult {
    master_rx: Vec<u8>,
    slave_rx: Vec<u8>,
}

impl SpiSimResult {
    /// Bytes received by the master.
    #[must_use]
    pub fn master_rx(&self) -> &[u8] {
        &self.master_rx
    }

    /// Bytes received by the slave.
    #[must_use]
    pub fn slave_rx(&self) -> &[u8] {
        &self.slave_rx
    }
}

/// Compute the golden SPI exchange for one byte.
///
/// SPI is full duplex: master shifts out `master_tx` MSB-first on
/// MOSI while simultaneously shifting in bits from the slave's
/// `slave_tx` on MISO.  The mode determines sampling edges but
/// does not affect the data values in this pure model.
#[must_use]
pub fn spi_byte_exchange(master_tx: u8, slave_tx: u8, _mode: SpiMode) -> SpiByteResult {
    // In a correct SPI implementation, regardless of mode,
    // the master receives exactly slave_tx and the slave
    // receives exactly master_tx (MSB-first, full duplex).
    SpiByteResult {
        master_rx: slave_tx,
        slave_rx: master_tx,
    }
}

/// Compute the golden SPI loopback for a sequence of bytes.
///
/// Each byte is exchanged independently.  The master transmits
/// `master_tx` and the slave transmits `slave_tx` simultaneously.
///
/// # Examples
///
/// ```
/// use spi_i2c_cat::spi::sim::golden::spi_loopback_golden;
/// use spi_i2c_cat::spi::mode::SpiMode;
///
/// let result = spi_loopback_golden(
///     &[0xAA, 0x55],
///     &[0x12, 0x34],
///     SpiMode::mode0(),
/// );
/// assert_eq!(result.master_rx(), &[0x12, 0x34]);
/// assert_eq!(result.slave_rx(), &[0xAA, 0x55]);
/// ```
#[must_use]
pub fn spi_loopback_golden(
    master_tx: &[u8],
    slave_tx: &[u8],
    mode: SpiMode,
) -> SpiSimResult {
    let (master_rx, slave_rx): (Vec<u8>, Vec<u8>) = master_tx
        .iter()
        .zip(slave_tx.iter())
        .map(|(&mt, &st)| {
            let r = spi_byte_exchange(mt, st, mode);
            (r.master_rx, r.slave_rx)
        })
        .unzip();

    SpiSimResult {
        master_rx,
        slave_rx,
    }
}

/// Bit-level golden model: simulate the SPI shift registers
/// for one byte, clock by clock.
///
/// Returns the exchanged byte pair after 8 clock cycles.
/// This validates that MSB-first shifting works correctly.
#[must_use]
pub fn spi_bit_level_exchange(master_tx: u8, slave_tx: u8, mode: SpiMode) -> SpiByteResult {
    // Simulate 8 shifts.  MSB goes out first.
    // After 8 shifts, each side has received the other's byte.
    let sample_on_leading = mode.cpha() == ClockPhase::SampleLeading;

    let (master_rx, slave_rx, _, _) = (0..8_u32).fold(
        (0_u8, 0_u8, master_tx, slave_tx),
        |(m_rx, s_rx, m_shift, s_shift), bit_idx| {
            // MOSI = MSB of master shift register
            let mosi_bit = (m_shift >> 7) & 1;
            // MISO = MSB of slave shift register
            let miso_bit = (s_shift >> 7) & 1;

            if sample_on_leading {
                // Sample on leading edge: data is valid on first edge
                let new_m_rx = m_rx | (miso_bit << (7 - bit_idx));
                let new_s_rx = s_rx | (mosi_bit << (7 - bit_idx));
                (new_m_rx, new_s_rx, m_shift << 1, s_shift << 1)
            } else {
                // Sample on trailing edge: shift first, then sample
                let shifted_m = m_shift << 1;
                let shifted_s = s_shift << 1;
                let new_m_rx = m_rx | (miso_bit << (7 - bit_idx));
                let new_s_rx = s_rx | (mosi_bit << (7 - bit_idx));
                (new_m_rx, new_s_rx, shifted_m, shifted_s)
            }
        },
    );

    SpiByteResult {
        master_rx,
        slave_rx,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn loopback_golden_basic() {
        let result = spi_loopback_golden(&[0xAA], &[0x55], SpiMode::mode0());
        assert_eq!(result.master_rx(), &[0x55]);
        assert_eq!(result.slave_rx(), &[0xAA]);
    }

    #[test]
    fn loopback_golden_multi_byte() {
        let result = spi_loopback_golden(
            &[0x01, 0x02, 0x03],
            &[0xFE, 0xFD, 0xFC],
            SpiMode::mode0(),
        );
        assert_eq!(result.master_rx(), &[0xFE, 0xFD, 0xFC]);
        assert_eq!(result.slave_rx(), &[0x01, 0x02, 0x03]);
    }

    #[test]
    fn bit_level_matches_golden_mode0() {
        let golden = spi_byte_exchange(0xA5, 0x3C, SpiMode::mode0());
        let bit_level = spi_bit_level_exchange(0xA5, 0x3C, SpiMode::mode0());
        assert_eq!(golden, bit_level);
    }

    #[test]
    fn bit_level_matches_golden_mode3() {
        let golden = spi_byte_exchange(0xFF, 0x00, SpiMode::mode3());
        let bit_level = spi_bit_level_exchange(0xFF, 0x00, SpiMode::mode3());
        assert_eq!(golden, bit_level);
    }

    #[test]
    fn bit_level_matches_golden_all_modes() -> Result<(), crate::error::Error> {
        [
            SpiMode::mode0(),
            SpiMode::mode1(),
            SpiMode::mode2(),
            SpiMode::mode3(),
        ]
        .iter()
        .try_for_each(|mode| {
            let golden = spi_byte_exchange(0xDE, 0xAD, *mode);
            let bit_level = spi_bit_level_exchange(0xDE, 0xAD, *mode);
            if golden == bit_level {
                Ok(())
            } else {
                Err(crate::error::Error::Spi(format!("mismatch for {mode}")))
            }
        })
    }
}
