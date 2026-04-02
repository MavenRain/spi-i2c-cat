//! I2C address newtypes.

use crate::error::Error;

/// A 7-bit I2C slave address (valid range: 0x08..0x77).
///
/// Addresses 0x00-0x07 and 0x78-0x7F are reserved by the I2C spec.
///
/// # Examples
///
/// ```
/// use spi_i2c_cat::primitives::address::I2cAddress7;
///
/// let addr = I2cAddress7::new(0x50);
/// assert!(addr.is_ok());
/// assert_eq!(addr.map(|a| a.value()).unwrap_or(0), 0x50);
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[must_use]
pub struct I2cAddress7(u8);

impl I2cAddress7 {
    /// Create a new 7-bit address.
    ///
    /// # Errors
    ///
    /// Returns an error if the address is in a reserved range.
    pub fn new(value: u8) -> Result<Self, Error> {
        if (0x08..=0x77).contains(&value) {
            Ok(Self(value))
        } else {
            Err(Error::I2c(format!(
                "address {value:#04x} is in a reserved I2C range"
            )))
        }
    }

    /// The raw 7-bit address value.
    #[must_use]
    pub fn value(self) -> u8 {
        self.0
    }

    /// The address byte for a write transaction (address << 1 | 0).
    #[must_use]
    pub fn write_byte(self) -> u8 {
        self.0 << 1
    }

    /// The address byte for a read transaction (address << 1 | 1).
    #[must_use]
    pub fn read_byte(self) -> u8 {
        (self.0 << 1) | 1
    }
}

impl std::fmt::Display for I2cAddress7 {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "I2C({:#04x})", self.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn valid_address() -> Result<(), Error> {
        let addr = I2cAddress7::new(0x50)?;
        assert_eq!(addr.value(), 0x50);
        Ok(())
    }

    #[test]
    fn write_byte_has_lsb_clear() -> Result<(), Error> {
        let addr = I2cAddress7::new(0x50)?;
        assert_eq!(addr.write_byte(), 0xA0);
        assert_eq!(addr.write_byte() & 1, 0);
        Ok(())
    }

    #[test]
    fn read_byte_has_lsb_set() -> Result<(), Error> {
        let addr = I2cAddress7::new(0x50)?;
        assert_eq!(addr.read_byte(), 0xA1);
        assert_eq!(addr.read_byte() & 1, 1);
        Ok(())
    }

    #[test]
    fn reserved_low_address_rejected() {
        assert!(I2cAddress7::new(0x00).is_err());
        assert!(I2cAddress7::new(0x07).is_err());
    }

    #[test]
    fn reserved_high_address_rejected() {
        assert!(I2cAddress7::new(0x78).is_err());
        assert!(I2cAddress7::new(0x7F).is_err());
    }

    #[test]
    fn boundary_addresses_valid() -> Result<(), Error> {
        let _low = I2cAddress7::new(0x08)?;
        let _high = I2cAddress7::new(0x77)?;
        Ok(())
    }
}
