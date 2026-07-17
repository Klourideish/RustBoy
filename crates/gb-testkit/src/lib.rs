//! `gb-testkit` contains reusable headless testing and diagnostic tools.
//!
//! This crate is designed to drive headless ROM execution, trace comparisons,
//! and other diagnostic functions to validate emulator correctness. It depends
//! on `gb-core` but is not referenced by it.

#![forbid(unsafe_code)]

use gb_core::{GameBoy, HardwareModel};

/// Verifies that testkit can construct and interact with the GameBoy core.
#[must_use]
pub fn verify_core_connection() -> bool {
    let gb = GameBoy::new(HardwareModel::Dmg);
    gb.model() == HardwareModel::Dmg
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_testkit_core_connection() {
        assert!(verify_core_connection());
    }
}
