//! Bus composition via monoidal category structure.
//!
//! - [`spi_tensor`]: Tensor product for multi-device SPI (parallel CS# lines).
//! - [`i2c_braid`]: Braided monoidal structure for I2C multi-master arbitration.

pub mod i2c_braid;
pub mod spi_tensor;
