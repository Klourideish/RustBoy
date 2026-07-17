//! `gb-core` is the platform-independent emulation core for the Game Boy (DMG) emulator.
//!
//! This crate is designed to own all emulated Game Boy hardware logic (CPU, memory bus,
//! cartridge models, PPU, APU, timers, and scheduler) without depending on the host's
//! operating system or presentation layer (graphics, audio, windowing, or input devices).

#![forbid(unsafe_code)]

mod address;
mod core;
mod model;
mod router;
mod transaction;

pub use crate::address::Address;
pub use crate::core::GameBoy;
pub use crate::model::HardwareModel;
pub use crate::transaction::{Requester, RoutedTransaction, TransactionKind};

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

    #[test]
    fn test_deterministic_address_construction() {
        let addr1 = Address::new(0x1234);
        let addr2 = Address::new(0x1234);
        assert_eq!(addr1.value(), 0x1234);
        assert_eq!(addr2.value(), 0x1234);
    }

    #[test]
    fn test_address_equality() {
        let addr1 = Address::new(0x1234);
        let addr2 = Address::new(0x1234);
        let addr3 = Address::new(0x5678);
        assert_eq!(addr1, addr2);
        assert_ne!(addr1, addr3);
    }

    #[test]
    fn test_address_ordering() {
        let addr1 = Address::new(0x1234);
        let addr2 = Address::new(0x5678);
        assert!(addr1 < addr2);
        assert!(addr2 > addr1);
    }

    #[test]
    fn test_requester_equality() {
        assert_eq!(Requester::Cpu, Requester::Cpu);
        assert_eq!(Requester::Dma, Requester::Dma);
        assert_ne!(Requester::Cpu, Requester::Dma);
    }

    #[test]
    fn test_cpu_read_transaction() {
        let addr = Address::new(0x1000);
        let tx = RoutedTransaction::new_read(Requester::Cpu, addr);
        assert_eq!(tx.requester(), Requester::Cpu);
        assert_eq!(tx.address(), addr);
        assert_eq!(tx.kind(), TransactionKind::Read);
        assert_eq!(tx.write_value(), None);
    }

    #[test]
    fn test_cpu_write_transaction() {
        let addr = Address::new(0x2000);
        let tx = RoutedTransaction::new_write(Requester::Cpu, addr, 0x55);
        assert_eq!(tx.requester(), Requester::Cpu);
        assert_eq!(tx.address(), addr);
        assert_eq!(tx.kind(), TransactionKind::Write);
        assert_eq!(tx.write_value(), Some(0x55));
    }

    #[test]
    fn test_dma_read_transaction() {
        let addr = Address::new(0x3000);
        let tx = RoutedTransaction::new_read(Requester::Dma, addr);
        assert_eq!(tx.requester(), Requester::Dma);
        assert_eq!(tx.address(), addr);
        assert_eq!(tx.kind(), TransactionKind::Read);
        assert_eq!(tx.write_value(), None);
    }

    #[test]
    fn test_dma_write_transaction() {
        let addr = Address::new(0x4000);
        let tx = RoutedTransaction::new_write(Requester::Dma, addr, 0xAA);
        assert_eq!(tx.requester(), Requester::Dma);
        assert_eq!(tx.address(), addr);
        assert_eq!(tx.kind(), TransactionKind::Write);
        assert_eq!(tx.write_value(), Some(0xAA));
    }
}
