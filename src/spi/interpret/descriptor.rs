//! SPI action descriptors: morphism target type for the free category.
//!
//! Each edge in the SPI FSM graph maps to an [`SpiAction`] describing
//! what the HDL module should do on that transition.  The `compose`
//! operation assembles actions into complete transfer sequences.

/// An action performed during an SPI FSM transition.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SpiAction {
    /// No-op (identity morphism).
    Identity,
    /// Assert chip select (drive CS# low).
    AssertCs,
    /// Deassert chip select (drive CS# high).
    DeassertCs,
    /// Load the next TX bit onto MOSI.
    LoadBit,
    /// Drive an SCLK edge (toggle clock).
    DriveEdge,
    /// Sample the MISO line into the RX shift register.
    SampleEdge,
    /// Check if all bits have been transferred.
    CheckDone,
    /// Transfer complete, return to idle.
    Complete,
    /// Slave: CS# falling edge detected.
    Detected,
    /// Slave: CS# rising edge, deselected.
    Deselected,
    /// A composed sequence of actions.
    Sequence(Vec<SpiAction>),
}

impl SpiAction {
    /// The identity action (no-op).
    #[must_use]
    pub fn identity() -> Self {
        Self::Identity
    }

    /// Compose two actions sequentially.
    ///
    /// This is the `comp_fn` for
    /// [`interpret`](comp_cat_rs::collapse::free_category::interpret).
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

impl std::fmt::Display for SpiAction {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Identity => write!(f, "nop"),
            Self::AssertCs => write!(f, "assert_cs"),
            Self::DeassertCs => write!(f, "deassert_cs"),
            Self::LoadBit => write!(f, "load_bit"),
            Self::DriveEdge => write!(f, "drive_edge"),
            Self::SampleEdge => write!(f, "sample_edge"),
            Self::CheckDone => write!(f, "check_done"),
            Self::Complete => write!(f, "complete"),
            Self::Detected => write!(f, "detected"),
            Self::Deselected => write!(f, "deselected"),
            Self::Sequence(actions) => {
                write!(f, "[")?;
                actions.iter().enumerate().try_for_each(|(i, a)| {
                    if i > 0 {
                        write!(f, ", ")?;
                    }
                    write!(f, "{a}")
                })?;
                write!(f, "]")
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn identity_is_neutral() {
        let a = SpiAction::AssertCs;
        assert_eq!(SpiAction::identity().compose(a.clone()), a);
    }

    #[test]
    fn identity_is_neutral_right() {
        let a = SpiAction::LoadBit;
        assert_eq!(a.clone().compose(SpiAction::identity()), a);
    }

    #[test]
    fn compose_two_actions() {
        let c = SpiAction::AssertCs.compose(SpiAction::LoadBit);
        assert_eq!(c.action_count(), 2);
    }

    #[test]
    fn compose_is_associative_in_count() {
        let a = SpiAction::AssertCs;
        let b = SpiAction::LoadBit;
        let c = SpiAction::DriveEdge;
        let left = a.clone().compose(b.clone()).compose(c.clone());
        let right = a.compose(b.compose(c));
        assert_eq!(left.action_count(), 3);
        assert_eq!(right.action_count(), 3);
    }
}
