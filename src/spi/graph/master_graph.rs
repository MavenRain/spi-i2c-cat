//! SPI master finite state machine as a free category graph.
//!
//! ```text
//! Idle(0) -> AssertCs(1) -> LoadBit(2) -> DriveEdge(3)
//!   -> SampleEdge(4) -> CheckDone(5) -> DeassertCs(6) -> Complete(7)
//!
//! Loop: CheckDone(5) -> LoadBit(2) (more bits)
//! Return: Complete(7) -> Idle(0)
//! ```

use comp_cat_rs::collapse::free_category::{Edge, FreeCategoryError, Graph, Path, Vertex};

/// Number of states in the SPI master FSM.
pub const SPI_MASTER_VERTICES: usize = 8;

/// Number of transitions in the SPI master FSM.
pub const SPI_MASTER_EDGES: usize = 9;

/// The SPI master FSM graph.
///
/// Vertices represent protocol states; edges represent transitions
/// triggered by bus conditions or internal events.
pub struct SpiMasterGraph;

/// Edge definitions (source -> target):
/// 0: Idle(0) -> AssertCs(1)
/// 1: AssertCs(1) -> LoadBit(2)
/// 2: LoadBit(2) -> DriveEdge(3)
/// 3: DriveEdge(3) -> SampleEdge(4)
/// 4: SampleEdge(4) -> CheckDone(5)
/// 5: CheckDone(5) -> LoadBit(2)        [loop: more bits]
/// 6: CheckDone(5) -> DeassertCs(6)     [done]
/// 7: DeassertCs(6) -> Complete(7)
/// 8: Complete(7) -> Idle(0)
const EDGE_TABLE: [(usize, usize); SPI_MASTER_EDGES] = [
    (0, 1), // start transfer
    (1, 2), // CS# asserted, load first bit
    (2, 3), // bit loaded, drive SCLK edge
    (3, 4), // SCLK driven, sample MISO
    (4, 5), // sampled, check if done
    (5, 2), // more bits, loop back
    (5, 6), // all bits done, deassert CS#
    (6, 7), // CS# deasserted
    (7, 0), // return to idle
];

impl Graph for SpiMasterGraph {
    fn vertex_count(&self) -> usize {
        SPI_MASTER_VERTICES
    }

    fn edge_count(&self) -> usize {
        SPI_MASTER_EDGES
    }

    fn source(&self, edge: Edge) -> Result<Vertex, FreeCategoryError> {
        EDGE_TABLE
            .get(edge.index())
            .map(|(src, _)| Vertex::new(*src))
            .ok_or(FreeCategoryError::EdgeOutOfBounds {
                edge,
                count: SPI_MASTER_EDGES,
            })
    }

    fn target(&self, edge: Edge) -> Result<Vertex, FreeCategoryError> {
        EDGE_TABLE
            .get(edge.index())
            .map(|(_, tgt)| Vertex::new(*tgt))
            .ok_or(FreeCategoryError::EdgeOutOfBounds {
                edge,
                count: SPI_MASTER_EDGES,
            })
    }
}

/// Build the main transfer path (no looping): Idle -> ... -> Complete -> Idle.
///
/// This is the linear path through edges 0,1,2,3,4,6,7,8
/// (skipping edge 5, the loop-back).
///
/// # Errors
///
/// Returns an error if path construction fails.
pub fn single_byte_transfer_path() -> Result<Path, FreeCategoryError> {
    let graph = SpiMasterGraph;
    // Edges: 0 (Idle->AssertCs), 1 (AssertCs->LoadBit),
    // 2 (LoadBit->DriveEdge), 3 (DriveEdge->SampleEdge),
    // 4 (SampleEdge->CheckDone), 6 (CheckDone->DeassertCs),
    // 7 (DeassertCs->Complete), 8 (Complete->Idle)
    [0, 1, 2, 3, 4, 6, 7, 8]
        .iter()
        .map(|&e| Path::singleton(&graph, Edge::new(e)))
        .try_fold(
            Path::identity(Vertex::new(0)),
            |acc, edge_path| acc.compose(edge_path?),
        )
}

/// Build the bit-transfer loop sub-path: `LoadBit` -> ... -> `CheckDone`.
///
/// This sub-path represents processing one bit within a transfer.
///
/// # Errors
///
/// Returns an error if path construction fails.
pub fn bit_loop_path() -> Result<Path, FreeCategoryError> {
    let graph = SpiMasterGraph;
    // Edges: 2 (LoadBit->DriveEdge), 3 (DriveEdge->SampleEdge),
    // 4 (SampleEdge->CheckDone)
    [2, 3, 4]
        .iter()
        .map(|&e| Path::singleton(&graph, Edge::new(e)))
        .try_fold(
            Path::identity(Vertex::new(2)),
            |acc, edge_path| acc.compose(edge_path?),
        )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn graph_dimensions() {
        let g = SpiMasterGraph;
        assert_eq!(g.vertex_count(), 8);
        assert_eq!(g.edge_count(), 9);
    }

    #[test]
    fn all_edges_have_valid_endpoints() -> Result<(), FreeCategoryError> {
        let g = SpiMasterGraph;
        (0..SPI_MASTER_EDGES).try_for_each(|k| {
            let s = g.source(Edge::new(k))?;
            let t = g.target(Edge::new(k))?;
            assert!(s.index() < SPI_MASTER_VERTICES);
            assert!(t.index() < SPI_MASTER_VERTICES);
            Ok(())
        })
    }

    #[test]
    fn out_of_bounds_edge_is_error() {
        let g = SpiMasterGraph;
        assert!(g.source(Edge::new(9)).is_err());
    }

    #[test]
    fn single_byte_path_starts_and_ends_at_idle() -> Result<(), FreeCategoryError> {
        let path = single_byte_transfer_path()?;
        assert_eq!(path.source().index(), 0); // Idle
        assert_eq!(path.target().index(), 0); // back to Idle
        assert_eq!(path.len(), 8);
        Ok(())
    }

    #[test]
    fn bit_loop_path_spans_load_to_check() -> Result<(), FreeCategoryError> {
        let path = bit_loop_path()?;
        assert_eq!(path.source().index(), 2); // LoadBit
        assert_eq!(path.target().index(), 5); // CheckDone
        assert_eq!(path.len(), 3);
        Ok(())
    }

    #[test]
    fn loop_edge_returns_to_load_bit() -> Result<(), FreeCategoryError> {
        let g = SpiMasterGraph;
        // Edge 5: CheckDone -> LoadBit
        assert_eq!(g.source(Edge::new(5))?.index(), 5);
        assert_eq!(g.target(Edge::new(5))?.index(), 2);
        Ok(())
    }
}
