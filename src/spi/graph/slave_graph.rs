//! SPI slave finite state machine as a free category graph.
//!
//! ```text
//! Idle(0) -> Detected(1) -> ReceiveBit(2) -> SampleEdge(3)
//!   -> DriveEdge(4) -> CheckDone(5) -> Deselected(6)
//!
//! Loop: CheckDone(5) -> ReceiveBit(2)
//! Return: Deselected(6) -> Idle(0)
//! ```

use comp_cat_rs::collapse::free_category::{Edge, FreeCategoryError, Graph, Vertex};

/// Number of states in the SPI slave FSM.
pub const SPI_SLAVE_VERTICES: usize = 7;

/// Number of transitions in the SPI slave FSM.
pub const SPI_SLAVE_EDGES: usize = 8;

/// The SPI slave FSM graph.
pub struct SpiSlaveGraph;

/// Edge definitions:
/// 0: Idle(0) -> Detected(1)           [CS# falling edge]
/// 1: Detected(1) -> ReceiveBit(2)     [prepare to receive]
/// 2: ReceiveBit(2) -> SampleEdge(3)   [SCLK edge: sample MOSI]
/// 3: SampleEdge(3) -> DriveEdge(4)    [SCLK edge: drive MISO]
/// 4: DriveEdge(4) -> CheckDone(5)     [bit complete]
/// 5: CheckDone(5) -> ReceiveBit(2)    [loop: more bits]
/// 6: CheckDone(5) -> Deselected(6)    [CS# rising edge]
/// 7: Deselected(6) -> Idle(0)         [return to idle]
const EDGE_TABLE: [(usize, usize); SPI_SLAVE_EDGES] = [
    (0, 1), // CS# asserted
    (1, 2), // start receiving
    (2, 3), // sample MOSI
    (3, 4), // drive MISO
    (4, 5), // check if byte done
    (5, 2), // more bits
    (5, 6), // deselected
    (6, 0), // return to idle
];

impl Graph for SpiSlaveGraph {
    fn vertex_count(&self) -> usize {
        SPI_SLAVE_VERTICES
    }

    fn edge_count(&self) -> usize {
        SPI_SLAVE_EDGES
    }

    fn source(&self, edge: Edge) -> Result<Vertex, FreeCategoryError> {
        EDGE_TABLE
            .get(edge.index())
            .map(|(src, _)| Vertex::new(*src))
            .ok_or(FreeCategoryError::EdgeOutOfBounds {
                edge,
                count: SPI_SLAVE_EDGES,
            })
    }

    fn target(&self, edge: Edge) -> Result<Vertex, FreeCategoryError> {
        EDGE_TABLE
            .get(edge.index())
            .map(|(_, tgt)| Vertex::new(*tgt))
            .ok_or(FreeCategoryError::EdgeOutOfBounds {
                edge,
                count: SPI_SLAVE_EDGES,
            })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use comp_cat_rs::collapse::free_category::Path;

    #[test]
    fn graph_dimensions() {
        let g = SpiSlaveGraph;
        assert_eq!(g.vertex_count(), 7);
        assert_eq!(g.edge_count(), 8);
    }

    #[test]
    fn all_edges_valid() -> Result<(), FreeCategoryError> {
        let g = SpiSlaveGraph;
        (0..SPI_SLAVE_EDGES).try_for_each(|k| {
            let s = g.source(Edge::new(k))?;
            let t = g.target(Edge::new(k))?;
            assert!(s.index() < SPI_SLAVE_VERTICES);
            assert!(t.index() < SPI_SLAVE_VERTICES);
            Ok(())
        })
    }

    #[test]
    fn single_byte_receive_path() -> Result<(), FreeCategoryError> {
        let graph = SpiSlaveGraph;
        // Idle -> Detected -> ReceiveBit -> SampleEdge -> DriveEdge
        // -> CheckDone -> Deselected -> Idle
        let path = [0, 1, 2, 3, 4, 6, 7]
            .iter()
            .map(|&e| Path::singleton(&graph, Edge::new(e)))
            .try_fold(
                Path::identity(Vertex::new(0)),
                |acc, edge_path| acc.compose(edge_path?),
            )?;
        assert_eq!(path.source().index(), 0);
        assert_eq!(path.target().index(), 0);
        assert_eq!(path.len(), 7);
        Ok(())
    }
}
