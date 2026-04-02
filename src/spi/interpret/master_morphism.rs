//! Graph morphism mapping the SPI master FSM into action descriptors.

use comp_cat_rs::collapse::free_category::{Edge, GraphMorphism, Vertex};

use crate::spi::graph::master_graph::SpiMasterGraph;
use crate::spi::interpret::descriptor::SpiAction;

/// Signal state at a given FSM vertex (vertex interpretation).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SpiMasterSignalState {
    /// The vertex index.
    vertex: usize,
    /// Whether CS# is asserted (low) at this state.
    cs_active: bool,
    /// Whether SCLK is in its idle state.
    sclk_idle: bool,
}

impl SpiMasterSignalState {
    /// The vertex index.
    #[must_use]
    pub fn vertex(&self) -> usize {
        self.vertex
    }

    /// Whether chip select is active (low) at this state.
    #[must_use]
    pub fn cs_active(&self) -> bool {
        self.cs_active
    }

    /// Whether SCLK is idle at this state.
    #[must_use]
    pub fn sclk_idle(&self) -> bool {
        self.sclk_idle
    }
}

/// Maps `SpiMasterGraph` vertices to signal states and edges to actions.
pub struct SpiMasterMorphism;

impl GraphMorphism<SpiMasterGraph> for SpiMasterMorphism {
    type Object = SpiMasterSignalState;
    type Morphism = SpiAction;

    fn map_vertex(&self, v: Vertex) -> SpiMasterSignalState {
        // Signal state at each FSM vertex:
        // 0: Idle       - CS# high, SCLK idle
        // 1: AssertCs   - CS# low, SCLK idle
        // 2: LoadBit    - CS# low, SCLK idle
        // 3: DriveEdge  - CS# low, SCLK active
        // 4: SampleEdge - CS# low, SCLK active
        // 5: CheckDone  - CS# low, SCLK idle
        // 6: DeassertCs - CS# high, SCLK idle
        // 7: Complete   - CS# high, SCLK idle
        match v.index() {
            1 | 2 | 5 => SpiMasterSignalState {
                vertex: v.index(),
                cs_active: true,
                sclk_idle: true,
            },
            3 | 4 => SpiMasterSignalState {
                vertex: v.index(),
                cs_active: true,
                sclk_idle: false,
            },
            // 0: Idle, 6: DeassertCs, 7: Complete, and any out-of-range
            _ => SpiMasterSignalState {
                vertex: v.index(),
                cs_active: false,
                sclk_idle: true,
            },
        }
    }

    fn map_edge(&self, e: Edge) -> SpiAction {
        // Map each FSM transition to its action:
        match e.index() {
            0 => SpiAction::AssertCs,     // Idle -> AssertCs
            1 | 2 | 5 => SpiAction::LoadBit, // AssertCs -> LoadBit, LoadBit -> DriveEdge (load + prepare), CheckDone -> LoadBit (loop)
            3 => SpiAction::DriveEdge,    // DriveEdge -> SampleEdge
            4 => SpiAction::SampleEdge,   // SampleEdge -> CheckDone
            6 => SpiAction::CheckDone,    // CheckDone -> DeassertCs (done)
            7 => SpiAction::DeassertCs,   // DeassertCs -> Complete
            8 => SpiAction::Complete,     // Complete -> Idle
            _ => SpiAction::Identity,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use comp_cat_rs::collapse::free_category::interpret;
    use crate::spi::graph::master_graph::{SpiMasterGraph, single_byte_transfer_path};

    #[test]
    fn single_byte_transfer_has_8_actions() -> Result<(), crate::error::Error> {
        let morphism = SpiMasterMorphism;
        let path = single_byte_transfer_path()?;
        let composed = interpret::<SpiMasterGraph, _>(
            &morphism,
            &path,
            |_| SpiAction::identity(),
            SpiAction::compose,
        );
        assert_eq!(composed.action_count(), 8);
        Ok(())
    }

    #[test]
    fn idle_state_has_cs_high() {
        let morphism = SpiMasterMorphism;
        let state = morphism.map_vertex(Vertex::new(0));
        assert!(!state.cs_active());
        assert!(state.sclk_idle());
    }

    #[test]
    fn mid_transfer_state_has_cs_low() {
        let morphism = SpiMasterMorphism;
        let state = morphism.map_vertex(Vertex::new(2));
        assert!(state.cs_active());
    }
}
