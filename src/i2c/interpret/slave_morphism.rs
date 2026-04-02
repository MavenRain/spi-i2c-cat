//! Graph morphism mapping the I2C slave FSM into action descriptors.

use comp_cat_rs::collapse::free_category::{Edge, GraphMorphism, Vertex};

use crate::i2c::graph::slave_graph::I2cSlaveGraph;
use crate::i2c::interpret::descriptor::I2cAction;

/// State of the I2C slave at a given FSM vertex.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct I2cSlaveState {
    vertex: usize,
    addressed: bool,
    stretching: bool,
}

impl I2cSlaveState {
    /// The vertex index.
    #[must_use]
    pub fn vertex(&self) -> usize {
        self.vertex
    }

    /// Whether the slave has been addressed by the master.
    #[must_use]
    pub fn addressed(&self) -> bool {
        self.addressed
    }

    /// Whether the slave is currently stretching the clock.
    #[must_use]
    pub fn stretching(&self) -> bool {
        self.stretching
    }
}

/// Maps `I2cSlaveGraph` vertices to slave states and edges to actions.
pub struct I2cSlaveMorphism;

impl GraphMorphism<I2cSlaveGraph> for I2cSlaveMorphism {
    type Object = I2cSlaveState;
    type Morphism = I2cAction;

    fn map_vertex(&self, v: Vertex) -> I2cSlaveState {
        match v.index() {
            // Idle(0), DetectStart(1), ReceiveAddress(2), CheckMatch(3): not yet addressed; SendNack(5): rejected
            0 | 1 | 2 | 3 | 5 => I2cSlaveState {
                vertex: v.index(),
                addressed: false,
                stretching: false,
            },
            // Stretch(10): addressed and stretching
            10 => I2cSlaveState {
                vertex: v.index(),
                addressed: true,
                stretching: true,
            },
            // SendAck(4), ReceiveByte(6), TransmitByte(7), WaitAck(8), DetectStop(9)
            _ => I2cSlaveState {
                vertex: v.index(),
                addressed: true,
                stretching: false,
            },
        }
    }

    fn map_edge(&self, e: Edge) -> I2cAction {
        match e.index() {
            0 => I2cAction::DetectStart,         //  0: Idle -> DetectStart
            1 => I2cAction::ReceiveAddress,      //  1: DetectStart -> ReceiveAddress
            2 => I2cAction::CheckMatch,          //  2: ReceiveAddress -> CheckMatch
            3 | 8 => I2cAction::SendAck,         //  3: CheckMatch -> SendAck (match), 8: ReceiveByte -> SendAck
            4 => I2cAction::SendNack,            //  4: CheckMatch -> SendNack (no match)
            5 | 14 => I2cAction::Complete,       //  5: SendNack -> Idle, 14: DetectStop -> Idle
            6 | 10 => I2cAction::ReceiveByte,   //  6: SendAck -> ReceiveByte (write), 10: Stretch -> ReceiveByte (resume)
            7 | 12 => I2cAction::TransmitByte,  //  7: SendAck -> TransmitByte (read), 12: WaitAck -> TransmitByte (ACK)
            9 => I2cAction::Stretch,             //  9: ReceiveByte -> Stretch
            11 => I2cAction::WaitAck,            // 11: TransmitByte -> WaitAck
            13 => I2cAction::DetectStop,         // 13: WaitAck -> DetectStop (NACK)
            _ => I2cAction::Identity,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use comp_cat_rs::collapse::free_category::interpret;
    use crate::i2c::graph::slave_graph::{I2cSlaveGraph, single_byte_write_receive_path};

    #[test]
    fn write_receive_path_has_6_actions() -> Result<(), crate::error::Error> {
        let morphism = I2cSlaveMorphism;
        let path = single_byte_write_receive_path()?;
        let composed = interpret::<I2cSlaveGraph, _>(
            &morphism,
            &path,
            |_| I2cAction::identity(),
            I2cAction::compose,
        );
        assert_eq!(composed.action_count(), 6);
        Ok(())
    }

    #[test]
    fn idle_state_not_addressed() {
        let morphism = I2cSlaveMorphism;
        assert!(!morphism.map_vertex(Vertex::new(0)).addressed());
    }

    #[test]
    fn stretch_state_is_stretching() {
        let morphism = I2cSlaveMorphism;
        let state = morphism.map_vertex(Vertex::new(10));
        assert!(state.addressed());
        assert!(state.stretching());
    }
}
