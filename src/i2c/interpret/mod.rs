//! Categorical interpretation of I2C protocol FSMs.
//!
//! Maps I2C graph edges to [`I2cAction`](descriptor::I2cAction)
//! descriptors via [`GraphMorphism`](comp_cat_rs::collapse::free_category::GraphMorphism).

pub mod descriptor;
pub mod master_morphism;
pub mod slave_morphism;
