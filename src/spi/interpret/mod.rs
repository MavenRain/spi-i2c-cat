//! Categorical interpretation of SPI protocol FSMs.
//!
//! Maps SPI graph edges to [`SpiAction`](descriptor::SpiAction)
//! descriptors via [`GraphMorphism`](comp_cat_rs::collapse::free_category::GraphMorphism).

pub mod descriptor;
pub mod master_morphism;
pub mod slave_morphism;
