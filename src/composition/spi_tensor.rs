//! Tensor product for multi-device SPI bus composition.
//!
//! In a monoidal category, the tensor product `A ⊗ B` represents
//! parallel composition.  For SPI, this models multiple chip-select
//! lines: each device gets its own CS# while sharing MOSI, MISO,
//! and SCLK.
//!
//! The tensor of two SPI transactions is their independent execution
//! on separate chip selects.  The braiding (swap) reorders which
//! device is addressed first.

use crate::error::Error;
use crate::spi::mode::SpiMode;
use crate::spi::sim::golden::{SpiSimResult, spi_loopback_golden};

/// A multi-device SPI bus with N chip-select lines.
///
/// Each device is identified by its chip-select index.
/// Transactions are addressed to a specific device.
#[derive(Debug, Clone, PartialEq, Eq)]
#[must_use]
pub struct SpiDeviceAddress(usize);

impl SpiDeviceAddress {
    /// Create a new device address (chip-select index).
    pub fn new(index: usize) -> Self {
        Self(index)
    }

    /// The chip-select index.
    #[must_use]
    pub fn index(&self) -> usize {
        self.0
    }
}

/// A transaction targeted at a specific device on a multi-CS bus.
#[derive(Debug, Clone)]
pub struct AddressedSpiTransaction {
    device: SpiDeviceAddress,
    master_tx: Vec<u8>,
    slave_tx: Vec<u8>,
    mode: SpiMode,
}

impl AddressedSpiTransaction {
    /// Create a new addressed transaction.
    #[must_use]
    pub fn new(
        device: SpiDeviceAddress,
        master_tx: Vec<u8>,
        slave_tx: Vec<u8>,
        mode: SpiMode,
    ) -> Self {
        Self {
            device,
            master_tx,
            slave_tx,
            mode,
        }
    }

    /// The target device.
    pub fn device(&self) -> &SpiDeviceAddress {
        &self.device
    }

    /// The SPI mode.
    pub fn mode(&self) -> SpiMode {
        self.mode
    }
}

/// Tensor product: execute two transactions on independent devices.
///
/// This is the categorical tensor `A ⊗ B`: both transactions run
/// independently (on separate chip selects), and the results are
/// paired.  In hardware, only one CS# is active at a time, so this
/// models sequential execution with logical independence.
///
/// # Errors
///
/// Returns an error if either transaction fails.
pub fn spi_tensor(
    a: &AddressedSpiTransaction,
    b: &AddressedSpiTransaction,
) -> Result<(SpiSimResult, SpiSimResult), Error> {
    let result_a = spi_loopback_golden(&a.master_tx, &a.slave_tx, a.mode);
    let result_b = spi_loopback_golden(&b.master_tx, &b.slave_tx, b.mode);
    Ok((result_a, result_b))
}

/// Braiding (swap): reorder which device is addressed first.
///
/// In the symmetric monoidal category, `braid(A, B) = (B, A)`.
/// This swaps the execution order of two device transactions.
#[must_use]
pub fn spi_braid<A, B>(pair: (A, B)) -> (B, A) {
    (pair.1, pair.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tensor_produces_independent_results() -> Result<(), Error> {
        let dev0 = AddressedSpiTransaction::new(
            SpiDeviceAddress::new(0),
            vec![0xAA],
            vec![0x55],
            SpiMode::mode0(),
        );
        let dev1 = AddressedSpiTransaction::new(
            SpiDeviceAddress::new(1),
            vec![0x12],
            vec![0x34],
            SpiMode::mode0(),
        );

        let (r0, r1) = spi_tensor(&dev0, &dev1)?;
        assert_eq!(r0.master_rx(), &[0x55]);
        assert_eq!(r0.slave_rx(), &[0xAA]);
        assert_eq!(r1.master_rx(), &[0x34]);
        assert_eq!(r1.slave_rx(), &[0x12]);
        Ok(())
    }

    #[test]
    fn braid_swaps_pair() {
        let pair = (10_u32, 20_u32);
        assert_eq!(spi_braid(pair), (20, 10));
    }

    #[test]
    fn braid_is_involution() {
        let pair = (1_u32, 2_u32);
        assert_eq!(spi_braid(spi_braid(pair)), pair);
    }
}
