//! I2C `RustHDL` hardware modules.
//!
//! All `mut` is quarantined inside `Logic::update` methods.

pub mod arbitration;
pub mod bus;
pub mod master;
pub mod open_drain;
pub mod slave;
