//! # spi-i2c-cat
//!
//! SPI and I2C controllers implemented from scratch in `RustHDL`,
//! with protocol FSMs modeled as free category graphs via `comp-cat-rs`.
//!
//! ## Architecture
//!
//! ```text
//! primitives/    Shared newtypes: I2cAddress7, ClockDivider, BaudRate
//! spi/           SPI domain: mode, transaction, graph, interpret, hdl, sim
//! i2c/           I2C domain: condition, transaction, graph, interpret, hdl, sim
//! composition/   MonoidalCategory for multi-device bus orchestration
//! ```
//!
//! **Layer 1 (Pure):** Domain types, FSM graphs, interpretations,
//! golden models.  Zero `mut`, combinators only.
//!
//! **Layer 2 (HDL):** `RustHDL` `Logic` impls with `mut` quarantined
//! inside `update()` methods and [`Io::suspend`](comp_cat_rs::effect::io::Io::suspend)
//! closures.

pub mod composition;
pub mod error;
pub mod i2c;
pub mod primitives;
pub mod spi;
