//! Braided monoidal structure for I2C multi-master arbitration.
//!
//! On a shared I2C bus, multiple masters may attempt transactions
//! simultaneously.  The braiding models the turn-taking order:
//! the master that wins arbitration executes first, and the loser
//! retries.
//!
//! The symmetric braiding `braid(A, B) = (B, A)` expresses the
//! fact that either master may win, and applying the braid twice
//! is the identity (involution).

use crate::error::Error;
use crate::i2c::sim::golden::{I2cSimResult, i2c_frame_golden};
use crate::i2c::transaction::I2cFrame;
use crate::primitives::address::I2cAddress7;

/// An I2C transaction attributed to a specific master.
#[derive(Debug, Clone)]
pub struct MasterTransaction {
    master_id: usize,
    frame: I2cFrame,
}

impl MasterTransaction {
    /// Create a new master-attributed transaction.
    #[must_use]
    pub fn new(master_id: usize, frame: I2cFrame) -> Self {
        Self { master_id, frame }
    }

    /// The master identifier.
    #[must_use]
    pub fn master_id(&self) -> usize {
        self.master_id
    }

    /// The I2C frame.
    pub fn frame(&self) -> &I2cFrame {
        &self.frame
    }
}

/// Arbitration outcome: which master won and which lost.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ArbitrationOutcome {
    winner_id: usize,
    loser_id: usize,
    winner_result: I2cSimResult,
}

impl ArbitrationOutcome {
    /// The ID of the master that won arbitration.
    #[must_use]
    pub fn winner_id(&self) -> usize {
        self.winner_id
    }

    /// The ID of the master that lost arbitration.
    #[must_use]
    pub fn loser_id(&self) -> usize {
        self.loser_id
    }

    /// The transaction result for the winner.
    #[must_use]
    pub fn winner_result(&self) -> &I2cSimResult {
        &self.winner_result
    }
}

/// Simulate arbitration between two masters on a shared bus.
///
/// In I2C arbitration, the master sending a lower address byte wins
/// (since SDA is open-drain: a 0 bit dominates a 1 bit).  The loser
/// detects the mismatch and backs off.
///
/// # Errors
///
/// Returns an error if the slave address is invalid.
pub fn i2c_arbitrate(
    a: &MasterTransaction,
    b: &MasterTransaction,
    slave_address: I2cAddress7,
) -> Result<ArbitrationOutcome, Error> {
    // The master with the lower address byte wins arbitration.
    // Address byte = (7-bit address << 1) | R/W bit.
    let a_addr_byte = a.frame().address().write_byte();
    let b_addr_byte = b.frame().address().write_byte();

    let (winner, loser) = if a_addr_byte <= b_addr_byte {
        (a, b)
    } else {
        (b, a)
    };

    let result = i2c_frame_golden(winner.frame(), slave_address, &[]);

    Ok(ArbitrationOutcome {
        winner_id: winner.master_id,
        loser_id: loser.master_id,
        winner_result: result,
    })
}

/// Braiding (swap): reverse the arbitration priority.
///
/// Symmetric monoidal braiding: `braid(A, B) = (B, A)`.
/// Applying twice is the identity.
#[must_use]
pub fn i2c_braid<A, B>(pair: (A, B)) -> (B, A) {
    (pair.1, pair.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lower_address_wins_arbitration() -> Result<(), Error> {
        let slave_addr = I2cAddress7::new(0x10)?;
        let master_a = MasterTransaction::new(
            0,
            I2cFrame::write(I2cAddress7::new(0x10)?, vec![0x42]),
        );
        let master_b = MasterTransaction::new(
            1,
            I2cFrame::write(I2cAddress7::new(0x20)?, vec![0x99]),
        );

        let outcome = i2c_arbitrate(&master_a, &master_b, slave_addr)?;
        // Master A has lower address (0x10 < 0x20), so it wins
        assert_eq!(outcome.winner_id(), 0);
        assert_eq!(outcome.loser_id(), 1);
        assert!(outcome.winner_result().address_acked());
        Ok(())
    }

    #[test]
    fn braid_swaps_pair() {
        assert_eq!(i2c_braid((1_u32, 2_u32)), (2, 1));
    }

    #[test]
    fn braid_is_involution() {
        let pair = (1_u32, 2_u32);
        assert_eq!(i2c_braid(i2c_braid(pair)), pair);
    }
}
