# P1-006 Source Review Package

This package contains the files modified for the **P1-006 — CPU Fetch Foundation** milestone.

---

### 1. Diff Statistics (`git diff --stat`)
```text
 crates/gb-core/src/core.rs | 22 +++++++++++
 crates/gb-core/src/cpu.rs  | 94 ++++++++++++++++++++++++++++++++++++++++++++++
 2 files changed, 116 insertions(+)
```

---

### 2. File: `crates/gb-core/src/core.rs`
[crates/gb-core/src/core.rs](file:///C:/RustBoy/crates/gb-core/src/core.rs)
```rust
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
```

---

### 3. File: `crates/gb-core/src/cpu.rs`
[crates/gb-core/src/cpu.rs](file:///C:/RustBoy/crates/gb-core/src/cpu.rs)
```rust
use crate::address::Address;
use crate::transaction::{Requester, RoutedTransaction};

const FLAG_Z: u8 = 0x80;
const FLAG_N: u8 = 0x40;
const FLAG_H: u8 = 0x20;
const FLAG_C: u8 = 0x10;

/// The Central Processing Unit register state representation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Cpu {
    a: u8,
    f: u8,
    b: u8,
    c: u8,
    d: u8,
    e: u8,
    h: u8,
    l: u8,
    sp: u16,
    pc: u16,
}

impl Cpu {
    /// Creates a zero-initialized `Cpu` state.
    #[must_use]
    pub(crate) const fn new() -> Self {
        Self {
            a: 0,
            f: 0,
            b: 0,
            c: 0,
            d: 0,
            e: 0,
            h: 0,
            l: 0,
            sp: 0,
            pc: 0,
        }
    }

    /// Resets the CPU state to its initial zero-initialized configuration.
    pub(crate) fn reset(&mut self) {
        *self = Self::new();
    }

    // --- 8-bit Register Accessors ---

    #[must_use]
    #[allow(dead_code)] // Will be used in P1-006 for CPU instructions
    pub(crate) const fn a(&self) -> u8 {
        self.a
    }

    #[allow(dead_code)] // Will be used in P1-006 for CPU instructions
    pub(crate) fn set_a(&mut self, val: u8) {
        self.a = val;
    }

    #[must_use]
    #[allow(dead_code)] // Will be used in P1-006 for CPU instructions
    pub(crate) const fn f(&self) -> u8 {
        self.f
    }

    #[allow(dead_code)] // Will be used in P1-006 for CPU instructions
    pub(crate) fn set_f(&mut self, val: u8) {
        self.f = val & 0xF0;
    }

    #[must_use]
    #[allow(dead_code)] // Will be used in P1-006 for CPU instructions
    pub(crate) const fn b(&self) -> u8 {
        self.b
    }

    #[allow(dead_code)] // Will be used in P1-006 for CPU instructions
    pub(crate) fn set_b(&mut self, val: u8) {
        self.b = val;
    }

    #[must_use]
    #[allow(dead_code)] // Will be used in P1-006 for CPU instructions
    pub(crate) const fn c(&self) -> u8 {
        self.c
    }

    #[allow(dead_code)] // Will be used in P1-006 for CPU instructions
    pub(crate) fn set_c(&mut self, val: u8) {
        self.c = val;
    }

    #[must_use]
    #[allow(dead_code)] // Will be used in P1-006 for CPU instructions
    pub(crate) const fn d(&self) -> u8 {
        self.d
    }

    #[allow(dead_code)] // Will be used in P1-006 for CPU instructions
    pub(crate) fn set_d(&mut self, val: u8) {
        self.d = val;
    }

    #[must_use]
    #[allow(dead_code)] // Will be used in P1-006 for CPU instructions
    pub(crate) const fn e(&self) -> u8 {
        self.e
    }

    #[allow(dead_code)] // Will be used in P1-006 for CPU instructions
    pub(crate) fn set_e(&mut self, val: u8) {
        self.e = val;
    }

    #[must_use]
    #[allow(dead_code)] // Will be used in P1-006 for CPU instructions
    pub(crate) const fn h(&self) -> u8 {
        self.h
    }

    #[allow(dead_code)] // Will be used in P1-006 for CPU instructions
    pub(crate) fn set_h(&mut self, val: u8) {
        self.h = val;
    }

    #[must_use]
    #[allow(dead_code)] // Will be used in P1-006 for CPU instructions
    pub(crate) const fn l(&self) -> u8 {
        self.l
    }

    #[allow(dead_code)] // Will be used in P1-006 for CPU instructions
    pub(crate) fn set_l(&mut self, val: u8) {
        self.l = val;
    }

    // --- 16-bit Register Pair Accessors ---

    #[must_use]
    #[allow(dead_code)] // Will be used in P1-006 for CPU instructions
    pub(crate) const fn af(&self) -> u16 {
        ((self.a as u16) << 8) | (self.f as u16)
    }

    #[allow(dead_code)] // Will be used in P1-006 for CPU instructions
    pub(crate) fn set_af(&mut self, val: u16) {
        self.a = (val >> 8) as u8;
        self.f = (val & 0xF0) as u8;
    }

    #[must_use]
    #[allow(dead_code)] // Will be used in P1-006 for CPU instructions
    pub(crate) const fn bc(&self) -> u16 {
        ((self.b as u16) << 8) | (self.c as u16)
    }

    #[allow(dead_code)] // Will be used in P1-006 for CPU instructions
    pub(crate) fn set_bc(&mut self, val: u16) {
        self.b = (val >> 8) as u8;
        self.c = val as u8;
    }

    #[must_use]
    #[allow(dead_code)] // Will be used in P1-006 for CPU instructions
    pub(crate) const fn de(&self) -> u16 {
        ((self.d as u16) << 8) | (self.e as u16)
    }

    #[allow(dead_code)] // Will be used in P1-006 for CPU instructions
    pub(crate) fn set_de(&mut self, val: u16) {
        self.d = (val >> 8) as u8;
        self.e = val as u8;
    }

    #[must_use]
    #[allow(dead_code)] // Will be used in P1-006 for CPU instructions
    pub(crate) const fn hl(&self) -> u16 {
        ((self.h as u16) << 8) | (self.l as u16)
    }

    #[allow(dead_code)] // Will be used in P1-006 for CPU instructions
    pub(crate) fn set_hl(&mut self, val: u16) {
        self.h = (val >> 8) as u8;
        self.l = val as u8;
    }

    // --- SP and PC Accessors ---

    #[must_use]
    #[allow(dead_code)] // Will be used in P1-006 for CPU instructions
    pub(crate) const fn sp(&self) -> u16 {
        self.sp
    }

    #[allow(dead_code)] // Will be used in P1-006 for CPU instructions
    pub(crate) fn set_sp(&mut self, val: u16) {
        self.sp = val;
    }

    #[must_use]
    #[allow(dead_code)] // Will be used in P1-006 for CPU instructions
    pub(crate) const fn pc(&self) -> u16 {
        self.pc
    }

    #[allow(dead_code)] // Will be used in P1-006 for CPU instructions
    pub(crate) fn set_pc(&mut self, val: u16) {
        self.pc = val;
    }

    // --- Flag Operations ---

    #[must_use]
    #[allow(dead_code)] // Will be used in P1-006 for CPU instructions
    pub(crate) const fn flag_z(&self) -> bool {
        (self.f & FLAG_Z) != 0
    }

    #[allow(dead_code)] // Will be used in P1-006 for CPU instructions
    pub(crate) fn set_flag_z(&mut self, set: bool) {
        if set {
            self.f |= FLAG_Z;
        } else {
            self.f &= !FLAG_Z;
        }
    }

    #[must_use]
    #[allow(dead_code)] // Will be used in P1-006 for CPU instructions
    pub(crate) const fn flag_n(&self) -> bool {
        (self.f & FLAG_N) != 0
    }

    #[allow(dead_code)] // Will be used in P1-006 for CPU instructions
    pub(crate) fn set_flag_n(&mut self, set: bool) {
        if set {
            self.f |= FLAG_N;
        } else {
            self.f &= !FLAG_N;
        }
    }

    #[must_use]
    #[allow(dead_code)] // Will be used in P1-006 for CPU instructions
    pub(crate) const fn flag_h(&self) -> bool {
        (self.f & FLAG_H) != 0
    }

    #[allow(dead_code)] // Will be used in P1-006 for CPU instructions
    pub(crate) fn set_flag_h(&mut self, set: bool) {
        if set {
            self.f |= FLAG_H;
        } else {
            self.f &= !FLAG_H;
        }
    }

    #[must_use]
    #[allow(dead_code)] // Will be used in P1-006 for CPU instructions
    pub(crate) const fn flag_c(&self) -> bool {
        (self.f & FLAG_C) != 0
    }

    #[allow(dead_code)] // Will be used in P1-006 for CPU instructions
    pub(crate) fn set_flag_c(&mut self, set: bool) {
        if set {
            self.f |= FLAG_C;
        } else {
            self.f &= !FLAG_C;
        }
    }

    // --- CPU-to-Bus Transaction Boundary ---

    #[must_use]
    #[allow(dead_code)] // Will be used in P1-006 for CPU memory access
    pub(crate) fn make_read(&self, address: Address) -> RoutedTransaction {
        RoutedTransaction::new_read(Requester::Cpu, address)
    }

    #[must_use]
    #[allow(dead_code)] // Will be used in P1-006 for CPU memory access
    pub(crate) fn make_write(&self, address: Address, value: u8) -> RoutedTransaction {
        RoutedTransaction::new_write(Requester::Cpu, address, value)
    }

    // --- Opcode Fetch Operations ---

    /// Creates a read transaction to fetch the opcode byte at the current Program Counter.
    #[must_use]
    pub(crate) fn make_opcode_fetch(&self) -> RoutedTransaction {
        self.make_read(Address::new(self.pc))
    }

    /// Completes the opcode fetch, returning the fetched byte and advancing the PC (wrapping).
    pub(crate) fn complete_opcode_fetch(&mut self, opcode: u8) -> u8 {
        self.pc = self.pc.wrapping_add(1);
        opcode
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bus::BusResult;
    use crate::core::GameBoy;
    use crate::model::HardwareModel;
    use crate::router::RouteOwner;
    use crate::transaction::TransactionKind;

    #[test]
    fn test_cpu_deterministic_initialization() {
        let gb = GameBoy::new(HardwareModel::Dmg);
        let cpu = gb.cpu();

        assert_eq!(cpu.a(), 0);
        assert_eq!(cpu.f(), 0);
        assert_eq!(cpu.b(), 0);
        assert_eq!(cpu.c(), 0);
        assert_eq!(cpu.d(), 0);
        assert_eq!(cpu.e(), 0);
        assert_eq!(cpu.h(), 0);
        assert_eq!(cpu.l(), 0);
        assert_eq!(cpu.sp(), 0);
        assert_eq!(cpu.pc(), 0);

        assert_eq!(cpu.af(), 0);
        assert_eq!(cpu.bc(), 0);
        assert_eq!(cpu.de(), 0);
        assert_eq!(cpu.hl(), 0);

        assert!(!cpu.flag_z());
        assert!(!cpu.flag_n());
        assert!(!cpu.flag_h());
        assert!(!cpu.flag_c());
    }

    #[test]
    fn test_cpu_reset_restores_state_and_preserves_model() {
        let mut gb = GameBoy::new(HardwareModel::Dmg);

        gb.cpu_mut().set_a(0xAA);
        gb.cpu_mut().set_sp(0x1234);
        gb.cpu_mut().set_pc(0x5678);
        gb.cpu_mut().set_flag_z(true);

        assert_eq!(gb.cpu().a(), 0xAA);
        assert_eq!(gb.cpu().sp(), 0x1234);
        assert_eq!(gb.cpu().pc(), 0x5678);
        assert!(gb.cpu().flag_z());
        assert_eq!(gb.model(), HardwareModel::Dmg);

        gb.reset();

        assert_eq!(gb.cpu().a(), 0);
        assert_eq!(gb.cpu().sp(), 0);
        assert_eq!(gb.cpu().pc(), 0);
        assert!(!gb.cpu().flag_z());

        assert_eq!(gb.model(), HardwareModel::Dmg);
    }

    #[test]
    fn test_cpu_individual_8bit_registers() {
        let mut gb = GameBoy::new(HardwareModel::Dmg);
        let cpu = gb.cpu_mut();

        cpu.set_a(0x12);
        assert_eq!(cpu.a(), 0x12);

        cpu.set_f(0x34);
        assert_eq!(cpu.f(), 0x30); // Lower four bits must remain zero

        cpu.set_b(0x56);
        assert_eq!(cpu.b(), 0x56);

        cpu.set_c(0x78);
        assert_eq!(cpu.c(), 0x78);

        cpu.set_d(0x9A);
        assert_eq!(cpu.d(), 0x9A);

        cpu.set_e(0xBC);
        assert_eq!(cpu.e(), 0xBC);

        cpu.set_h(0xDE);
        assert_eq!(cpu.h(), 0xDE);

        cpu.set_l(0xF0);
        assert_eq!(cpu.l(), 0xF0);
    }

    #[test]
    fn test_cpu_pair_registers() {
        let mut gb = GameBoy::new(HardwareModel::Dmg);
        let cpu = gb.cpu_mut();

        cpu.set_af(0xA5FF);
        assert_eq!(cpu.a(), 0xA5);
        assert_eq!(cpu.f(), 0xF0); // F lower nibble masked to zero
        assert_eq!(cpu.af(), 0xA5F0);

        cpu.set_bc(0x1234);
        assert_eq!(cpu.b(), 0x12);
        assert_eq!(cpu.c(), 0x34);
        assert_eq!(cpu.bc(), 0x1234);

        cpu.set_de(0x5678);
        assert_eq!(cpu.d(), 0x56);
        assert_eq!(cpu.e(), 0x78);
        assert_eq!(cpu.de(), 0x5678);

        cpu.set_hl(0x9ABC);
        assert_eq!(cpu.h(), 0x9A);
        assert_eq!(cpu.l(), 0xBC);
        assert_eq!(cpu.hl(), 0x9ABC);
    }

    #[test]
    fn test_cpu_flags_and_lower_nibble_mask() {
        let mut gb = GameBoy::new(HardwareModel::Dmg);
        let cpu = gb.cpu_mut();

        assert!(!cpu.flag_z());
        assert!(!cpu.flag_n());
        assert!(!cpu.flag_h());
        assert!(!cpu.flag_c());
        assert_eq!(cpu.f(), 0);

        cpu.set_flag_z(true);
        assert!(cpu.flag_z());
        assert_eq!(cpu.f(), 0x80);

        cpu.set_flag_n(true);
        assert!(cpu.flag_n());
        assert_eq!(cpu.f(), 0xC0);

        cpu.set_flag_h(true);
        assert!(cpu.flag_h());
        assert_eq!(cpu.f(), 0xE0);

        cpu.set_flag_c(true);
        assert!(cpu.flag_c());
        assert_eq!(cpu.f(), 0xF0);

        assert_eq!(cpu.f() & 0x0F, 0);

        cpu.set_flag_z(false);
        assert!(!cpu.flag_z());
        assert_eq!(cpu.f(), 0x70);
    }

    #[test]
    fn test_cpu_sp_and_pc() {
        let mut gb = GameBoy::new(HardwareModel::Dmg);

        gb.cpu_mut().set_sp(0xFFFE);
        assert_eq!(gb.cpu().sp(), 0xFFFE);

        gb.cpu_mut().set_pc(0x0100);
        assert_eq!(gb.cpu().pc(), 0x0100);
    }

    #[test]
    fn test_cpu_created_transactions() {
        let gb = GameBoy::new(HardwareModel::Dmg);
        let addr = Address::new(0xC000);

        let read_tx = gb.cpu().make_read(addr);
        assert_eq!(read_tx.requester(), Requester::Cpu);
        assert_eq!(read_tx.address(), addr);
        assert_eq!(read_tx.kind(), TransactionKind::Read);
        assert!(matches!(read_tx, RoutedTransaction::Read { .. }));

        let write_tx = gb.cpu().make_write(addr, 0x42);
        assert_eq!(write_tx.requester(), Requester::Cpu);
        assert_eq!(write_tx.address(), addr);
        assert_eq!(write_tx.kind(), TransactionKind::Write);
        assert!(matches!(
            write_tx,
            RoutedTransaction::Write { value: 0x42, .. }
        ));
    }

    #[test]
    fn test_fetch_request_address() {
        let mut cpu = Cpu::new();
        cpu.set_pc(0xC123);
        let tx = cpu.make_opcode_fetch();
        assert_eq!(tx.address().value(), 0xC123);
    }

    #[test]
    fn test_fetch_request_ownership() {
        let cpu = Cpu::new();
        let tx = cpu.make_opcode_fetch();
        assert_eq!(tx.requester(), Requester::Cpu);
    }

    #[test]
    fn test_request_creation_does_not_mutate_pc() {
        let mut cpu = Cpu::new();
        cpu.set_pc(0xC000);
        let _tx = cpu.make_opcode_fetch();
        assert_eq!(cpu.pc(), 0xC000);
    }

    #[test]
    fn test_successful_integrated_fetch() {
        let mut gb = GameBoy::new(HardwareModel::Dmg);
        
        let write_tx = RoutedTransaction::new_write(Requester::Cpu, Address::new(0xC000), 0x3E);
        assert_eq!(gb.execute_transaction(write_tx), BusResult::WriteComplete);
        
        gb.cpu_mut().set_pc(0xC000);
        
        let res = gb.fetch_next_opcode();
        assert_eq!(res, Ok(0x3E));
        
        assert_eq!(gb.cpu().pc(), 0xC001);
    }

    #[test]
    fn test_sequential_fetches() {
        let mut gb = GameBoy::new(HardwareModel::Dmg);
        
        let tx1 = RoutedTransaction::new_write(Requester::Cpu, Address::new(0xC000), 0x1A);
        let tx2 = RoutedTransaction::new_write(Requester::Cpu, Address::new(0xC001), 0x2B);
        assert_eq!(gb.execute_transaction(tx1), BusResult::WriteComplete);
        assert_eq!(gb.execute_transaction(tx2), BusResult::WriteComplete);
        
        gb.cpu_mut().set_pc(0xC000);
        
        assert_eq!(gb.fetch_next_opcode(), Ok(0x1A));
        assert_eq!(gb.cpu().pc(), 0xC001);
        
        assert_eq!(gb.fetch_next_opcode(), Ok(0x2B));
        assert_eq!(gb.cpu().pc(), 0xC002);
    }

    #[test]
    fn test_pc_wrapping() {
        let mut cpu = Cpu::new();
        
        cpu.set_pc(0xFFFF);
        let op = cpu.complete_opcode_fetch(0xE5);
        assert_eq!(op, 0xE5);
        assert_eq!(cpu.pc(), 0x0000);
    }

    #[test]
    fn test_failure_behaviour() {
        let mut gb = GameBoy::new(HardwareModel::Dmg);
        
        gb.cpu_mut().set_pc(0x0000);
        
        let res = gb.fetch_next_opcode();
        assert_eq!(res, Err(RouteOwner::CartridgeRom));
        
        assert_eq!(gb.cpu().pc(), 0x0000);
    }
}
```

---

### 4. Dead-code Allowances and Justifications
The following table details every individual `#[allow(dead_code)]` annotation in `cpu.rs` and `core.rs`. These are temporary allowances for production-visible functions that are currently tested but not yet invoked by production execution loops.

| File | Item | Justification |
| :--- | :--- | :--- |
| `core.rs` | `execute_transaction` | Memory transaction helper, will be used by memory access instructions in execution loops in P1-007. |
| `core.rs` | `fetch_next_opcode` | Opcode fetch orchestrator, will be called by the central emulation run loop in P1-007. |
| `cpu.rs` | `a`, `set_a` | CPU register A operations, to be used in P1-006 / P1-007 instructions. |
| `cpu.rs` | `f`, `set_f` | CPU register F operations, to be used in P1-006 / P1-007 instructions. |
| `cpu.rs` | `b`, `set_b` | CPU register B operations, to be used in P1-006 / P1-007 instructions. |
| `cpu.rs` | `c`, `set_c` | CPU register C operations, to be used in P1-006 / P1-007 instructions. |
| `cpu.rs` | `d`, `set_d` | CPU register D operations, to be used in P1-006 / P1-007 instructions. |
| `cpu.rs` | `e`, `set_e` | CPU register E operations, to be used in P1-006 / P1-007 instructions. |
| `cpu.rs` | `h`, `set_h` | CPU register H operations, to be used in P1-006 / P1-007 instructions. |
| `cpu.rs` | `l`, `set_l` | CPU register L operations, to be used in P1-006 / P1-007 instructions. |
| `cpu.rs` | `af`, `set_af` | CPU register pair AF operations, to be used in P1-006 / P1-007 instructions. |
| `cpu.rs` | `bc`, `set_bc` | CPU register pair BC operations, to be used in P1-006 / P1-007 instructions. |
| `cpu.rs` | `de`, `set_de` | CPU register pair DE operations, to be used in P1-006 / P1-007 instructions. |
| `cpu.rs` | `hl`, `set_hl` | CPU register pair HL operations, to be used in P1-006 / P1-007 instructions. |
| `cpu.rs` | `sp`, `set_sp` | Stack Pointer SP operations, to be used in CPU stack instructions. |
| `cpu.rs` | `pc`, `set_pc` | Program Counter PC operations, to be used in CPU branch/jump instructions. |
| `cpu.rs` | `flag_z`, `set_flag_z` | CPU Z flag operations, to be used in conditional branching. |
| `cpu.rs` | `flag_n`, `set_flag_n` | CPU N flag operations, to be used in arithmetic instructions. |
| `cpu.rs` | `flag_h`, `set_flag_h` | CPU H flag operations, to be used in arithmetic/BCD instructions. |
| `cpu.rs` | `flag_c`, `set_flag_c` | CPU C flag operations, to be used in carry arithmetic. |
| `cpu.rs` | `make_read` | CPU memory read request constructor, used in CPU memory accesses. |
| `cpu.rs` | `make_write` | CPU memory write request constructor, used in CPU memory accesses. |

---

### 5. API Changes
There are **no public API changes** in the public interface of the `gb-core` crate (meaning no changes to `Address`, `GameBoy`, `HardwareModel`, or transaction types exported via `lib.rs`). 

The following crate-internal APIs (`pub(crate)`) are new:
* `Cpu::make_opcode_fetch`
* `Cpu::complete_opcode_fetch`
* `GameBoy::fetch_next_opcode`
