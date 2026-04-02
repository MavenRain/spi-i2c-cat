//! Graph morphism mapping the SPI slave FSM into action descriptors.

use comp_cat_rs::collapse::free_category::{Edge, GraphMorphism, Vertex};

use crate::spi::graph::slave_graph::SpiSlaveGraph;
use crate::spi::interpret::descriptor::SpiAction;

/// Signal state at a given slave FSM vertex.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SpiSlaveSignalState {
    vertex: usize,
    selected: bool,
}

impl SpiSlaveSignalState {
    /// The vertex index.
    #[must_use]
    pub fn vertex(&self) -> usize {
        self.vertex
    }

    /// Whether the slave is currently selected (CS# low).
    #[must_use]
    pub fn selected(&self) -> bool {
        self.selected
    }
}

/// Maps `SpiSlaveGraph` vertices to signal states and edges to actions.
pub struct SpiSlaveMorphism;

impl GraphMorphism<SpiSlaveGraph> for SpiSlaveMorphism {
    type Object = SpiSlaveSignalState;
    type Morphism = SpiAction;

    fn map_vertex(&self, v: Vertex) -> SpiSlaveSignalState {
        match v.index() {
            0 | 6 => SpiSlaveSignalState {
                vertex: v.index(),
                selected: false,
            },
            _ => SpiSlaveSignalState {
                vertex: v.index(),
                selected: true,
            },
        }
    }

    fn map_edge(&self, e: Edge) -> SpiAction {
        match e.index() {
            0 => SpiAction::Detected,     // CS# falling edge
            1 | 5 => SpiAction::LoadBit,  // prepare to receive, more bits (loop)
            2 => SpiAction::SampleEdge,   // sample MOSI
            3 => SpiAction::DriveEdge,    // drive MISO
            4 => SpiAction::CheckDone,    // bit complete
            6 => SpiAction::Deselected,   // CS# rising edge
            7 => SpiAction::Complete,     // return to idle
            _ => SpiAction::Identity,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn idle_state_is_not_selected() {
        let morphism = SpiSlaveMorphism;
        let state = morphism.map_vertex(Vertex::new(0));
        assert!(!state.selected());
    }

    #[test]
    fn mid_transfer_state_is_selected() {
        let morphism = SpiSlaveMorphism;
        let state = morphism.map_vertex(Vertex::new(2));
        assert!(state.selected());
    }
}
