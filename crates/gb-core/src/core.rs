use crate::bus::BusResult;
use crate::cpu::Cpu;
use crate::model::HardwareModel;
use crate::router::{BusRouter, RouteOwner};
use crate::transaction::RoutedTransaction;

/// The composition root representing a single emulated Game Boy instance.
#[derive(Debug)]
pub struct GameBoy {
    model: HardwareModel,
    cpu: Cpu,
    wram: [u8; 8192],
    hram: [u8; 127],
}

impl GameBoy {
    /// Creates a new `GameBoy` instance for the specified hardware model.
    #[must_use]
    pub fn new(model: HardwareModel) -> Self {
        Self {
            model,
            cpu: Cpu::new(),
            wram: [0; 8192],
            hram: [0; 127],
        }
    }

    /// Helper accessor for unit tests to inspect the CPU state.
    #[cfg(test)]
    #[must_use]
    pub(crate) const fn cpu(&self) -> &Cpu {
        &self.cpu
    }

    /// Helper accessor for unit tests to mutate the CPU state.
    #[cfg(test)]
    pub(crate) fn cpu_mut(&mut self) -> &mut Cpu {
        &mut self.cpu
    }

    /// Returns the selected hardware model for this emulator instance.
    #[must_use]
    pub fn model(&self) -> HardwareModel {
        self.model
    }

    /// Resets the emulated instance back to its architecturally defined initial state.
    pub fn reset(&mut self) {
        self.cpu.reset();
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

    /// Orchestrates fetching the next opcode byte from the current PC.
    ///
    /// This requests the read transaction from the CPU, resolves and executes it
    /// through the memory bus, and completes the fetch by advancing the CPU PC.
    #[allow(dead_code)] // Will be used in P1-007 for the emulation loop
    pub(crate) fn fetch_next_opcode(&mut self) -> Result<u8, RouteOwner> {
        let transaction = self.cpu.make_opcode_fetch();
        let result = self.execute_transaction(transaction);
        match result {
            BusResult::Read(opcode) => {
                self.cpu.complete_opcode_fetch(opcode);
                Ok(opcode)
            }
            BusResult::Unimplemented(owner) => Err(owner),
            BusResult::WriteComplete => {
                // A read transaction should never result in WriteComplete,
                // but we handle this invariant violation safely:
                Err(RouteOwner::Unusable)
            }
        }
    }
}
