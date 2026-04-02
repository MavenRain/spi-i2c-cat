//! Graph morphism mapping the I2C master FSM into action descriptors.

use comp_cat_rs::collapse::free_category::{Edge, GraphMorphism, Vertex};

use crate::i2c::graph::master_graph::I2cMasterGraph;
use crate::i2c::interpret::descriptor::I2cAction;

/// Bus state at a given I2C master FSM vertex.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct I2cMasterBusState {
    vertex: usize,
    bus_busy: bool,
}

impl I2cMasterBusState {
    /// The vertex index.
    #[must_use]
    pub fn vertex(&self) -> usize {
        self.vertex
    }

    /// Whether the bus is busy (between START and STOP).
    #[must_use]
    pub fn bus_busy(&self) -> bool {
        self.bus_busy
    }
}

/// Maps `I2cMasterGraph` vertices to bus states and edges to actions.
pub struct I2cMasterMorphism;

impl GraphMorphism<I2cMasterGraph> for I2cMasterMorphism {
    type Object = I2cMasterBusState;
    type Morphism = I2cAction;

    fn map_vertex(&self, v: Vertex) -> I2cMasterBusState {
        match v.index() {
            // Idle(0), Done(10), Error(11): bus free / bus released after error
            0 | 10 | 11 => I2cMasterBusState {
                vertex: v.index(),
                bus_busy: false,
            },
            // All other states: bus busy
            _ => I2cMasterBusState {
                vertex: v.index(),
                bus_busy: true,
            },
        }
    }

    fn map_edge(&self, e: Edge) -> I2cAction {
        match e.index() {
            0 => I2cAction::Start,              //  0: Idle -> Start
            1 | 12 => I2cAction::SendAddress,   //  1: Start -> SendAddress, 12: Restart -> SendAddress
            2 | 6 => I2cAction::CheckAck,       //  2: SendAddress -> CheckAck, 6: SendByte -> CheckAck
            3 => I2cAction::SendByte,            //  3: CheckAck -> SendByte (write)
            4 | 9 => I2cAction::ReceiveByte,    //  4: CheckAck -> ReceiveByte (read), 9: SendAck -> ReceiveByte
            5 => I2cAction::Error,               //  5: CheckAck -> Error (NACK)
            7 => I2cAction::SendAck,             //  7: ReceiveByte -> SendAck
            8 => I2cAction::SendNack,            //  8: ReceiveByte -> SendNack
            10 | 13 => I2cAction::Stop,         // 10: SendNack -> Stop, 13: CheckAck -> Stop
            11 => I2cAction::Restart,            // 11: SendByte -> Restart
            14 | 15 => I2cAction::Complete,     // 14: Stop -> Done, 15: Done -> Idle
            _ => I2cAction::Identity,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use comp_cat_rs::collapse::free_category::interpret;
    use crate::i2c::graph::master_graph::{
        I2cMasterGraph, single_byte_write_path, single_byte_read_path,
    };

    #[test]
    fn write_path_has_8_actions() -> Result<(), crate::error::Error> {
        let morphism = I2cMasterMorphism;
        let path = single_byte_write_path()?;
        let composed = interpret::<I2cMasterGraph, _>(
            &morphism,
            &path,
            |_| I2cAction::identity(),
            I2cAction::compose,
        );
        assert_eq!(composed.action_count(), 8);
        Ok(())
    }

    #[test]
    fn read_path_has_8_actions() -> Result<(), crate::error::Error> {
        let morphism = I2cMasterMorphism;
        let path = single_byte_read_path()?;
        let composed = interpret::<I2cMasterGraph, _>(
            &morphism,
            &path,
            |_| I2cAction::identity(),
            I2cAction::compose,
        );
        assert_eq!(composed.action_count(), 8);
        Ok(())
    }

    #[test]
    fn idle_state_bus_not_busy() {
        let morphism = I2cMasterMorphism;
        assert!(!morphism.map_vertex(Vertex::new(0)).bus_busy());
    }

    #[test]
    fn mid_transfer_bus_busy() {
        let morphism = I2cMasterMorphism;
        assert!(morphism.map_vertex(Vertex::new(4)).bus_busy());
    }
}
