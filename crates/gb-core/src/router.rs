#![allow(dead_code)]

use crate::transaction::RoutedTransaction;

/// Represents the stable top-level DMG memory ownership regions.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum RouteOwner {
    /// Cartridge ROM.
    CartridgeRom,
    /// Picture Processing Unit Video RAM.
    PpuVram,
    /// Cartridge external RAM.
    CartridgeExtRam,
    /// Work RAM (including the primary mapping).
    Wram,
    /// Picture Processing Unit Object Attribute Memory.
    PpuOam,
    /// Unusable memory region.
    Unusable,
    /// Input/Output registers.
    Io,
    /// High RAM.
    Hram,
    /// Interrupt Enable register.
    InterruptEnable,
}

/// Represents a resolved memory transaction, carrying the original transaction
/// details and the determined route destination with its relative offset.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct ResolvedTransaction {
    pub(crate) transaction: RoutedTransaction,
    pub(crate) owner: RouteOwner,
    pub(crate) offset: u16,
}

impl ResolvedTransaction {
    /// Returns the original transaction.
    #[must_use]
    pub(crate) const fn transaction(&self) -> RoutedTransaction {
        self.transaction
    }

    /// Returns the resolved owner of this route.
    #[must_use]
    pub(crate) const fn owner(&self) -> RouteOwner {
        self.owner
    }

    /// Returns the component-relative offset.
    #[must_use]
    pub(crate) const fn offset(&self) -> u16 {
        self.offset
    }
}

/// A private concrete router responsible for decoding DMG global addresses
/// and mapping them to their owning subsystems with relative offsets.
#[derive(Debug, Clone, Copy)]
pub(crate) struct BusRouter;

impl BusRouter {
    /// Creates a new stateless `BusRouter`.
    #[must_use]
    pub(crate) const fn new() -> Self {
        Self
    }

    /// Resolves a global memory transaction into its target subsystem route.
    #[must_use]
    pub(crate) const fn resolve(&self, transaction: RoutedTransaction) -> ResolvedTransaction {
        let addr = transaction.address().value();
        let (owner, offset) = match addr {
            0x0000..=0x7FFF => (RouteOwner::CartridgeRom, addr),
            0x8000..=0x9FFF => (RouteOwner::PpuVram, addr - 0x8000),
            0xA000..=0xBFFF => (RouteOwner::CartridgeExtRam, addr - 0xA000),
            0xC000..=0xDFFF => (RouteOwner::Wram, addr - 0xC000),
            0xE000..=0xFDFF => (RouteOwner::Wram, addr - 0xE000),
            0xFE00..=0xFE9F => (RouteOwner::PpuOam, addr - 0xFE00),
            0xFEA0..=0xFEFF => (RouteOwner::Unusable, addr - 0xFEA0),
            0xFF00..=0xFF7F => (RouteOwner::Io, addr - 0xFF00),
            0xFF80..=0xFFFE => (RouteOwner::Hram, addr - 0xFF80),
            0xFFFF => (RouteOwner::InterruptEnable, 0),
        };

        ResolvedTransaction {
            transaction,
            owner,
            offset,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::address::Address;
    use crate::transaction::{Requester, TransactionKind};

    #[test]
    fn test_top_level_ranges_and_offsets() {
        let router = BusRouter::new();

        // Cartridge ROM
        let tx = RoutedTransaction::new_read(Requester::Cpu, Address::new(0x0000));
        let res = router.resolve(tx);
        assert_eq!(res.owner(), RouteOwner::CartridgeRom);
        assert_eq!(res.offset(), 0x0000);

        let tx = RoutedTransaction::new_read(Requester::Cpu, Address::new(0x7FFF));
        let res = router.resolve(tx);
        assert_eq!(res.owner(), RouteOwner::CartridgeRom);
        assert_eq!(res.offset(), 0x7FFF);

        // PPU VRAM
        let tx = RoutedTransaction::new_read(Requester::Cpu, Address::new(0x8000));
        let res = router.resolve(tx);
        assert_eq!(res.owner(), RouteOwner::PpuVram);
        assert_eq!(res.offset(), 0x0000);

        let tx = RoutedTransaction::new_read(Requester::Cpu, Address::new(0x9FFF));
        let res = router.resolve(tx);
        assert_eq!(res.owner(), RouteOwner::PpuVram);
        assert_eq!(res.offset(), 0x1FFF);

        // Cartridge external RAM
        let tx = RoutedTransaction::new_read(Requester::Cpu, Address::new(0xA000));
        let res = router.resolve(tx);
        assert_eq!(res.owner(), RouteOwner::CartridgeExtRam);
        assert_eq!(res.offset(), 0x0000);

        let tx = RoutedTransaction::new_read(Requester::Cpu, Address::new(0xBFFF));
        let res = router.resolve(tx);
        assert_eq!(res.owner(), RouteOwner::CartridgeExtRam);
        assert_eq!(res.offset(), 0x1FFF);

        // WRAM primary
        let tx = RoutedTransaction::new_read(Requester::Cpu, Address::new(0xC000));
        let res = router.resolve(tx);
        assert_eq!(res.owner(), RouteOwner::Wram);
        assert_eq!(res.offset(), 0x0000);

        let tx = RoutedTransaction::new_read(Requester::Cpu, Address::new(0xDFFF));
        let res = router.resolve(tx);
        assert_eq!(res.owner(), RouteOwner::Wram);
        assert_eq!(res.offset(), 0x1FFF);

        // Echo RAM
        let tx = RoutedTransaction::new_read(Requester::Cpu, Address::new(0xE000));
        let res = router.resolve(tx);
        assert_eq!(res.owner(), RouteOwner::Wram);
        assert_eq!(res.offset(), 0x0000);

        let tx = RoutedTransaction::new_read(Requester::Cpu, Address::new(0xFDFF));
        let res = router.resolve(tx);
        assert_eq!(res.owner(), RouteOwner::Wram);
        assert_eq!(res.offset(), 0x1DFF);

        // PPU OAM
        let tx = RoutedTransaction::new_read(Requester::Cpu, Address::new(0xFE00));
        let res = router.resolve(tx);
        assert_eq!(res.owner(), RouteOwner::PpuOam);
        assert_eq!(res.offset(), 0x0000);

        let tx = RoutedTransaction::new_read(Requester::Cpu, Address::new(0xFE9F));
        let res = router.resolve(tx);
        assert_eq!(res.owner(), RouteOwner::PpuOam);
        assert_eq!(res.offset(), 0x009F);

        // Unusable
        let tx = RoutedTransaction::new_read(Requester::Cpu, Address::new(0xFEA0));
        let res = router.resolve(tx);
        assert_eq!(res.owner(), RouteOwner::Unusable);
        assert_eq!(res.offset(), 0x0000);

        let tx = RoutedTransaction::new_read(Requester::Cpu, Address::new(0xFEFF));
        let res = router.resolve(tx);
        assert_eq!(res.owner(), RouteOwner::Unusable);
        assert_eq!(res.offset(), 0x005F);

        // I/O
        let tx = RoutedTransaction::new_read(Requester::Cpu, Address::new(0xFF00));
        let res = router.resolve(tx);
        assert_eq!(res.owner(), RouteOwner::Io);
        assert_eq!(res.offset(), 0x0000);

        let tx = RoutedTransaction::new_read(Requester::Cpu, Address::new(0xFF7F));
        let res = router.resolve(tx);
        assert_eq!(res.owner(), RouteOwner::Io);
        assert_eq!(res.offset(), 0x007F);

        // HRAM
        let tx = RoutedTransaction::new_read(Requester::Cpu, Address::new(0xFF80));
        let res = router.resolve(tx);
        assert_eq!(res.owner(), RouteOwner::Hram);
        assert_eq!(res.offset(), 0x0000);

        let tx = RoutedTransaction::new_read(Requester::Cpu, Address::new(0xFFFE));
        let res = router.resolve(tx);
        assert_eq!(res.owner(), RouteOwner::Hram);
        assert_eq!(res.offset(), 0x007E);

        // Interrupt Enable
        let tx = RoutedTransaction::new_read(Requester::Cpu, Address::new(0xFFFF));
        let res = router.resolve(tx);
        assert_eq!(res.owner(), RouteOwner::InterruptEnable);
        assert_eq!(res.offset(), 0x0000);
    }

    #[test]
    fn test_transaction_preservation() {
        let router = BusRouter::new();

        // CPU Read
        let tx = RoutedTransaction::new_read(Requester::Cpu, Address::new(0xC000));
        let res = router.resolve(tx);
        assert_eq!(res.transaction().requester(), Requester::Cpu);
        assert_eq!(res.transaction().kind(), TransactionKind::Read);
        assert!(matches!(res.transaction(), RoutedTransaction::Read { .. }));

        // CPU Write
        let tx = RoutedTransaction::new_write(Requester::Cpu, Address::new(0xC000), 0x55);
        let res = router.resolve(tx);
        assert_eq!(res.transaction().requester(), Requester::Cpu);
        assert_eq!(res.transaction().kind(), TransactionKind::Write);
        assert!(matches!(
            res.transaction(),
            RoutedTransaction::Write { value: 0x55, .. }
        ));

        // DMA Read
        let tx = RoutedTransaction::new_read(Requester::Dma, Address::new(0xC000));
        let res = router.resolve(tx);
        assert_eq!(res.transaction().requester(), Requester::Dma);
        assert_eq!(res.transaction().kind(), TransactionKind::Read);
        assert!(matches!(res.transaction(), RoutedTransaction::Read { .. }));

        // DMA Write
        let tx = RoutedTransaction::new_write(Requester::Dma, Address::new(0xC000), 0xAA);
        let res = router.resolve(tx);
        assert_eq!(res.transaction().requester(), Requester::Dma);
        assert_eq!(res.transaction().kind(), TransactionKind::Write);
        assert!(matches!(
            res.transaction(),
            RoutedTransaction::Write { value: 0xAA, .. }
        ));
    }

    #[test]
    fn test_exhaustive_resolution_determinism_and_completeness() {
        let router = BusRouter::new();

        for addr_val in 0..=0xFFFF {
            let addr = Address::new(addr_val);
            let tx1 = RoutedTransaction::new_read(Requester::Cpu, addr);
            let tx2 = RoutedTransaction::new_read(Requester::Cpu, addr);

            let res1 = router.resolve(tx1);
            let res2 = router.resolve(tx2);

            // Determinism
            assert_eq!(res1, res2);

            // Completeness & range alignment
            match addr_val {
                0x0000..=0x7FFF => {
                    assert_eq!(res1.owner(), RouteOwner::CartridgeRom);
                    assert_eq!(res1.offset(), addr_val);
                }
                0x8000..=0x9FFF => {
                    assert_eq!(res1.owner(), RouteOwner::PpuVram);
                    assert_eq!(res1.offset(), addr_val - 0x8000);
                }
                0xA000..=0xBFFF => {
                    assert_eq!(res1.owner(), RouteOwner::CartridgeExtRam);
                    assert_eq!(res1.offset(), addr_val - 0xA000);
                }
                0xC000..=0xDFFF => {
                    assert_eq!(res1.owner(), RouteOwner::Wram);
                    assert_eq!(res1.offset(), addr_val - 0xC000);
                }
                0xE000..=0xFDFF => {
                    assert_eq!(res1.owner(), RouteOwner::Wram);
                    assert_eq!(res1.offset(), addr_val - 0xE000);
                }
                0xFE00..=0xFE9F => {
                    assert_eq!(res1.owner(), RouteOwner::PpuOam);
                    assert_eq!(res1.offset(), addr_val - 0xFE00);
                }
                0xFEA0..=0xFEFF => {
                    assert_eq!(res1.owner(), RouteOwner::Unusable);
                    assert_eq!(res1.offset(), addr_val - 0xFEA0);
                }
                0xFF00..=0xFF7F => {
                    assert_eq!(res1.owner(), RouteOwner::Io);
                    assert_eq!(res1.offset(), addr_val - 0xFF00);
                }
                0xFF80..=0xFFFE => {
                    assert_eq!(res1.owner(), RouteOwner::Hram);
                    assert_eq!(res1.offset(), addr_val - 0xFF80);
                }
                0xFFFF => {
                    assert_eq!(res1.owner(), RouteOwner::InterruptEnable);
                    assert_eq!(res1.offset(), 0);
                }
            }
        }
    }
}
