//! I2C action descriptors: morphism target type for the free category.

/// An action performed during an I2C FSM transition.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum I2cAction {
    /// No-op (identity morphism).
    Identity,
    /// Generate START condition (SDA falls while SCL high).
    Start,
    /// Generate STOP condition (SDA rises while SCL high).
    Stop,
    /// Generate repeated START.
    Restart,
    /// Send the address byte (7-bit address + R/W).
    SendAddress,
    /// Send one data byte (8 bits, MSB first).
    SendByte,
    /// Receive one data byte (8 bits, MSB first).
    ReceiveByte,
    /// Check ACK/NACK from the addressed device.
    CheckAck,
    /// Send ACK (pull SDA low on 9th clock).
    SendAck,
    /// Send NACK (release SDA high on 9th clock).
    SendNack,
    /// Transaction complete.
    Complete,
    /// Slave: START condition detected.
    DetectStart,
    /// Slave: receive address and check match.
    ReceiveAddress,
    /// Slave: check if received address matches.
    CheckMatch,
    /// Slave: STOP condition detected.
    DetectStop,
    /// Slave: clock stretching (hold SCL low).
    Stretch,
    /// Slave: transmit a byte to master.
    TransmitByte,
    /// Slave: wait for ACK/NACK from master.
    WaitAck,
    /// Error state (address NACK, arbitration loss).
    Error,
    /// A composed sequence of actions.
    Sequence(Vec<I2cAction>),
}

impl I2cAction {
    /// The identity action (no-op).
    #[must_use]
    pub fn identity() -> Self {
        Self::Identity
    }

    /// Compose two actions sequentially.
    #[must_use]
    pub fn compose(self, other: Self) -> Self {
        match (self, other) {
            (Self::Identity, b) => b,
            (a, Self::Identity) => a,
            (Self::Sequence(a), Self::Sequence(b)) => {
                Self::Sequence(a.into_iter().chain(b).collect())
            }
            (Self::Sequence(a), b) => {
                Self::Sequence(a.into_iter().chain(std::iter::once(b)).collect())
            }
            (a, Self::Sequence(b)) => {
                Self::Sequence(std::iter::once(a).chain(b).collect())
            }
            (a, b) => Self::Sequence(vec![a, b]),
        }
    }

    /// Number of atomic (non-sequence, non-identity) actions.
    #[must_use]
    pub fn action_count(&self) -> usize {
        match self {
            Self::Identity => 0,
            Self::Sequence(actions) => actions.iter().map(Self::action_count).sum(),
            _ => 1,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn identity_is_neutral() {
        let a = I2cAction::Start;
        assert_eq!(I2cAction::identity().compose(a.clone()), a);
        assert_eq!(a.clone().compose(I2cAction::identity()), a);
    }

    #[test]
    fn compose_counts() {
        let c = I2cAction::Start
            .compose(I2cAction::SendAddress)
            .compose(I2cAction::CheckAck);
        assert_eq!(c.action_count(), 3);
    }
}
