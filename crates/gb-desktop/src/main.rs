//! `gb-desktop` is the native desktop frontend for the Game Boy emulator.
//!
//! This binary crate is responsible for windowing, user input, audio output,
//! and framebuffer presentation on the host machine. It consumes the `gb-core`
//! library to drive emulation.

#![forbid(unsafe_code)]

use gb_core::{GameBoy, HardwareModel};

fn main() {
    println!("RustBoy Desktop Emulator - Crate boundary established.");

    // Construct a DMG GameBoy instance and inspect its selected model to verify
    // gb-core dependency connection.
    let gb = GameBoy::new(HardwareModel::Dmg);
    println!("Initialized Game Boy core with model: {:?}", gb.model());
}
