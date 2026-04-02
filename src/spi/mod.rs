//! SPI protocol domain.
//!
//! Provides mode configuration, transaction types, free category
//! graphs for the master/slave FSMs, categorical interpretation,
//! `RustHDL` modules, and behavioral simulation.

pub mod graph;
pub mod hdl;
pub mod interpret;
pub mod mode;
pub mod sim;
pub mod transaction;
