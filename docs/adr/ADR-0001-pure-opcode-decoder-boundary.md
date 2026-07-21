# ADR-0001: Pure Opcode Decoder Boundary

- **Status:** Accepted
- **Created:** 2026-07-21
- **Last updated:** 2026-07-21
- **Scope:** P2-002 decoder-side architecture
- **Source review:** [P2-002 Opcode Decode Preparation Review](../reviews/P2-002-opcode-decode-preparation-review.md)
- **Governing RFCs:** [RFC-0003](../rfc/RFC-0003-emulated-time-and-scheduling.md), [RFC-0004](../rfc/RFC-0004-memory-bus-and-device-ownership.md), [RFC-0005](../rfc/RFC-0005-cpu-execution-model-and-scheduler-interaction.md), and [RFC-0010](../rfc/RFC-0010-architectural-vocabulary.md)

This ADR records accepted decoder-side decisions. Section 3.8 is explicitly
**Provisional** and is not promoted to Accepted by the overall ADR status.
This ADR remains subordinate to the Accepted RFCs and does not amend their
timing, routing, CPU-ownership, or scheduling rules.

## 1. Context

P2-001 introduced a descriptive instruction vocabulary. Before implementing
base-opcode decoding, the repository needs a stable boundary between fetching,
classification, operand retrieval, and execution progression. Without that
boundary, a decoder could inadvertently acquire bus access, mutable CPU state,
condition evaluation, timing policy, or execution responsibilities.

The decisions below define the semantic classification boundary. They do not
select Rust types, opcode-table representation, sequencer granularity, or
instruction-execution mechanics.

## 2. Decoder contract

The decoder is a deterministic, side-effect-free classification boundary.

**Input:**

- one already-fetched opcode byte;
- an explicitly selected opcode domain.

**Output:**

- one deterministic semantic classification.

The decoder does not fetch, execute, schedule, inspect mutable CPU state,
evaluate runtime conditions, update flags, mutate registers, advance the
Program Counter, access memory or the bus, retrieve immediate operands, or
calculate final runtime timing totals.

## 3. Decisions

### 3.1 Instruction Register boundary

**Status: Accepted for the conceptual CPU architecture.**

An already-fetched opcode is latched into an Instruction Register before
semantic decoding. The Instruction Register retains the raw fetched opcode
identity, and the decoder consumes that stable value instead of reading memory
directly.

P2-002 may expose a pure decoder that accepts the already-fetched byte directly.
Fetch integration and the concrete Instruction Register implementation belong
to later CPU integration work. The Instruction Register is an emulator
architecture boundary; this decision does not claim that the LR35902
necessarily contains a literal hardware structure matching the eventual
emulator representation.

### 3.2 Base and CB opcode domains

**Status: Accepted.**

P2-002 decodes only the 256-byte unprefixed base-opcode domain. Every base byte
is classified as exactly one of:

- a valid semantic instruction;
- the `0xCB` prefix classification;
- an invalid opcode classification.

`0xCB` is a doorway into the separate 256-byte CB opcode domain, not a complete
executable instruction. A later CB-decoder milestone will classify the second
byte after the prefix.

Keeping the domains separate avoids prefix state inside the base decoder,
preserves a deterministic contract, permits exhaustive independent validation,
and leaves prefix progression with fetch and sequencing rather than semantic
classification.

### 3.3 Invalid opcode representation

**Status: Accepted.**

An invalid opcode is an explicit successful classification outcome. Supplying
an opcode with no valid instruction identity must not by itself cause the
decoder to panic. Invalid opcodes and the `0xCB` prefix must not collapse into
an ambiguous absent result.

The decoder completes its responsibility by identifying the invalid opcode.
Runtime policy for that classification belongs outside the decoder. An eventual
implementation should use an exhaustive tagged outcome where that naturally
expresses the architecture, but this architectural boundary is not justified
solely by a Rust language feature and does not prescribe a concrete Rust type.

### 3.4 Semantic decoder output

**Status: Accepted.**

A valid opcode decodes into a semantic instruction with explicit structural
operands. The decoded form may describe the operation, source, destination,
condition, addressing form, and immediate operand kind or width.

It must not describe executable micro-steps, CPU T-cycle scheduling, CPU
M-cycle progression, bus timing, write-back timing, or runtime execution order.
The decoder creates the semantic work order; later execution sequencing
determines how and when that work is performed.

### 3.5 Timing metadata

**Status: Accepted.**

Fixed or conditional instruction-duration fields must not be attached to a
decoded instruction merely to reproduce opcode-table timing values. Runtime
timing must emerge from the sequencer's actual execution path. The semantic
instruction must retain enough structural meaning for the sequencer to select
the correct path—for example, a conditional relative jump—but it must not
contain precomputed runtime timing policy.

Reference opcode timing tables are expected-behaviour and validation evidence
for this architectural area. They are not the runtime timing mechanism. This
principle complements RFC-0003 and RFC-0005: correct total duration remains
necessary, while hardware-visible sub-instruction ordering must also remain
representable.

P2-001's current instruction model contains `CycleCost` metadata. Reconciling
that implementation with this accepted decision is required before decoder
implementation, but is outside this documentation-only task. This ADR does not
modify source or silently declare that conflict resolved.

### 3.6 Operand fetching

**Status: Accepted.**

The decoder identifies required operand forms but does not fetch operand bytes.
For `LD A,d8`, decoding identifies an immediate 8-bit source; a later sequencer
coordinates retrieval of that byte.

The decoder must not access the bus, access memory, advance the Program Counter,
or retrieve immediate operands.

### 3.7 CPU-state independence

**Status: Accepted.**

The decoder must not inspect mutable CPU state. Given the same opcode domain and
opcode byte, it must always produce the same semantic classification.

For `JR NZ,r8`, decoding records the `NZ` condition as part of the semantic
instruction. It does not inspect the Zero flag or decide whether the branch is
taken. Condition evaluation belongs to execution sequencing.

### 3.8 Program Counter progression

**Status: Provisional.**

The sequencer is the provisional owner of Program Counter progression. The
decoder must never advance the Program Counter. A memory or bus read must not
silently decide instruction progression merely because a byte was read. The
sequencer should provisionally coordinate when opcode and operand consumption
advance the Program Counter.

This ownership is consistent with the current responsibility model but is not
presented as settled hardware fact. It must be checked against LR35902 hardware
evidence and the eventual fetch and sequencing model before promotion to
Accepted.

### 3.9 Current-instruction execution context

**Status: Accepted as an architectural direction.**

The CPU should maintain a dedicated execution context for the instruction
currently in progress. Conceptually, that context may retain:

- the decoded semantic instruction;
- the current execution phase;
- the current CPU M-cycle or CPU T-cycle position once those models are defined;
- operands fetched so far;
- transient state required to complete the instruction.

The Instruction Register remains the raw fetched opcode and must not be
overloaded as the complete execution-state object. The decoder should not need
to decode the same opcode repeatedly during one instruction.

This direction does not freeze a Rust structure, field set, or progression
granularity. Those details belong to later sequencer design.

## 4. Consequences

- Base and CB decoding remain independently testable 256-byte domains.
- Base decoding can be exhaustive without fetching a second byte.
- Invalid identities are ordinary classification results; their runtime effect
  remains an execution/control concern.
- Fetch and operand reads remain routed hardware-visible operations under
  RFC-0004 and RFC-0005.
- Conditional outcomes depend on later CPU-state evaluation, not decoding.
- Execution timing must be validated against reference timings but produced by
  the execution path rather than copied from decoded duration fields.
- The current instruction timing representation requires a separately approved
  source change before P2-002 can conform to this boundary.

## 5. Evidence classification and open gaps

### Accepted architectural constraints

- RFC-0003 requires deterministic emulated progression, explicit timing units,
  and support for hardware-significant sub-instruction ordering.
- RFC-0004 requires hardware-visible reads to use the routed memory boundary and
  prevents address resolution itself from advancing time.
- RFC-0005 places instruction execution and CPU state under CPU authority,
  requires routed opcode and operand fetches, and leaves decoder implementation
  details open.

### Evidence gaps and deferred verification

- No repository-selected opcode mapping source and version yet establishes the
  exact valid and invalid base-opcode identities.
- The provisional Program Counter ownership requires hardware and sequencer
  review.
- Exact runtime behavior after invalid-opcode classification remains outside
  this decoder decision and requires hardware evidence before implementation.
- The Instruction Register and current-instruction context are conceptual
  emulator boundaries, not claims about literal LR35902 internal structures.
- Exact CPU M-cycle and CPU T-cycle progression, bus timing, ALU timing, and
  write-back timing remain undecided.

## 6. Deferred next review boundary

The next architecture review should address execution sequencing and timing
progression. It may examine sequencer advancement granularity, CPU M-cycle and
CPU T-cycle representation, fetch and operand-consumption progression, and the
evidence required for hardware-visible access ordering.

This ADR does not decide those matters and does not authorize sequencer,
instruction, opcode, CPU step, or tick implementation.

## 7. Non-goals

- Rust decoder APIs or tagged outcome definitions.
- Opcode tables, opcode enums, or generated mappings.
- Base or CB decoder implementation.
- Operand fetching or effective-address calculation.
- Instruction execution or interrupt execution.
- Sequencer, CPU step, CPU M-cycle, or CPU T-cycle implementation.
- Bus, ALU, or write-back timing design.
- Changes to Accepted RFC status or requirements.
