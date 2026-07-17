//! `gb-desktop` is the native desktop frontend for the Game Boy emulator.
//!
//! This binary crate is responsible for windowing, user input, audio output,
//! and framebuffer presentation on the host machine. It consumes the `gb-core`
//! library to drive emulation.

#![forbid(unsafe_code)]

fn main() {
    println!("RustBoy Desktop Emulator - Crate boundary established.");
    println!("Linked core: {}", gb_core::core_identity());
}
