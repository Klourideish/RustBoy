//! `gb-testkit` contains reusable headless testing and diagnostic tools.
//!
//! This crate is designed to drive headless ROM execution, trace comparisons,
//! and other diagnostic functions to validate emulator correctness. It depends
//! on `gb-core` but is not referenced by it.

#![forbid(unsafe_code)]

/// Demonstrates linking to the `gb-core` crate by retrieving its identity.
pub fn testkit_identity() -> String {
    format!("gb-testkit (linked to: {})", gb_core::core_identity())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_testkit_identity() {
        assert_eq!(testkit_identity(), "gb-testkit (linked to: gb-core)");
    }
}
