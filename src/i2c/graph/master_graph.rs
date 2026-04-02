//! I2C master finite state machine as a free category graph.
//!
//! ```text
//! Idle(0) -> Start(1) -> SendAddress(2) -> CheckAck(3)
//!   -> SendByte(4) or ReceiveByte(5)
//!   -> SendAck(6) / SendNack(7)
//!   -> Restart(8) -> SendAddress(2) [repeated start]
//!   -> Stop(9) -> Done(10) -> Idle(0)
//!   -> Error(11) [NACK on address]
//! ```

use comp_cat_rs::collapse::free_category::{Edge, FreeCategoryError, Graph, Path, Vertex};

/// Number of states in the I2C master FSM.
pub const I2C_MASTER_VERTICES: usize = 12;

/// Number of transitions in the I2C master FSM.
pub const I2C_MASTER_EDGES: usize = 16;

/// The I2C master FSM graph.
pub struct I2cMasterGraph;

/// Edge definitions:
///  0: Idle(0) -> Start(1)
///  1: Start(1) -> SendAddress(2)
///  2: SendAddress(2) -> CheckAck(3)
///  3: CheckAck(3) -> SendByte(4)      [ACK, write mode]
///  4: CheckAck(3) -> ReceiveByte(5)   [ACK, read mode]
///  5: CheckAck(3) -> Error(11)        [NACK]
///  6: SendByte(4) -> CheckAck(3)      [byte sent, wait ACK]
///  7: ReceiveByte(5) -> SendAck(6)    [more to read]
///  8: ReceiveByte(5) -> SendNack(7)   [last byte]
///  9: SendAck(6) -> ReceiveByte(5)    [continue reading]
/// 10: SendNack(7) -> Stop(9)          [end reading]
/// 11: SendByte(4) -> Restart(8)       [direction change]
/// 12: Restart(8) -> SendAddress(2)    [repeated start]
/// 13: CheckAck(3) -> Stop(9)          [no more data]
/// 14: Stop(9) -> Done(10)
/// 15: Done(10) -> Idle(0)
const EDGE_TABLE: [(usize, usize); I2C_MASTER_EDGES] = [
    (0, 1),   //  0: begin
    (1, 2),   //  1: START condition
    (2, 3),   //  2: address + R/W sent
    (3, 4),   //  3: ACK, write
    (3, 5),   //  4: ACK, read
    (3, 11),  //  5: NACK
    (4, 3),   //  6: byte written
    (5, 6),   //  7: byte read, more
    (5, 7),   //  8: byte read, last
    (6, 5),   //  9: continue reading
    (7, 9),   // 10: stop after NACK
    (4, 8),   // 11: restart after write
    (8, 2),   // 12: repeated start
    (3, 9),   // 13: done, stop
    (9, 10),  // 14: STOP condition
    (10, 0),  // 15: return to idle
];

impl Graph for I2cMasterGraph {
    fn vertex_count(&self) -> usize {
        I2C_MASTER_VERTICES
    }

    fn edge_count(&self) -> usize {
        I2C_MASTER_EDGES
    }

    fn source(&self, edge: Edge) -> Result<Vertex, FreeCategoryError> {
        EDGE_TABLE
            .get(edge.index())
            .map(|(src, _)| Vertex::new(*src))
            .ok_or(FreeCategoryError::EdgeOutOfBounds {
                edge,
                count: I2C_MASTER_EDGES,
            })
    }

    fn target(&self, edge: Edge) -> Result<Vertex, FreeCategoryError> {
        EDGE_TABLE
            .get(edge.index())
            .map(|(_, tgt)| Vertex::new(*tgt))
            .ok_or(FreeCategoryError::EdgeOutOfBounds {
                edge,
                count: I2C_MASTER_EDGES,
            })
    }
}

/// Build the single-byte write path:
/// ```text
/// Idle -> Start -> SendAddress -> CheckAck -> SendByte -> CheckAck -> Stop -> Done -> Idle
/// ```
///
/// # Errors
///
/// Returns an error if path construction fails.
pub fn single_byte_write_path() -> Result<Path, FreeCategoryError> {
    let graph = I2cMasterGraph;
    // Edges: 0 (Idle->Start), 1 (Start->SendAddr), 2 (SendAddr->CheckAck),
    // 3 (CheckAck->SendByte), 6 (SendByte->CheckAck), 13 (CheckAck->Stop),
    // 14 (Stop->Done), 15 (Done->Idle)
    [0, 1, 2, 3, 6, 13, 14, 15]
        .iter()
        .map(|&e| Path::singleton(&graph, Edge::new(e)))
        .try_fold(
            Path::identity(Vertex::new(0)),
            |acc, edge_path| acc.compose(edge_path?),
        )
}

/// Build the single-byte read path:
/// ```text
/// Idle -> Start -> SendAddress -> CheckAck -> ReceiveByte -> SendNack -> Stop -> Done -> Idle
/// ```
///
/// # Errors
///
/// Returns an error if path construction fails.
pub fn single_byte_read_path() -> Result<Path, FreeCategoryError> {
    let graph = I2cMasterGraph;
    // Edges: 0, 1, 2, 4 (CheckAck->ReceiveByte), 8 (ReceiveByte->SendNack),
    // 10 (SendNack->Stop), 14, 15
    [0, 1, 2, 4, 8, 10, 14, 15]
        .iter()
        .map(|&e| Path::singleton(&graph, Edge::new(e)))
        .try_fold(
            Path::identity(Vertex::new(0)),
            |acc, edge_path| acc.compose(edge_path?),
        )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn graph_dimensions() {
        let g = I2cMasterGraph;
        assert_eq!(g.vertex_count(), 12);
        assert_eq!(g.edge_count(), 16);
    }

    #[test]
    fn all_edges_valid() -> Result<(), FreeCategoryError> {
        let g = I2cMasterGraph;
        (0..I2C_MASTER_EDGES).try_for_each(|k| {
            let s = g.source(Edge::new(k))?;
            let t = g.target(Edge::new(k))?;
            assert!(s.index() < I2C_MASTER_VERTICES);
            assert!(t.index() < I2C_MASTER_VERTICES);
            Ok(())
        })
    }

    #[test]
    fn write_path_is_round_trip() -> Result<(), FreeCategoryError> {
        let path = single_byte_write_path()?;
        assert_eq!(path.source().index(), 0);
        assert_eq!(path.target().index(), 0);
        assert_eq!(path.len(), 8);
        Ok(())
    }

    #[test]
    fn read_path_is_round_trip() -> Result<(), FreeCategoryError> {
        let path = single_byte_read_path()?;
        assert_eq!(path.source().index(), 0);
        assert_eq!(path.target().index(), 0);
        assert_eq!(path.len(), 8);
        Ok(())
    }

    #[test]
    fn nack_edge_goes_to_error() -> Result<(), FreeCategoryError> {
        let g = I2cMasterGraph;
        assert_eq!(g.source(Edge::new(5))?.index(), 3); // CheckAck
        assert_eq!(g.target(Edge::new(5))?.index(), 11); // Error
        Ok(())
    }

    #[test]
    fn restart_edge_loops_to_send_address() -> Result<(), FreeCategoryError> {
        let g = I2cMasterGraph;
        assert_eq!(g.source(Edge::new(12))?.index(), 8); // Restart
        assert_eq!(g.target(Edge::new(12))?.index(), 2); // SendAddress
        Ok(())
    }
}
