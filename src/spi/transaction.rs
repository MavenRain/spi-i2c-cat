//! SPI transaction and frame types.

use crate::spi::mode::SpiMode;

/// A single SPI data frame: the bytes exchanged in one
/// chip-select assertion.
///
/// SPI is full duplex: the master sends `tx_data` while
/// simultaneously receiving `rx_data` from the slave.
#[derive(Debug, Clone, PartialEq, Eq)]
#[must_use]
pub struct SpiFrame {
    tx_data: Vec<u8>,
    mode: SpiMode,
}

impl SpiFrame {
    /// Create a new SPI frame.
    pub fn new(tx_data: Vec<u8>, mode: SpiMode) -> Self {
        Self { tx_data, mode }
    }

    /// The data to transmit (master to slave).
    #[must_use]
    pub fn tx_data(&self) -> &[u8] {
        &self.tx_data
    }

    /// The SPI mode for this frame.
    pub fn mode(&self) -> SpiMode {
        self.mode
    }

    /// Number of bytes in this frame.
    #[must_use]
    pub fn len(&self) -> usize {
        self.tx_data.len()
    }

    /// Whether this frame has zero bytes.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.tx_data.is_empty()
    }
}

/// A complete SPI transaction: one or more frames under a
/// single chip-select assertion.
#[derive(Debug, Clone, PartialEq, Eq)]
#[must_use]
pub struct SpiTransaction {
    frames: Vec<SpiFrame>,
}

impl SpiTransaction {
    /// Create a transaction from a list of frames.
    pub fn new(frames: Vec<SpiFrame>) -> Self {
        Self { frames }
    }

    /// Create a single-frame transaction.
    pub fn single(tx_data: Vec<u8>, mode: SpiMode) -> Self {
        Self {
            frames: vec![SpiFrame::new(tx_data, mode)],
        }
    }

    /// The frames in this transaction.
    pub fn frames(&self) -> &[SpiFrame] {
        &self.frames
    }

    /// Total number of bytes across all frames.
    #[must_use]
    pub fn total_bytes(&self) -> usize {
        self.frames.iter().map(SpiFrame::len).sum()
    }
}
