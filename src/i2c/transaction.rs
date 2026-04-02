//! I2C transaction and frame types.

use crate::i2c::condition::I2cDirection;
use crate::primitives::address::I2cAddress7;

/// A single I2C frame: address + direction + data bytes.
///
/// In a write frame, `data` is sent from master to slave.
/// In a read frame, `data` is the number of bytes the master
/// expects to read (actual data comes from the slave).
#[derive(Debug, Clone, PartialEq, Eq)]
#[must_use]
pub struct I2cFrame {
    address: I2cAddress7,
    direction: I2cDirection,
    data: Vec<u8>,
}

impl I2cFrame {
    /// Create a write frame.
    pub fn write(address: I2cAddress7, data: Vec<u8>) -> Self {
        Self {
            address,
            direction: I2cDirection::Write,
            data,
        }
    }

    /// Create a read frame (data vec will be filled by the slave).
    pub fn read(address: I2cAddress7, num_bytes: usize) -> Self {
        Self {
            address,
            direction: I2cDirection::Read,
            data: vec![0; num_bytes],
        }
    }

    /// The target slave address.
    pub fn address(&self) -> I2cAddress7 {
        self.address
    }

    /// The transfer direction.
    #[must_use]
    pub fn direction(&self) -> I2cDirection {
        self.direction
    }

    /// The data bytes (TX for write, placeholder for read).
    #[must_use]
    pub fn data(&self) -> &[u8] {
        &self.data
    }

    /// Number of data bytes.
    #[must_use]
    pub fn len(&self) -> usize {
        self.data.len()
    }

    /// Whether this frame has zero data bytes.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.data.is_empty()
    }
}

/// A complete I2C transaction: START, one or more frames
/// (possibly with RESTARTs between them), STOP.
#[derive(Debug, Clone, PartialEq, Eq)]
#[must_use]
pub struct I2cTransaction {
    frames: Vec<I2cFrame>,
}

impl I2cTransaction {
    /// Create a transaction from a list of frames.
    pub fn new(frames: Vec<I2cFrame>) -> Self {
        Self { frames }
    }

    /// Create a single-frame write transaction.
    pub fn single_write(address: I2cAddress7, data: Vec<u8>) -> Self {
        Self {
            frames: vec![I2cFrame::write(address, data)],
        }
    }

    /// Create a single-frame read transaction.
    pub fn single_read(address: I2cAddress7, num_bytes: usize) -> Self {
        Self {
            frames: vec![I2cFrame::read(address, num_bytes)],
        }
    }

    /// The frames in this transaction.
    pub fn frames(&self) -> &[I2cFrame] {
        &self.frames
    }
}
