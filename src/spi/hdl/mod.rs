//! SPI `RustHDL` hardware modules.
//!
//! All `mut` is quarantined inside `Logic::update` methods.

pub mod bus;
pub mod clock_gen;
pub mod master;
pub mod shift_register;
pub mod slave;
