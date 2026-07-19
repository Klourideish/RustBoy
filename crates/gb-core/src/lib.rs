//! `gb-core` is the platform-independent emulation core for the Game Boy (DMG) emulator.
//!
//! This crate is designed to own all emulated Game Boy hardware logic (CPU, memory bus,
//! cartridge models, PPU, APU, timers, and scheduler) without depending on the host's
//! operating system or presentation layer (graphics, audio, windowing, or input devices).

#![forbid(unsafe_code)]

mod address;
mod bus;
mod core;
mod cpu;
mod instruction;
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
        assert!(matches!(tx, RoutedTransaction::Read { .. }));
    }

    #[test]
    fn test_cpu_write_transaction() {
        let addr = Address::new(0x2000);
        let tx = RoutedTransaction::new_write(Requester::Cpu, addr, 0x55);
        assert_eq!(tx.requester(), Requester::Cpu);
        assert_eq!(tx.address(), addr);
        assert_eq!(tx.kind(), TransactionKind::Write);
        assert!(matches!(tx, RoutedTransaction::Write { value: 0x55, .. }));
    }

    #[test]
    fn test_dma_read_transaction() {
        let addr = Address::new(0x3000);
        let tx = RoutedTransaction::new_read(Requester::Dma, addr);
        assert_eq!(tx.requester(), Requester::Dma);
        assert_eq!(tx.address(), addr);
        assert_eq!(tx.kind(), TransactionKind::Read);
        assert!(matches!(tx, RoutedTransaction::Read { .. }));
    }

    #[test]
    fn test_dma_write_transaction() {
        let addr = Address::new(0x4000);
        let tx = RoutedTransaction::new_write(Requester::Dma, addr, 0xAA);
        assert_eq!(tx.requester(), Requester::Dma);
        assert_eq!(tx.address(), addr);
        assert_eq!(tx.kind(), TransactionKind::Write);
        assert!(matches!(tx, RoutedTransaction::Write { value: 0xAA, .. }));
    }

    use crate::bus::BusResult;
    use crate::router::RouteOwner;

    #[test]
    fn test_newly_created_wram_reads_as_zero() {
        let mut gb = GameBoy::new(HardwareModel::Dmg);
        for addr in [0xC000, 0xCFFF, 0xDFFF] {
            let tx = RoutedTransaction::new_read(Requester::Cpu, Address::new(addr));
            assert_eq!(gb.execute_transaction(tx), BusResult::Read(0));
        }
    }

    #[test]
    fn test_newly_created_hram_reads_as_zero() {
        let mut gb = GameBoy::new(HardwareModel::Dmg);
        for addr in [0xFF80, 0xFFC0, 0xFFFE] {
            let tx = RoutedTransaction::new_read(Requester::Cpu, Address::new(addr));
            assert_eq!(gb.execute_transaction(tx), BusResult::Read(0));
        }
    }

    #[test]
    fn test_wram_write_read() {
        let mut gb = GameBoy::new(HardwareModel::Dmg);
        let write_tx = RoutedTransaction::new_write(Requester::Cpu, Address::new(0xC500), 0x5A);
        let write_res = gb.execute_transaction(write_tx);
        assert_eq!(write_res, BusResult::WriteComplete);

        let read_tx = RoutedTransaction::new_read(Requester::Cpu, Address::new(0xC500));
        let read_res = gb.execute_transaction(read_tx);
        assert_eq!(read_res, BusResult::Read(0x5A));
    }

    #[test]
    fn test_hram_write_read() {
        let mut gb = GameBoy::new(HardwareModel::Dmg);
        let write_tx = RoutedTransaction::new_write(Requester::Cpu, Address::new(0xFF90), 0xA5);
        let write_res = gb.execute_transaction(write_tx);
        assert_eq!(write_res, BusResult::WriteComplete);

        let read_tx = RoutedTransaction::new_read(Requester::Cpu, Address::new(0xFF90));
        let read_res = gb.execute_transaction(read_tx);
        assert_eq!(read_res, BusResult::Read(0xA5));
    }

    #[test]
    fn test_wram_boundary_addresses() {
        let mut gb = GameBoy::new(HardwareModel::Dmg);
        // 0xC000
        let tx_c000_w = RoutedTransaction::new_write(Requester::Cpu, Address::new(0xC000), 0x11);
        assert_eq!(gb.execute_transaction(tx_c000_w), BusResult::WriteComplete);
        let tx_c000_r = RoutedTransaction::new_read(Requester::Cpu, Address::new(0xC000));
        assert_eq!(gb.execute_transaction(tx_c000_r), BusResult::Read(0x11));

        // 0xDFFF
        let tx_dfff_w = RoutedTransaction::new_write(Requester::Cpu, Address::new(0xDFFF), 0x22);
        assert_eq!(gb.execute_transaction(tx_dfff_w), BusResult::WriteComplete);
        let tx_dfff_r = RoutedTransaction::new_read(Requester::Cpu, Address::new(0xDFFF));
        assert_eq!(gb.execute_transaction(tx_dfff_r), BusResult::Read(0x22));
    }

    #[test]
    fn test_hram_boundary_addresses() {
        let mut gb = GameBoy::new(HardwareModel::Dmg);
        // 0xFF80
        let tx_ff80_w = RoutedTransaction::new_write(Requester::Cpu, Address::new(0xFF80), 0x33);
        assert_eq!(gb.execute_transaction(tx_ff80_w), BusResult::WriteComplete);
        let tx_ff80_r = RoutedTransaction::new_read(Requester::Cpu, Address::new(0xFF80));
        assert_eq!(gb.execute_transaction(tx_ff80_r), BusResult::Read(0x33));

        // 0xFFFE
        let tx_fffe_w = RoutedTransaction::new_write(Requester::Cpu, Address::new(0xFFFE), 0x44);
        assert_eq!(gb.execute_transaction(tx_fffe_w), BusResult::WriteComplete);
        let tx_fffe_r = RoutedTransaction::new_read(Requester::Cpu, Address::new(0xFFFE));
        assert_eq!(gb.execute_transaction(tx_fffe_r), BusResult::Read(0x44));
    }

    #[test]
    fn test_echo_ram_aliasing_and_boundaries() {
        let mut gb = GameBoy::new(HardwareModel::Dmg);

        // Write through direct WRAM (0xC000) and read through Echo RAM (0xE000)
        let tx_w = RoutedTransaction::new_write(Requester::Cpu, Address::new(0xC000), 0xBB);
        assert_eq!(gb.execute_transaction(tx_w), BusResult::WriteComplete);
        let tx_r = RoutedTransaction::new_read(Requester::Cpu, Address::new(0xE000));
        assert_eq!(gb.execute_transaction(tx_r), BusResult::Read(0xBB));

        // Write through Echo RAM (0xFDFF) and read through direct WRAM (0xDDFF)
        let tx_w2 = RoutedTransaction::new_write(Requester::Cpu, Address::new(0xFDFF), 0xCC);
        assert_eq!(gb.execute_transaction(tx_w2), BusResult::WriteComplete);
        let tx_r2 = RoutedTransaction::new_read(Requester::Cpu, Address::new(0xDDFF));
        assert_eq!(gb.execute_transaction(tx_r2), BusResult::Read(0xCC));
    }

    #[test]
    fn test_unfinished_regions_return_unimplemented() {
        let mut gb = GameBoy::new(HardwareModel::Dmg);

        let test_cases = [
            (0x0000, RouteOwner::CartridgeRom),
            (0x7FFF, RouteOwner::CartridgeRom),
            (0x8000, RouteOwner::PpuVram),
            (0x9FFF, RouteOwner::PpuVram),
            (0xA000, RouteOwner::CartridgeExtRam),
            (0xBFFF, RouteOwner::CartridgeExtRam),
            (0xFE00, RouteOwner::PpuOam),
            (0xFE9F, RouteOwner::PpuOam),
            (0xFEA0, RouteOwner::Unusable),
            (0xFEFF, RouteOwner::Unusable),
            (0xFF00, RouteOwner::Io),
            (0xFF7F, RouteOwner::Io),
            (0xFFFF, RouteOwner::InterruptEnable),
        ];

        for (addr_val, expected_owner) in test_cases {
            let addr = Address::new(addr_val);

            // Read returns Unimplemented
            let tx_r = RoutedTransaction::new_read(Requester::Cpu, addr);
            assert_eq!(
                gb.execute_transaction(tx_r),
                BusResult::Unimplemented(expected_owner)
            );

            // Write returns Unimplemented
            let tx_w = RoutedTransaction::new_write(Requester::Cpu, addr, 0xFF);
            assert_eq!(
                gb.execute_transaction(tx_w),
                BusResult::Unimplemented(expected_owner)
            );
        }
    }

    #[test]
    fn test_requester_identity_preservation_and_access() {
        let mut gb = GameBoy::new(HardwareModel::Dmg);

        // CPU Write, DMA Read
        let tx_cpu_w = RoutedTransaction::new_write(Requester::Cpu, Address::new(0xC100), 0x77);
        assert_eq!(gb.execute_transaction(tx_cpu_w), BusResult::WriteComplete);

        let tx_dma_r = RoutedTransaction::new_read(Requester::Dma, Address::new(0xC100));
        assert_eq!(gb.execute_transaction(tx_dma_r), BusResult::Read(0x77));

        // DMA Write, CPU Read
        let tx_dma_w = RoutedTransaction::new_write(Requester::Dma, Address::new(0xFF85), 0x88);
        assert_eq!(gb.execute_transaction(tx_dma_w), BusResult::WriteComplete);

        let tx_cpu_r = RoutedTransaction::new_read(Requester::Cpu, Address::new(0xFF85));
        assert_eq!(gb.execute_transaction(tx_cpu_r), BusResult::Read(0x88));
    }

    #[test]
    fn test_read_transaction_cannot_carry_write_data() {
        let addr = Address::new(0x1000);
        let tx = RoutedTransaction::new_read(Requester::Cpu, addr);
        match tx {
            RoutedTransaction::Read { requester, address } => {
                assert_eq!(requester, Requester::Cpu);
                assert_eq!(address, addr);
            }
            RoutedTransaction::Write { .. } => {
                panic!("Expected a Read transaction");
            }
        }
    }

    #[test]
    fn test_write_transaction_contains_exactly_one_write_value() {
        let addr = Address::new(0x2000);
        let tx = RoutedTransaction::new_write(Requester::Cpu, addr, 0xAA);
        match tx {
            RoutedTransaction::Read { .. } => {
                panic!("Expected a Write transaction");
            }
            RoutedTransaction::Write {
                requester,
                address,
                value,
            } => {
                assert_eq!(requester, Requester::Cpu);
                assert_eq!(address, addr);
                assert_eq!(value, 0xAA);
            }
        }
    }
}
