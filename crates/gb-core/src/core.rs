use crate::bus::BusResult;
use crate::model::HardwareModel;
use crate::router::{BusRouter, RouteOwner};
use crate::transaction::RoutedTransaction;

/// The composition root representing a single emulated Game Boy instance.
#[derive(Debug)]
pub struct GameBoy {
    model: HardwareModel,
    wram: [u8; 8192],
    hram: [u8; 127],
}

impl GameBoy {
    /// Creates a new `GameBoy` instance for the specified hardware model.
    #[must_use]
    pub fn new(model: HardwareModel) -> Self {
        Self {
            model,
            wram: [0; 8192],
            hram: [0; 127],
        }
    }

    /// Returns the selected hardware model for this emulator instance.
    #[must_use]
    pub fn model(&self) -> HardwareModel {
        self.model
    }

    /// Resets the emulated instance back to its architecturally defined initial state.
    pub fn reset(&mut self) {
        self.wram.fill(0);
        self.hram.fill(0);
    }

    /// Resolves and executes a single memory transaction.
    #[must_use]
    #[allow(dead_code)]
    pub(crate) fn execute_transaction(&mut self, transaction: RoutedTransaction) -> BusResult {
        let router = BusRouter::new();
        let resolved = router.resolve(transaction);

        match resolved.owner() {
            RouteOwner::Wram => {
                let offset = resolved.offset() as usize;
                match resolved.transaction() {
                    RoutedTransaction::Read { .. } => BusResult::Read(self.wram[offset]),
                    RoutedTransaction::Write { value, .. } => {
                        self.wram[offset] = value;
                        BusResult::WriteComplete
                    }
                }
            }
            RouteOwner::Hram => {
                let offset = resolved.offset() as usize;
                match resolved.transaction() {
                    RoutedTransaction::Read { .. } => BusResult::Read(self.hram[offset]),
                    RoutedTransaction::Write { value, .. } => {
                        self.hram[offset] = value;
                        BusResult::WriteComplete
                    }
                }
            }
            owner => BusResult::Unimplemented(owner),
        }
    }
}
