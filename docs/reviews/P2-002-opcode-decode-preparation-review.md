---
Status: Draft
Branch: docs/p2-002-opcode-decode
Target: main

Purpose:
Persistent working document for architecture discussion.
Not authoritative until merged.

Origin:
Initial preparation review prior to opcode decoder implementation.
---

# P2-002 Opcode Decode Preparation Review

## 1. Repository state

### Current HEAD

```text
2ee29e5eb2d8c946587bde5ce4a0758ddb3f39fb
```

```text
2ee29e5 (HEAD -> main) P2-001: define the instruction model
```

### `git status --short` at survey time

```text
 D docs/source/P1-006-source-review.md
?? docs/P2-Plan.md
?? docs/architecture/
```

No files were modified, formatted, staged, restored, created, or deleted during
the original read-only survey.

### Workspace topology

```text
gb-desktop ──→ gb-core
gb-testkit ──→ gb-core
```

- `gb-core`: platform-independent emulated hardware state and behavior.
- `gb-desktop`: host integration; currently only constructs a `GameBoy`.
- `gb-testkit`: headless testing scaffold; currently verifies core connectivity
  and transaction construction.
- No external dependencies are present.

### Relevant files inspected

- `AGENTS.md`
- `docs/rfc/README.md`
- Accepted RFC-0001 through RFC-0010, with detailed focus on RFC-0002 through
  RFC-0005.
- `docs/game-boy-emulator-architecture-plan.md`
- `docs/ProjectDirection.md`
- Untracked `docs/P2-Plan.md`
- Untracked `docs/architecture/phase-1-core-infrastructure.md`
- Deleted working-tree file `docs/source/P1-006-source-review.md`, inspected
  read-only from `HEAD`.
- All Rust source and Cargo manifests in the three workspace crates.

## 2. Authority classification

### Accepted repository authority

- The explicit survey task.
- `AGENTS.md`.
- RFC-0001 through RFC-0010, all marked `Accepted`.
- P2-001 commit `2ee29e5eb2d8c946587bde5ce4a0758ddb3f39fb`.
- Existing committed tests as behavioral evidence below the RFCs.

Applicable requirements include:

- DMG-only scope; no speculative CGB decoding structures.
- CPU behavior remains inside `gb-core`.
- CPU memory accesses must use routed transactions.
- The CPU owns its state and execution progression but is not global scheduler
  authority.
- DMG ticks are descriptive timing units; decoding must not advance emulated
  time.
- Sub-instruction scheduling must remain possible.
- No unsafe code, speculative abstractions, duplicated hardware implementations,
  or unsupported accuracy claims.
- Rust changes require the full five-command validation baseline.

### Architecture and planning material

Tracked `docs/game-boy-emulator-architecture-plan.md` has lower authority than
accepted RFCs and contains an older Phase 2 breakdown:

- P2-002 is described as “fetch/decode/execute framework” or “instruction
  fetch/decode scaffolding.”
- It recommends machine-readable opcode metadata and explicit opcode coverage.

This older scope conflicts with the explicit survey boundary, which excludes
fetch integration and execution. The explicit task takes precedence.

### Untracked planning material

`docs/P2-Plan.md` describes:

- P2-002: Opcode Decode
- P2-003: Operand Fetch
- P2-009: CB Decode
- P2-011: CPU Step & Cycles

Although the document says “PHASE PLAN ACCEPTED,” it is untracked and therefore
is not accepted repository authority. Its decomposition is nevertheless
consistent with the survey task and committed P2-001 module documentation.

`docs/architecture/phase-1-core-infrastructure.md` is also untracked. It
accurately describes the existing fetch path but is planning or narrative
evidence, not binding architecture.

### Current implementation behavior

Current source behavior is evidence, not authority by itself:

- A routed opcode fetch exists.
- A successful fetch advances the program counter by one.
- No decoder, operand fetcher, instruction executor, step loop, or scheduler
  exists.
- P2-001’s instruction model is private to `gb-core`.

Recommendations in this report are explicitly labeled and do not constitute
accepted decisions.

## 3. Current ownership survey

| Responsibility | Current owner | Relevant file/API | Maturity/status | P2-002 relevance |
|---|---|---|---|---|
| CPU state | `Cpu` | `cpu.rs`: `Cpu` | Implemented, crate-private | Decoder should not receive or mutate it |
| Program counter | `Cpu::pc` | `pc`, `set_pc`, `complete_opcode_fetch` | Implemented | Existing fetch advances it; decoder must not |
| Register file | `Cpu` | A/F/B/C/D/E/H/L and pair accessors | Implemented and unit-tested | Operand identities reuse `Reg8`/`Reg16`; values are irrelevant |
| Flags | `Cpu::f` | Z/N/H/C accessors and setters | Implemented and unit-tested | Decoder describes conditions but must not evaluate flags |
| Memory/bus access | `GameBoy`, `BusRouter`, routed transactions | `core.rs`, `router.rs`, `transaction.rs`, `bus.rs` | Partial: WRAM/HRAM work; other owners return `Unimplemented` | Outside decoder |
| Opcode-byte reads | CPU request plus `GameBoy` orchestration | `make_opcode_fetch`, `fetch_next_opcode` | Implemented for supported routed memory | Input producer for a future decoder, but not part of decoding |
| Instruction representation | Instruction module | `instruction.rs`: `Instruction`, `Mnemonic`, `Operand` | Accepted and committed | Must be reused |
| Timing metadata | Instruction module | `CycleCost { base_ticks, conditional_extra_ticks }` | Descriptive only | Decoder must select metadata, not consume time |
| Length metadata | Instruction module | `InstructionLength` | Descriptive only | Decoder must select length, not advance PC |
| Stepping/orchestration | None | No step/run/scheduler API | Absent | Explicit non-goal |
| Execution | None | No handlers or dispatch | Absent | Explicit non-goal |
| Error handling | Bus/fetch layer | `BusResult`, `Result<u8, RouteOwner>` | Partial and bus-specific | No decode-error policy exists |
| Test infrastructure | Module-local tests and `gb-testkit` scaffold | `#[cfg(test)]` modules; `gb-testkit/src/lib.rs` | Strong unit-test pattern; minimal headless testkit | Decoder tests naturally belong in `gb-core` |

## 4. Current pipeline trace

There is no production CPU step entry point. The furthest implemented path is
the crate-private fetch helper:

```text
GameBoy::fetch_next_opcode
        │ implemented
        ▼
Cpu::make_opcode_fetch
        │ creates CPU read transaction at current PC
        │ does not mutate PC
        ▼
GameBoy::execute_transaction
        │ implemented for WRAM/HRAM
        ▼
BusRouter::resolve
        │ maps address to owner
        ▼
BusResult::Read(opcode)
        │
        ▼
Cpu::complete_opcode_fetch
        │ advances PC with wrapping_add(1)
        ▼
u8 opcode returned
        │
        ├── decode: absent
        ├── operand retrieval: absent
        ├── execution: absent
        ├── cycle consumption: absent
        └── stepping/scheduling: absent
```

| Stage | Status |
|---|---|
| CPU step entry point | Absent |
| Opcode-fetch request construction | Implemented |
| Routed opcode-byte read | Implemented for WRAM/HRAM; other regions are stubbed as `Unimplemented` |
| Successful-fetch PC increment | Implemented |
| Prefix handling | Absent |
| Opcode decode | Absent |
| Operand-byte retrieval | Absent |
| Further PC progression | Absent |
| Effective-address calculation | Absent |
| Execution/dispatch | Absent |
| Timing consumption | Absent |
| Scheduler coordination | Absent |

Program-counter behavior is precise:

- Creating a fetch request does not mutate `PC`.
- A successful fetch increments `PC` once using `wrapping_add(1)`.
- A failed fetch leaves `PC` unchanged.
- No instruction-length-based advancement exists.
- P2-002 should consume an already obtained opcode identity and should not call
  `fetch_next_opcode` itself.

## 5. Instruction-model compatibility review

| Classification | Finding |
|---|---|
| **Observation** | The mnemonic vocabulary covers the documented base families: loads, stack operations, arithmetic, logic, increments/decrements, flag operations, accumulator rotates, control flow, interrupt-control instructions, `HALT`, and `STOP`. |
| **Observation** | The mnemonic vocabulary covers the documented CB families: `RLC`, `RL`, `RRC`, `RR`, `SLA`, `SRA`, `SRL`, `SWAP`, `BIT`, `RES`, and `SET`. |
| **Observation** | Operand forms cover 8-bit registers, 16-bit register pairs, immediates, relative offsets, `SP+r8`, `(BC)`, `(DE)`, `(HL)`, `(HL+)`, `(HL-)`, high-page C/immediate forms, `(a16)`, conditions, restart targets, and bit indices. |
| **Observation** | Restricted `IndirectReg` correctly prevents `(AF)` and `(SP)` while retaining direct `AF`/`SP` use. |
| **Observation** | CB instructions need no prefix field after decoding; mnemonic, target, bit index, length two, and timing fully describe them. |
| **Observation** | `Immediate16` is context-dependent between data and branch targets; `Register16(Hl)` versus `Indirect(Hl)` and `Immediate16` versus `IndirectImmediate16` remain distinct. |
| **Observation** | `RegisterSpOffset` describes the compound `SP+r8` source. |
| **Architectural Concern** | `Instruction` deliberately permits invalid cross-field combinations. Decoder correctness must enforce valid mnemonic/operand/length/timing combinations. |
| **Architectural Concern** | Neither the prefix byte nor an invalid opcode is representable as an `Instruction`. A total unprefixed decoder therefore cannot simply return `Instruction` for every `u8`. |
| **Recommendation** | Do not change the accepted instruction vocabulary unless exhaustive decode preparation reveals a concrete missing valid form. No missing valid family was identified in this survey. |
| **Recommendation** | Treat contextual operand meaning as decoder-owned combination validity rather than adding more operand types preemptively. |
| **Blocking Issue** | The repository lacks an accepted, concrete mapping source against which “every opcode” can be proved. Vocabulary coverage is strong, but opcode-level completeness has not yet been established. |

The accepted model appears capable of representing all base and CB instruction
families. P2-002 should not redesign it. Some lint expectations in
`instruction.rs` may need mechanical retirement as production decoding starts
consuming the types; that is lint maintenance, not a model change.

## 6. Opcode-domain survey

### Expected domain shape

Subject to confirmation against an explicitly selected hardware source:

- Unprefixed domain: 256 byte identities.
  - 244 complete base instructions.
  - One `0xCB` prefix identity that is not itself a complete instruction.
  - Eleven commonly documented invalid or unused identities: `D3`, `DB`,
    `DD`, `E3`, `E4`, `EB`, `EC`, `ED`, `F4`, `FC`, `FD`.
- CB-prefixed domain: 256 second-byte identities, conventionally all defined.

The repository currently identifies “invalid-opcode behaviour” as a required
CPU concern but does not contain the exact invalid set or its behavioral policy.
The counts and candidate list above are therefore survey knowledge, not accepted
repository truth.

### Structured patterns

Potential structured decoding patterns include:

- `0x40..=0x7F`: register/memory load matrix, with `0x76` as the `HALT`
  irregularity.
- `0x80..=0xBF`: accumulator arithmetic/logical families over the
  register/`(HL)` target domain.
- Repeating low-range patterns for 8-bit `INC`, `DEC`, and immediate loads.
- Repeating 16-bit register-pair patterns for load, increment, decrement, and
  `ADD HL`.
- Conditional return/jump/call families.
- Restart targets encoded regularly.
- CB bytes naturally divide by high bits into rotate/shift, `BIT`, `RES`,
  and `SET`, with low bits selecting B/C/D/E/H/L/`(HL)`/A.

Irregular or explicit handling remains likely for:

- `NOP`, `STOP`, `HALT`, `DI`, `EI`, `DAA`, `CPL`, `SCF`, and
  `CCF`.
- Accumulator-only rotates.
- `LDH` and specialized load/addressing forms.
- `JP HL`, `RETI`, and `LD SP,HL`.
- The `0xCB` prefix.
- Invalid or unused unprefixed identities.
- Timing differences for `(HL)` CB targets.
- Conditional base versus taken timing.
- `STOP` length and its following byte, whose retrieval belongs outside pure
  opcode-identity decoding.

### Metadata responsibilities

P2-002 may describe:

- mnemonic;
- operands;
- instruction length;
- base DMG ticks;
- conditional extra DMG ticks.

P2-002 must not:

- retrieve remaining bytes;
- advance by instruction length;
- evaluate conditions;
- decide taken timing dynamically;
- consume DMG ticks.

### Available hardware-truth sources

Accepted RFC-0003 establishes the hierarchy:

1. Reproducible original DMG observations.
2. DMG reverse-engineering research, explicitly naming Gekkio’s *Game Boy:
   Complete Technical Reference*.
3. Hardware-validated diagnostic ROMs, explicitly naming Mooneye as an example.
4. Maintained documentation such as Pan Docs.
5. Agreement among high-accuracy emulators.
6. Provisional assumptions.

No checked-in opcode dataset, exact opcode citation, or machine-readable
metadata currently exists. The specific source and version used for P2-002
remains undecided.

## 7. Decoder input/output boundary

| Option | Advantages | Disadvantages | Existing-code interaction | Later-scope leakage |
|---|---|---|---|---|
| `u8 -> Instruction` for base opcodes | Small, pure, easy to call | Cannot represent `0xCB` or invalid bytes without panic/sentinel | Reuses `Instruction` directly | Encourages implicit illegal/prefix policy |
| `u8 -> Option<Instruction>` | Pure; `None` handles non-instructions | Conflates prefix and invalid identities | Minimal integration | Pushes ambiguous policy downstream |
| `u8 -> Result<Instruction, DecodeError>` | Typed invalid classification; no panic | Treating a valid prefix as an “error” may be semantically misleading | Requires a new internal error type | Safe if error is classification only |
| `u8 -> BaseDecodeOutcome` | Can distinguish instruction, CB prefix, and invalid opcode explicitly | Adds a new outcome type requiring review | Fits the complete 256-byte base domain | Does not require fetch or execution |
| Explicit prefix state plus byte, returning `Instruction` | One conceptual interface for both domains | Couples base and CB decoding and expands P2-002 into P2-009 | Requires caller to interpret prefix state | Risks premature integration |
| Separate `decode_base(u8)` and `decode_cb(u8)` | Clear independent domains; CB work can remain later | Requires a base-prefix outcome and two APIs eventually | Fits the untracked milestone split | Lowest leakage if CB function is deferred |

**Recommendation:** Use a separate crate-private base decoder whose input is an
already fetched unprefixed `u8`. Its output should explicitly distinguish:

- a complete `Instruction`;
- the CB-prefix identity;
- an invalid or unused opcode identity.

Do not add the CB decoder during P2-002 if P2-009 remains the intended CB
milestone.

This is a recommendation, not an accepted API. The exact outcome type and
invalid classification must be approved before implementation.

## 8. Purity and ownership review

| Concern | P2-002 boundary | Current/future owner | Reason |
|---|---|---|---|
| Memory reads | Outside | Current routed fetch path; future CPU execution coordination | Decoder input should already be a byte |
| Operand-byte reads | Outside | P2-003 through routed CPU transactions | They are hardware-visible access points |
| Program-counter advancement | Outside | CPU fetch completion and P2-003 progression | Decoder describes length but must not apply it |
| CPU mutation | Outside | CPU execution milestones | Pure decoding requires no `&mut Cpu` |
| Execution dispatch | Outside | P2-004+ and eventual step framework | Description is not execution |
| Register access | Outside | Operand retrieval/execution | Decoder uses register identities, not values |
| Flag evaluation | Outside | Conditional execution/control flow | Condition identity is descriptive |
| Dynamic branch decisions | Outside | Control-flow execution | Base/extra timing is metadata only |
| Interrupt handling | Outside | CPU plus interrupt-controller boundary under RFC-0005/RFC-0007 | No interrupt state belongs in decode |
| HALT behavior | Outside | CPU execution-state handling | Decoder may return `Mnemonic::Halt` only |
| STOP behavior | Outside | CPU execution-state handling and later operand retrieval | Decoder may return `Mnemonic::Stop` and length only |
| Cycle consumption | Outside | CPU execution and scheduler coordination | Decoder selects `CycleCost`; it does not advance time |

P2-002 can remain a deterministic, side-effect-free transformation from opcode
identity to descriptive classification.

## 9. Testing survey

1. **Suitable location:** Module-local tests beside a new crate-private decoder
   are the natural fit. Hardware truth must remain in `gb-core`, not
   `gb-testkit`.
2. **Construction patterns:** Preserve P2-001’s direct structural comparisons of
   `Instruction`, `Operand`, `InstructionLength`, and `CycleCost`.
3. **Exhaustive tests:** Iterating all 256 base identities is inexpensive and
   practical. A later CB decoder can independently iterate its 256 identities.
4. **Invalid opcodes:** Once the invalid set and classification are accepted,
   test every invalid identity individually and prove it does not decode as a
   normal instruction or panic.
5. **Independent domains:** Base tests should cover exactly the unprefixed
   domain. CB tests should remain absent until the CB milestone, apart from
   proving the base decoder classifies `0xCB` as a prefix.
6. **No mutation:** A pure decoder signature that accepts only `u8` and returns
   immutable descriptive data provides strong design evidence that it cannot
   mutate a supplied CPU or bus. Repeated-result tests can prove determinism.
   Runtime tests cannot prove the absence of every possible hidden global side
   effect, but no such global state currently exists.
7. **Compile-time typing:** Existing types prove individual operand-domain
   restrictions, including the absence of AF/SP indirect variants. They do not
   prove correct opcode mappings, valid instruction combinations, complete
   coverage, or timing correctness.
8. **Minimum validation:**

   ```text
   cargo fmt --all -- --check
   cargo clippy --workspace --all-targets --all-features -- -D warnings
   cargo test --workspace
   cargo build --workspace
   cargo build --workspace --release
   ```

A test derived from the same table as the implementation would mainly prove
internal consistency. Independent expected examples, complete classification
checks, and a later opcode audit are still needed to establish hardware
correctness.

## 10. Risk review

| Classification | Risk | Required control |
|---|---|---|
| **Architectural Concern** | Decoder performs opcode fetches | Accept only opcode identity, never a bus/core reference |
| **Architectural Concern** | Decoder advances `PC` | Keep all CPU state out of its signature |
| **Architectural Concern** | Operand retrieval enters P2-002 | Return operand kinds only; perform no additional reads |
| **Architectural Concern** | Execution/dispatch enters P2-002 | Return descriptive data, not handlers or operations |
| **Architectural Concern** | Timing description becomes timing consumption | Populate `CycleCost`; do not advance a scheduler or counter |
| **Recommendation** | Instruction model is redesigned without demonstrated need | Reuse P2-001 types unchanged except necessary lint housekeeping |
| **Architectural Concern** | Hardware truth is duplicated across a table, match logic, and tests | Establish one implementation truth source and independent verification strategy |
| **Recommendation** | Base and CB decoding become coupled | Keep separate domain APIs and milestones |
| **Blocking Issue** | Illegal-opcode policy remains implicit | Approve explicit classification and later execution consequence boundary |
| **Recommendation** | Tests claim invalid instructions are unrepresentable | Limit claims to typed operand domains and verified decode outcomes |
| **Observation** | Existing CPU/bus modules use broad or stale dead-code allowances | Do not expand those suppressions during decode work |
| **Recommendation** | New decoder receives blanket lint suppression | Use item-scoped expectations only where production use genuinely remains future |
| **Architectural Concern** | Decoder visibility becomes public | Keep module and API crate-private |
| **Architectural Concern** | `0xCB` is treated as an ordinary instruction or generic error | Give prefix identity an explicit result |
| **Blocking Issue** | No concrete opcode truth source/version is selected | Select and record the source before encoding mappings |
| **Observation** | The older tracked Phase 2 plan combines fetch, decode, and execute | Follow the narrower current task unless the plan is deliberately amended |

## 11. Unknowns and required decisions

| Question | Why it matters | Options | Recommendation | Blocks? |
|---|---|---|---|---|
| Where does decoder code live? | Controls coupling and visibility | `instruction.rs`; new sibling module; CPU submodule | New crate-private sibling decoder module | No, if approved in prompt |
| What is the base-versus-CB API shape? | `0xCB` is not a complete base instruction | Unified prefixed input; two functions; base outcome plus later CB function | Separate domains; defer CB function | **Yes** |
| How is `0xCB` represented by base decoding? | `Instruction` cannot represent a prefix | Error; `None`; explicit prefix outcome | Explicit prefix outcome | **Yes** |
| What is the invalid opcode set? | Exhaustive classification depends on it | Hard-coded candidate set; imported metadata; selected documented source | Verify against the chosen authority | **Yes** |
| What happens when an invalid opcode is decoded? | Panic, classification, and CPU lock are materially different | Panic; typed error; dedicated classification; execution-state result | Decoder classifies only; later execution policy owns behavior | **Yes** |
| Is a `DecodeError` appropriate? | Invalid bytes are emulated instruction-stream data, not malformed host input | `Result`; dedicated outcome enum; optional instruction | Dedicated outcome avoids calling prefix an error | **Yes** |
| How are mappings represented? | Affects auditability and duplicate truth | Exhaustive match; constant table; structured bit decoding plus explicit irregulars | Structured family decoding with explicit irregular cases, unless selected metadata favors a table | Needs approval; not necessarily RFC-level |
| Who owns timing metadata? | Prevents time progression leaking into decode | Decoder metadata versus scheduler state | Already decided: `Instruction::cycles`; decoder selects it | No |
| Who owns length metadata? | Prevents PC mutation leaking into decode | Decoder metadata versus fetcher | Already decided: `Instruction::length`; decoder selects it | No |
| What visibility is required? | Avoids unnecessary public API | Public; `pub(crate)`; private module-only | Private module, crate-private decode API | No |
| Are exhaustive base tests required now? | Determines P2-002 completion evidence | Representative only; total classification; full metadata audit | Require all 256 base identities classified; reserve independent full metadata audit for phase verification | Needs approval |
| Is CB decoding part of P2-002? | Changes scope from roughly one domain to two | Include now; defer to P2-009 | Defer to P2-009 | **Yes**, because planning sources differ |
| Which hardware document/version is authoritative? | Every mapping and timing value needs traceable truth | Gekkio; Pan Docs; another higher-ranked evidence package | Select one primary source under RFC-0003’s hierarchy and record any exceptions | **Yes** |
| Does `STOP` validate or consume its trailing byte in decode? | Affects purity and P2-003 boundary | Validate in decoder; retrieve later; treat opcode alone as identity | Decoder returns `STOP` metadata; P2-003 handles the following byte | Should be explicitly confirmed |

## 12. Milestone complexity assessment

**Is the currently planned P2-002 milestone attempting to solve more than one
architectural problem?**

Yes, if “P2-002” is interpreted from the older tracked architecture plan as a
fetch/decode/execute framework. That scope combines:

- routed opcode fetching;
- base decoding;
- CB decoding;
- invalid-opcode policy;
- API design;
- mapping representation;
- exhaustive verification;
- CPU integration;
- execution dispatch.

The explicit survey task and committed P2-001 boundary narrow P2-002 to
decoding, while untracked planning further separates CB decode into P2-009.
Under that narrower interpretation, base decoding is one engineering problem,
but it still depends on unresolved prefix, invalid-opcode, API, and
hardware-source decisions.

**Recommendation:** introduce a prerequisite architecture decision before
implementation. A new numbered RFC does not appear necessary if the decision
remains a task-local decoder contract consistent with RFC-0005, but
project-owner approval is required because the repository currently leaves the
contract open.

Smallest coherent sequence:

1. Approve decoder contract:
   - base-only domain;
   - explicit prefix classification;
   - explicit invalid classification;
   - selected hardware source;
   - internal visibility;
   - exhaustive base-domain expectation.
2. P2-002: implement pure unprefixed decoding.
3. P2-003: retrieve operands and perform post-opcode PC progression.
4. P2-009: implement the independent CB second-byte decoder.
5. P2-011: integrate fetch, decode, execution progression, and cycle reporting.

No implementation split was performed.

## 13. Recommended P2-002 boundary

1. **One engineering question**

   Given one already-fetched unprefixed opcode identity, which descriptive base
   instruction, CB-prefix classification, or invalid-opcode classification does
   it denote?

2. **Required input**

   - One unprefixed `u8`.
   - No CPU, bus, memory, PC, flag, scheduler, or prefix-state reference.

3. **Required output**

   A crate-private, deterministic classification containing exactly one of:

   - accepted P2-001 `Instruction`;
   - CB-prefix marker;
   - invalid or unused opcode identity.

4. **Files likely to change**

   - New crate-private decoder source file.
   - `crates/gb-core/src/lib.rs` for a private module declaration.
   - `crates/gb-core/src/instruction.rs` only if fulfilled temporary lint
     expectations must be retired; no model redesign.

5. **Files that must remain unchanged**

   - `cpu.rs`
   - `core.rs`
   - bus/router/transaction files
   - `gb-testkit`
   - `gb-desktop`
   - all RFCs and planning documentation unless separately authorized
   - unrelated working-tree documentation changes

6. **Required tests**

   - Exhaustive classification of all 256 unprefixed identities.
   - Every approved invalid identity classified explicitly.
   - `0xCB` classified as prefix, not an instruction or invalid byte.
   - Representative instruction metadata from every structured family.
   - Conditional base/extra timing examples.
   - Immediate versus indirect operand distinctions.
   - Deterministic repeated decoding.
   - No CPU, memory, PC, flag, or timing mutation.
   - Full workspace validation baseline.

7. **Explicit non-goals**

   - CB second-byte decoding.
   - Opcode fetch or bus access.
   - Operand-byte retrieval.
   - Effective-address calculation.
   - PC advancement.
   - Execution handlers or dispatch.
   - CPU stepping or mutation.
   - Flag evaluation.
   - Branch decisions.
   - HALT/STOP behavior.
   - Interrupt behavior.
   - Cycle consumption or scheduler integration.
   - Public decoder API.
   - Instruction-model redesign.

8. **Acceptance criteria**

   - Every unprefixed byte has exactly one explicit classification.
   - All valid base instructions use accepted P2-001 types.
   - Prefix and invalid bytes cannot masquerade as instructions.
   - Length and timing metadata use P2-001 representations.
   - Decoder is deterministic and side-effect-free.
   - No later-milestone responsibility enters the decoder.
   - No unnecessary visibility expansion or broad lint suppression.
   - All five validation commands pass.

9. **Estimated complexity**

   **Medium**, once the blocking contract and truth-source decisions are
   approved.

10. **Ready to begin**

    No. Prefix/invalid output semantics, CB scope, exhaustive-test scope, and
    the concrete hardware source must first be approved.

## Stop-gate outcome

**DECISION REQUIRED**

One or more architectural questions must be resolved before implementation.

**STOP.**
