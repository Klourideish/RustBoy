//! Descriptive model for the LR35902 CPU instruction set.
//!
//! This module defines the static, immutable structures used to describe
//! Game Boy CPU instructions, including their mnemonics, operands,
//! length, and cycle metadata.
//!
//! # Boundary & Responsibilities
//! * **Descriptive data**: This module contains only static, descriptive data structures.
//!   It does not contain opcode lookup tables, operand retrieval, effective-address
//!   calculation, CPU execution, memory access, or program-counter mutation.
//! * **P2-002**: Opcode decoding will consume raw bytes and construct/return the static
//!   instruction descriptions defined here.
//! * **P2-003**: Operand retrieval and program-counter progression will consume instruction
//!   descriptions without moving those responsibilities into this module.
//! * **P2-004 and later**: Instruction execution will consume these descriptions and perform
//!   CPU state changes or routed memory transactions in the components that own them.
//!
//! # Validity Boundary
//! Operand domains are strongly typed: conditions, restart targets, bit indices, and indirect
//! register choices cannot contain values outside their defined domains. The model does not
//! validate every relationship between a mnemonic and its operands. P2-002's decoder is
//! responsible for constructing only combinations that correspond to valid LR35902 instructions.
//!
//! # Timing Convention
//! * The timing unit used throughout this model is the **DMG tick** (equivalent to a CPU T-cycle).
//! * As defined in RFC-0003, one CPU M-cycle corresponds to exactly 4 DMG ticks.
//! * For conditional instructions (e.g. `JR NZ, r8`), the `base_ticks` represents the cost when
//!   the condition is *not* met (the not-taken path). `conditional_extra_ticks` specifies the
//!   additional ticks consumed if the branch is taken.

/// The set of LR35902 instruction mnemonics.
#[expect(
    dead_code,
    reason = "instruction mnemonics are consumed by the P2-002 decoder"
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Mnemonic {
    Nop,
    Ld,
    Ldh,
    Push,
    Pop,
    Add,
    Adc,
    Sub,
    Sbc,
    And,
    Xor,
    Or,
    Cp,
    Inc,
    Dec,
    Daa,
    Cpl,
    Scf,
    Ccf,
    Halt,
    Stop,
    Di,
    Ei,
    Rlca,
    Rla,
    Rrca,
    Rra,
    Jp,
    Jr,
    Call,
    Ret,
    Reti,
    Rst,

    // CB-prefixed instruction mnemonics
    Rlc,
    Rl,
    Rrc,
    Rr,
    Sla,
    Sra,
    Srl,
    Swap,
    Bit,
    Res,
    Set,
}

/// CPU 8-bit registers used as operands.
#[expect(
    dead_code,
    reason = "instruction register operands are consumed by the P2-002 decoder"
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Reg8 {
    A,
    B,
    C,
    D,
    E,
    H,
    L,
}

/// CPU 16-bit register pairs used as operands.
#[expect(
    dead_code,
    reason = "instruction register operands are consumed by the P2-002 decoder"
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Reg16 {
    Bc,
    De,
    Hl,
    Sp,
    Af,
}

/// Register pairs that support ordinary indirect memory operands.
///
/// Keeping this domain separate from [`Reg16`] prevents `(AF)` and `(SP)` from being
/// represented while preserving those register pairs for valid direct and stack forms.
#[cfg_attr(
    not(test),
    expect(
        dead_code,
        reason = "indirect register operands are consumed by the P2-002 decoder"
    )
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum IndirectReg {
    Bc,
    De,
    Hl,
}

/// Branch and return conditions.
#[expect(
    dead_code,
    reason = "instruction conditions are consumed by the P2-002 decoder"
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Condition {
    Nz, // Not Zero
    Z,  // Zero
    Nc, // Not Carry
    C,  // Carry
}

/// Fixed restart target vector addresses for the RST instruction.
#[cfg_attr(
    not(test),
    expect(
        dead_code,
        reason = "restart targets are consumed by the P2-002 decoder"
    )
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum RestartTarget {
    Rst00 = 0x00,
    Rst08 = 0x08,
    Rst10 = 0x10,
    Rst18 = 0x18,
    Rst20 = 0x20,
    Rst28 = 0x28,
    Rst30 = 0x30,
    Rst38 = 0x38,
}

/// Bit indices (0..7) used for CB-prefixed bit instructions.
#[cfg_attr(
    not(test),
    expect(dead_code, reason = "bit indices are consumed by the P2-002 decoder")
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum BitIndex {
    B0 = 0,
    B1 = 1,
    B2 = 2,
    B3 = 3,
    B4 = 4,
    B5 = 5,
    B6 = 6,
    B7 = 7,
}

/// Representation of instruction operands and addressing modes.
#[expect(
    dead_code,
    reason = "instruction operands are consumed by the P2-002 decoder"
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Operand {
    /// 8-bit register direct
    Register8(Reg8),
    /// 16-bit register direct
    Register16(Reg16),
    /// 8-bit immediate value: d8
    Immediate8,
    /// 16-bit immediate value: d16
    Immediate16,
    /// 8-bit signed relative offset: r8
    RelativeOffset,
    /// SP register + 8-bit signed relative offset: SP + r8
    RegisterSpOffset,
    /// Indirect memory access via a valid register address: (BC), (DE), or (HL)
    Indirect(IndirectReg),
    /// Indirect memory access via HL, incrementing HL after: (HL+)
    IndirectHlIncrement,
    /// Indirect memory access via HL, decrementing HL after: (HL-)
    IndirectHlDecrement,
    /// High-page memory access at FF00 + C register: (FF00+C)
    IndirectHighC,
    /// High-page memory access at FF00 + immediate 8-bit offset: (FF00+a8)
    IndirectHighImmediate,
    /// Indirect memory access at immediate 16-bit address: (a16)
    IndirectImmediate16,
    /// Conditional execution flag
    Cond(Condition),
    /// Target address vector for RST instructions
    Target(RestartTarget),
    /// Bit index for bitwise operations
    Bit(BitIndex),
}

/// Explicit representation of instruction length in bytes.
#[cfg_attr(
    not(test),
    expect(
        dead_code,
        reason = "instruction lengths are consumed by the P2-002 decoder"
    )
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum InstructionLength {
    One = 1,
    Two = 2,
    Three = 3,
}

impl InstructionLength {
    /// Returns the length in bytes as a `u8`.
    #[cfg_attr(
        not(test),
        expect(
            dead_code,
            reason = "instruction byte lengths are consumed after P2-002 decoding"
        )
    )]
    #[must_use]
    pub(crate) const fn bytes(self) -> u8 {
        self as u8
    }
}

/// Emulated cycle cost representation in DMG ticks (T-cycles).
#[cfg_attr(
    not(test),
    expect(
        dead_code,
        reason = "instruction timing metadata is consumed after P2-002 decoding"
    )
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct CycleCost {
    /// The base cost in DMG ticks. For conditional instructions, this is the cost
    /// when the condition is NOT met (not-taken branch).
    pub(crate) base_ticks: u8,
    /// The additional cost in DMG ticks if a conditional branch is taken.
    /// For non-conditional instructions, this is zero.
    pub(crate) conditional_extra_ticks: u8,
}

impl CycleCost {
    /// Creates a new `CycleCost` with the specified base and conditional extra ticks.
    #[cfg_attr(
        not(test),
        expect(
            dead_code,
            reason = "instruction timing metadata is constructed by the P2-002 decoder"
        )
    )]
    #[must_use]
    pub(crate) const fn new(base_ticks: u8, conditional_extra_ticks: u8) -> Self {
        Self {
            base_ticks,
            conditional_extra_ticks,
        }
    }
}

/// Descriptive representation of a decoded CPU instruction.
#[cfg_attr(
    not(test),
    expect(
        dead_code,
        reason = "instruction descriptions are constructed by the P2-002 decoder"
    )
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Instruction {
    pub(crate) mnemonic: Mnemonic,
    /// The semantic target or primary operand, not necessarily the first operand in assembly
    /// syntax and not an indication of temporal execution order.
    ///
    /// For `BIT`, `RES`, and `SET`, this is the register or indirect memory target even though
    /// the bit index appears first in assembly syntax. For conditional control flow, this holds
    /// the condition.
    pub(crate) dest: Option<Operand>,
    /// The semantic input or secondary operand, not necessarily the second operand in assembly
    /// syntax and not an indication of temporal execution order.
    ///
    /// For `BIT`, `RES`, and `SET`, this holds the bit index while [`Instruction::dest`] holds
    /// the target. For conditional jumps and calls, this holds the branch target.
    pub(crate) src: Option<Operand>,
    pub(crate) length: InstructionLength,
    pub(crate) cycles: CycleCost,
}

impl Instruction {
    /// Creates a new `Instruction` description.
    ///
    /// This constructor preserves strongly typed operand values but does not validate whether
    /// the complete mnemonic/operand combination is a valid LR35902 instruction. The P2-002
    /// decoder owns that responsibility.
    #[cfg_attr(
        not(test),
        expect(
            dead_code,
            reason = "instruction descriptions are constructed by the P2-002 decoder"
        )
    )]
    #[must_use]
    pub(crate) const fn new(
        mnemonic: Mnemonic,
        dest: Option<Operand>,
        src: Option<Operand>,
        length: InstructionLength,
        cycles: CycleCost,
    ) -> Self {
        Self {
            mnemonic,
            dest,
            src,
            length,
            cycles,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_instruction_construction_and_identity() {
        let cost = CycleCost::new(4, 0);
        let inst = Instruction::new(Mnemonic::Nop, None, None, InstructionLength::One, cost);

        assert_eq!(inst.mnemonic, Mnemonic::Nop);
        assert_eq!(inst.dest, None);
        assert_eq!(inst.src, None);
        assert_eq!(inst.length, InstructionLength::One);
        assert_eq!(inst.length.bytes(), 1);
        assert_eq!(inst.cycles.base_ticks, 4);
        assert_eq!(inst.cycles.conditional_extra_ticks, 0);
    }

    #[test]
    fn test_operand_types_preservation() {
        let dest = Some(Operand::Register8(Reg8::A));
        let src = Some(Operand::Indirect(IndirectReg::Hl));
        let cost = CycleCost::new(8, 0);
        let inst = Instruction::new(Mnemonic::Ld, dest, src, InstructionLength::One, cost);

        assert_eq!(inst.dest, dest);
        assert_eq!(inst.src, src);
        assert_eq!(inst.length.bytes(), 1);
    }

    #[test]
    fn test_conditional_instruction_cost() {
        // JR NZ, r8
        let cost = CycleCost::new(8, 4);
        let inst = Instruction::new(
            Mnemonic::Jr,
            Some(Operand::Cond(Condition::Nz)),
            Some(Operand::RelativeOffset),
            InstructionLength::Two,
            cost,
        );

        assert_eq!(inst.mnemonic, Mnemonic::Jr);
        assert_eq!(inst.length.bytes(), 2);
        assert_eq!(inst.cycles.base_ticks, 8);
        assert_eq!(inst.cycles.conditional_extra_ticks, 4);
    }

    #[test]
    fn test_set_5_h_description() {
        // SET 5, H
        let cost = CycleCost::new(8, 0);
        let inst = Instruction::new(
            Mnemonic::Set,
            Some(Operand::Register8(Reg8::H)),
            Some(Operand::Bit(BitIndex::B5)),
            InstructionLength::Two,
            cost,
        );

        assert_eq!(inst.mnemonic, Mnemonic::Set);
        assert_eq!(inst.dest, Some(Operand::Register8(Reg8::H)));
        assert_eq!(inst.src, Some(Operand::Bit(BitIndex::B5)));
        assert_eq!(inst.length, InstructionLength::Two);
        assert_eq!(inst.length.bytes(), 2);
        assert_eq!(inst.cycles.base_ticks, 8);
        assert_eq!(inst.cycles.conditional_extra_ticks, 0);
    }

    #[test]
    fn test_rst_38_description() {
        // RST 38h
        let cost = CycleCost::new(16, 0);
        let inst = Instruction::new(
            Mnemonic::Rst,
            Some(Operand::Target(RestartTarget::Rst38)),
            None,
            InstructionLength::One,
            cost,
        );

        assert_eq!(inst.mnemonic, Mnemonic::Rst);
        assert_eq!(inst.dest, Some(Operand::Target(RestartTarget::Rst38)));
        assert_eq!(inst.src, None);
        assert_eq!(inst.cycles, CycleCost::new(16, 0));
    }

    #[test]
    fn test_equality_semantics() {
        let cost1 = CycleCost::new(4, 0);
        let inst1 = Instruction::new(Mnemonic::Nop, None, None, InstructionLength::One, cost1);

        let cost2 = CycleCost::new(4, 0);
        let inst2 = Instruction::new(Mnemonic::Nop, None, None, InstructionLength::One, cost2);

        assert_eq!(inst1, inst2);
    }

    #[test]
    fn test_instruction_lengths() {
        assert_eq!(InstructionLength::One.bytes(), 1);
        assert_eq!(InstructionLength::Two.bytes(), 2);
        assert_eq!(InstructionLength::Three.bytes(), 3);
    }

    #[test]
    fn test_typed_operand_domains() {
        let indirect_registers = [IndirectReg::Bc, IndirectReg::De, IndirectReg::Hl];
        assert_eq!(
            indirect_registers.map(Operand::Indirect),
            [
                Operand::Indirect(IndirectReg::Bc),
                Operand::Indirect(IndirectReg::De),
                Operand::Indirect(IndirectReg::Hl),
            ]
        );

        let restart_targets = [
            RestartTarget::Rst00,
            RestartTarget::Rst08,
            RestartTarget::Rst10,
            RestartTarget::Rst18,
            RestartTarget::Rst20,
            RestartTarget::Rst28,
            RestartTarget::Rst30,
            RestartTarget::Rst38,
        ];
        assert_eq!(
            restart_targets.map(|target| target as u8),
            [0x00, 0x08, 0x10, 0x18, 0x20, 0x28, 0x30, 0x38]
        );

        let bit_indices = [
            BitIndex::B0,
            BitIndex::B1,
            BitIndex::B2,
            BitIndex::B3,
            BitIndex::B4,
            BitIndex::B5,
            BitIndex::B6,
            BitIndex::B7,
        ];
        assert_eq!(
            bit_indices.map(|index| index as u8),
            [0, 1, 2, 3, 4, 5, 6, 7]
        );

        assert_ne!(Operand::Immediate16, Operand::IndirectImmediate16);
    }

    #[test]
    fn test_ld_a_indirect_hl_description() {
        let inst = Instruction::new(
            Mnemonic::Ld,
            Some(Operand::Register8(Reg8::A)),
            Some(Operand::Indirect(IndirectReg::Hl)),
            InstructionLength::One,
            CycleCost::new(8, 0),
        );

        assert_eq!(inst.dest, Some(Operand::Register8(Reg8::A)));
        assert_eq!(inst.src, Some(Operand::Indirect(IndirectReg::Hl)));
        assert_eq!(inst.length.bytes(), 1);
    }

    #[test]
    fn test_jp_nz_immediate16_description() {
        let inst = Instruction::new(
            Mnemonic::Jp,
            Some(Operand::Cond(Condition::Nz)),
            Some(Operand::Immediate16),
            InstructionLength::Three,
            CycleCost::new(12, 4),
        );

        assert_eq!(inst.dest, Some(Operand::Cond(Condition::Nz)));
        assert_eq!(inst.src, Some(Operand::Immediate16));
        assert_eq!(inst.cycles, CycleCost::new(12, 4));
    }

    #[test]
    fn test_ret_z_description() {
        let inst = Instruction::new(
            Mnemonic::Ret,
            Some(Operand::Cond(Condition::Z)),
            None,
            InstructionLength::One,
            CycleCost::new(8, 12),
        );

        assert_eq!(inst.dest, Some(Operand::Cond(Condition::Z)));
        assert_eq!(inst.src, None);
        assert_eq!(inst.cycles, CycleCost::new(8, 12));
    }

    #[test]
    fn test_bit_5_h_description() {
        let inst = Instruction::new(
            Mnemonic::Bit,
            Some(Operand::Register8(Reg8::H)),
            Some(Operand::Bit(BitIndex::B5)),
            InstructionLength::Two,
            CycleCost::new(8, 0),
        );

        assert_eq!(inst.dest, Some(Operand::Register8(Reg8::H)));
        assert_eq!(inst.src, Some(Operand::Bit(BitIndex::B5)));
    }

    #[test]
    fn test_res_5_indirect_hl_description() {
        let inst = Instruction::new(
            Mnemonic::Res,
            Some(Operand::Indirect(IndirectReg::Hl)),
            Some(Operand::Bit(BitIndex::B5)),
            InstructionLength::Two,
            CycleCost::new(16, 0),
        );

        assert_eq!(inst.dest, Some(Operand::Indirect(IndirectReg::Hl)));
        assert_eq!(inst.src, Some(Operand::Bit(BitIndex::B5)));
    }

    #[test]
    fn test_ld_hl_sp_offset_description() {
        let inst = Instruction::new(
            Mnemonic::Ld,
            Some(Operand::Register16(Reg16::Hl)),
            Some(Operand::RegisterSpOffset),
            InstructionLength::Two,
            CycleCost::new(12, 0),
        );

        assert_eq!(inst.dest, Some(Operand::Register16(Reg16::Hl)));
        assert_eq!(inst.src, Some(Operand::RegisterSpOffset));
    }

    #[test]
    fn test_ld_indirect_immediate16_sp_description() {
        let inst = Instruction::new(
            Mnemonic::Ld,
            Some(Operand::IndirectImmediate16),
            Some(Operand::Register16(Reg16::Sp)),
            InstructionLength::Three,
            CycleCost::new(20, 0),
        );

        assert_eq!(inst.dest, Some(Operand::IndirectImmediate16));
        assert_eq!(inst.src, Some(Operand::Register16(Reg16::Sp)));
        assert_ne!(inst.dest, Some(Operand::Immediate16));
    }

    #[test]
    fn test_jp_hl_description() {
        let inst = Instruction::new(
            Mnemonic::Jp,
            Some(Operand::Register16(Reg16::Hl)),
            None,
            InstructionLength::One,
            CycleCost::new(4, 0),
        );

        assert_eq!(inst.dest, Some(Operand::Register16(Reg16::Hl)));
        assert_eq!(inst.src, None);
    }
}
