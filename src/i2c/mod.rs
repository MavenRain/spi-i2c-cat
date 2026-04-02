//! I2C protocol domain.
//!
//! Provides bus conditions, transaction types, free category graphs
//! for master/slave FSMs, categorical interpretation, `RustHDL`
//! modules, and behavioral simulation.

pub mod condition;
pub mod graph;
pub mod hdl;
pub mod interpret;
pub mod sim;
pub mod transaction;
