//! `gb-core` is the platform-independent emulation core for the Game Boy (DMG) emulator.
//!
//! This crate is designed to own all emulated Game Boy hardware logic (CPU, memory bus,
//! cartridge models, PPU, APU, timers, and scheduler) without depending on the host's
//! operating system or presentation layer (graphics, audio, windowing, or input devices).
//!
//! Currently, this crate only establishes the architectural boundaries and does not contain
//! any emulation implementation.

#![forbid(unsafe_code)]

/// A minimal identity item to verify the library boundary.
pub fn core_identity() -> &'static str {
    "gb-core"
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_core_identity() {
        assert_eq!(core_identity(), "gb-core");
    }
}
