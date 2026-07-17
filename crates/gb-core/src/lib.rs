//! `gb-core` is the platform-independent emulation core for the Game Boy (DMG) emulator.
//!
//! This crate is designed to own all emulated Game Boy hardware logic (CPU, memory bus,
//! cartridge models, PPU, APU, timers, and scheduler) without depending on the host's
//! operating system or presentation layer (graphics, audio, windowing, or input devices).

#![forbid(unsafe_code)]

mod core;
mod model;

pub use crate::core::GameBoy;
pub use crate::model::HardwareModel;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_dmg_construction() {
        let gb = GameBoy::new(HardwareModel::Dmg);
        assert_eq!(gb.model(), HardwareModel::Dmg);
    }

    #[test]
    fn test_reset_preserves_model() {
        let mut gb = GameBoy::new(HardwareModel::Dmg);
        assert_eq!(gb.model(), HardwareModel::Dmg);
        gb.reset();
        assert_eq!(gb.model(), HardwareModel::Dmg);
    }

    #[test]
    fn test_determinism() {
        let gb1 = GameBoy::new(HardwareModel::Dmg);
        let gb2 = GameBoy::new(HardwareModel::Dmg);
        assert_eq!(gb1.model(), gb2.model());
    }
}
