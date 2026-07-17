//! `gb-testkit` contains reusable headless testing and diagnostic tools.
//!
//! This crate is designed to drive headless ROM execution, trace comparisons,
//! and other diagnostic functions to validate emulator correctness. It depends
//! on `gb-core` but is not referenced by it.

#![forbid(unsafe_code)]

use gb_core::{Address, GameBoy, HardwareModel, Requester, RoutedTransaction, TransactionKind};

/// Verifies that testkit can construct and interact with the GameBoy core.
#[must_use]
pub fn verify_core_connection() -> bool {
    let gb = GameBoy::new(HardwareModel::Dmg);
    gb.model() == HardwareModel::Dmg
}

/// Verifies that testkit can construct a transaction using the public API.
#[must_use]
pub fn verify_transaction_construction() -> bool {
    let addr = Address::new(0xC000);

    let read_tx = RoutedTransaction::new_read(Requester::Cpu, addr);
    let write_tx = RoutedTransaction::new_write(Requester::Dma, addr, 0x42);

    let read_valid = read_tx.requester() == Requester::Cpu
        && read_tx.address() == addr
        && read_tx.kind() == TransactionKind::Read
        && matches!(read_tx, RoutedTransaction::Read { .. });

    let write_valid = write_tx.requester() == Requester::Dma
        && write_tx.address() == addr
        && write_tx.kind() == TransactionKind::Write
        && matches!(write_tx, RoutedTransaction::Write { value: 0x42, .. });

    read_valid && write_valid
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_testkit_core_connection() {
        assert!(verify_core_connection());
    }

    #[test]
    fn test_testkit_transaction_construction() {
        assert!(verify_transaction_construction());
    }
}
