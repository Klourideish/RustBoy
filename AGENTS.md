# RustBoy Agent Instructions (AGENTS.md)

This document contains repository-wide instructions that govern all automated agents and human developers working on this project. These rules are binding.

---

## 1. Authority Hierarchy

All repository decisions must follow this strict priority order:

1. **Current Explicitly Approved Task**: The immediate prompt or assignment instructions.
2. **AGENTS.md (This Document)**: Enforces code quality, safety, boundaries, and validation requirements.
3. **Accepted RFCs**: Official architectural decisions (located under `docs/rfc/`).
4. **Architecture Documentation**: General plan documents under `docs/`.
5. **Tests and Behavioral Contracts**: Test suites asserting correctness.
6. **Existing Implementation**: Current codebase.
7. **Developer Preference**: Individual styling or code structure choices.

### Key Rules
* **No Authoritative Legacy**: Existing code is not authoritative simply because it exists.
* **RFC Invariance**: Accepted RFCs must not be silently contradicted.
* **Correcting Tests**: Tests that contradict established hardware rules should be corrected, not preserved blindly.
* **Explicit Overrides**: Any task that intentionally alters an accepted architectural decision must explicitly call out the change.
* **Proposed RFCs**: Proposed (unaccepted) RFCs may guide investigation but do not carry repository authority.

* **Implement architectural seams early, but defer architectural complexity until it is justified.

If an accepted RFC establishes a stable boundary, ownership model, or public API, implement that boundary as soon as it becomes relevant rather than relying on temporary shortcuts that will require later replacement.

Do not introduce speculative abstractions, placeholder modules, or generic interfaces solely to anticipate possible future requirements. Every abstraction should be justified by accepted architecture or demonstrated implementation need.

---

## 2. Project Direction

* **Language**: Game Boy emulation and native application implementation code must be written in Rust. Supporting scripts (such as PowerShell or other repository scripts), configuration, documentation, CI files, manifests, and packaging metadata may use appropriate non-Rust formats.
* **Platform**: Build as a native desktop application. No web browser, WebView, React, or JavaScript runtimes.
* **Target Hardware**: The original monochrome Nintendo DMG Game Boy.
* **Objective**: Strong compatibility with legally obtained commercial original DMG software.
* **Core Purity**: The emulation core must remain platform-independent.
* **Future CGB Boundary**: Future Game Boy Color (CGB) support must remain architecturally possible, but no CGB features, fields, or logic may be implemented or claimed during the DMG phases. Future-proofing must not introduce speculative abstractions that weaken or complicate DMG implementation.
* **Prioritization**: Correctness and deterministic hardware behavior take priority over visual features and premature optimization.

---

## 3. Crate Boundaries and Dependency Flow

The repository is organized into three distinct crates under `crates/`. No circular or optional reverse dependencies are permitted.

```
gb-desktop ──→ gb-core
gb-testkit ──→ gb-core
```

### Crate Roles
* **`gb-core`**:
  * Owns all emulated Game Boy hardware behavior, internal timing, and deterministic machine state.
  * Must remain completely independent of the host operating system, GUI, GPU, sound cards, filesystem, and wall-clock.
  * **Must not** depend on `gb-desktop` or `gb-testkit`.
* **`gb-desktop`**:
  * Owns all host interactions: window creation, input device mapping, configuration persistence, host audio playback, and application lifecycle.
  * **Must not** implement Game Boy hardware logic.
* **`gb-testkit`**:
  * Owns headless test orchestration, diagnostic-ROM runners, tracing, framebuffer verification, and compatibility evidence.
  * **Must not** contain duplicate Game Boy hardware logic.

---

## 4. Hardware and Timing Boundaries

* **Timing Authority**: Emulated time is derived exclusively from emulated cycle progress. No subsystem in `gb-core` may consult host system clocks. Host time may eventually pace execution or presentation, but it must not define hardware state transitions or alter deterministic core outcomes.
* **Bus Routing**: Once a memory bus is implemented, the CPU must read and write memory strictly through it. No CPU instruction may directly mutate cartridge or other device internals.
* **Frontend Isolation**: Frontend code may provide logical inputs and consume outputs (completed framebuffers and audio buffers) but must not directly access or alter internal emulated registers.
* **No Game Hacks**: Game-specific title checks, checksum overrides, per-game timing offsets, or frontend hacks are prohibited. Compatibility failures must first be treated as emulation bugs in the core.

---

## 5. Determinism Rule

Given the same core version, initial machine state, cartridge data, boot configuration, emulated input sequence, and execution cycle budget:
* The core must produce the identical final machine state, framebuffer pixels, and audio output.
* Host scheduling, CPU speed, or execution timing must not influence the emulated result.

---

## 6. Rust and Safety Rules

* **No Unsafe Code**: Unsafe Rust is prohibited. Existing `#![forbid(unsafe_code)]` directives must be preserved in all crates.
* **Unsafe Escalation**: Any future introduction of `unsafe` requires an explicitly approved architectural change, a demonstrated need, narrow scope, documented safety invariants, and tests around the safe boundary.
* **Error Handling**: Malformed or unsupported external input (e.g., corrupt ROMs, invalid settings) must return typed `Result::Err` values. Panics are reserved for internal, impossible invariant violations.
* **Wrapping Arithmetic**: Arithmetic relying on Game Boy register/counter wrapping must use explicit wrapping methods (e.g., `wrapping_add`).
* **Minimal Dependencies**: Dependencies must only be added when required by the active task. Speculative dependencies and placeholder frameworks are prohibited.

---

## 7. Scope Discipline

When executing tasks:
* Implement **only** the approved task scope. Do not speculate or add features.
* Do not claim unsupported compatibility, accuracy, cycle accuracy, or hardware coverage.
* Preserve unrelated user changes and repository documentation.
* Avoid TODO-heavy placeholder modules and empty files for speculative future components.
* Stop and report material conflicts rather than silently replacing established architecture.

---

## 8. Testing and Validation

### Validation Baseline
The baseline requires the following five commands to be run and pass for any changes affecting Rust source, Cargo manifests, dependencies, build configuration, or executable behavior:
1. `cargo fmt --all -- --check`
2. `cargo clippy --workspace --all-targets --all-features -- -D warnings`
3. `cargo test --workspace`
4. `cargo build --workspace`
5. `cargo build --workspace --release`

For documentation-only changes, the debug and release build commands (4 and 5) may be omitted when the approved task explicitly permits that omission. Omitted commands must always be reported explicitly as not run, and must never be reported as passed.

### Execution Rules
* Run all task-specific test suites in addition to the baseline.
* Never report a command as passed if it was not executed.
* Report optional external diagnostic suites separately.
* Missing optional test ROMs must result in skipping, not a false success. Do not report skipped tests as passes.
* Hardware correctness tests always take priority over snapshotting accidentally incorrect behavior.
* Emulator-behavior and compatibility bug fixes require a reproducible test case and regression coverage. This does not apply to spelling, formatting, or documentation-only corrections.
* Always measure release-mode performance before optimizing.

---

## 9. ROM and Firmware Policy

* **Prohibited Content**: Do not commit commercial game ROMs, proprietary boot ROMs, firmware, decryption keys, or other copyrighted data.
* **Homebrew & Diagnostics**: Permitted homebrew/diagnostic ROMs can be included only if their licenses allow redistribution, and their license and source must be fully documented in the repository.
* **Separation**: Externally supplied optional test data must be kept separate from committed test data.

---

## 10. Documentation and RFC Discipline

* **Design Changes**: Substantive architectural changes or additions must be formally proposed and accepted through numbered RFC files under the planned location `docs/rfc/`.
* **Current RFC Status**: No RFC documents are currently created or accepted. The RFC lifecycle and acceptance process will be established separately.
* **Accuracy**: Documentation and inline comments must clearly distinguish between what is currently implemented and what is future design intent.
* **Meaningful Comments**: Code comments should explain hardware-level reasoning, rules, or gotchas rather than simply restating the Rust syntax.

---

## 11. Completion Report Format

Upon finishing a task, the developer or agent must provide a report covering:
1. **Summary**: Concise overview of the completed work.
2. **Files Changed**: List of created or modified files.
3. **Architectural Decisions & Assumptions**: Key design decisions or assumptions made.
4. **Tests Added/Changed**: Summary of new or modified test coverage.
5. **Validation Results**: Exact commands run and their output status.
6. **Blockers & Limitations**: Known issues, limitations, or deviations.
7. **Non-Goals Confirmed**: Explicit confirmation that no out-of-scope work was performed.
