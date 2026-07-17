# Rust Game Boy Emulator — Architecture and Development Plan

**Status:** Initial project plan  
**Initial platform:** Native desktop  
**Implementation language:** Rust  
**Initial emulated hardware:** Original monochrome Game Boy (DMG)  
**Primary objective:** Eventually run commercial DMG games well  
**Future boundary:** Permit later Game Boy Color support without prematurely implementing it

> The name “RustBoy” is used provisionally in this document and can be replaced once the project has a permanent name.

## 1. Project vision

RustBoy is a native desktop emulator for the original Nintendo Game Boy.

Its primary objective is to achieve reliable compatibility with legally obtained commercial DMG games through documented, deterministic, and thoroughly tested hardware emulation.

The project should favour, in order:

1. Correct hardware behaviour
2. Deterministic execution
3. Clear component ownership
4. Test-ROM-driven validation
5. Maintainable architecture
6. Performance based on measurement
7. User-facing enhancements after core correctness

Game Boy Color support is not part of the initial implementation. The architecture must nevertheless avoid assumptions that would require replacing shared foundations if CGB support is introduced later.

## 2. Locked project direction

```text
Primary goal:
Achieve strong compatibility with legally obtained commercial original
Game Boy software.

Initial supported hardware:
Nintendo DMG Game Boy only.

Future compatibility boundary:
The architecture must permit future Game Boy Color support without requiring
replacement of the shared CPU engine, cartridge framework, frontend contract,
test infrastructure, or overall component scheduler.

Non-requirement:
No CGB behaviour will be implemented or claimed during the DMG phases.
Future-proofing must not introduce speculative abstractions that complicate
or weaken the DMG implementation.

Frontend:
A native Rust desktop application using a platform-independent emulator core.
No browser, WebView, React, or JavaScript runtime.
```

## 3. Authority hierarchy

Repository decisions should follow this order:

```text
1. Current explicitly approved task
2. AGENTS.md
3. Accepted RFCs
4. Architecture documentation
5. Tests and established behavioural contracts
6. Existing implementation
7. Developer preference
```

Interpretation:

- A task can extend the architecture, but must identify deliberate architectural changes.
- Accepted RFCs cannot be silently contradicted.
- Existing code is not authoritative merely because it already exists.
- Tests that contradict accepted hardware rules should be corrected rather than preserved blindly.
- Proposed RFCs guide exploration but are not permanent constraints.

## 4. Recommended workspace

```text
rustboy/
├── AGENTS.md
├── Cargo.toml
├── README.md
├── LICENSE
├── docs/
│   ├── architecture.md
│   ├── compatibility.md
│   ├── validation.md
│   └── rfc/
│       ├── README.md
│       ├── RFC-0001-project-scope.md
│       ├── RFC-0002-core-boundaries.md
│       ├── RFC-0003-timing-model.md
│       ├── RFC-0004-memory-bus.md
│       ├── RFC-0005-cpu-execution.md
│       ├── RFC-0006-cartridge-model.md
│       ├── RFC-0007-ppu-frame-output.md
│       ├── RFC-0008-frontend-contract.md
│       ├── RFC-0009-determinism-and-state.md
│       └── RFC-0010-validation-policy.md
├── crates/
│   ├── gb-core/
│   ├── gb-desktop/
│   └── gb-testkit/
├── test-data/
│   ├── permitted/
│   └── README.md
└── scripts/
```

### `gb-core`

Owns all emulated Game Boy hardware behaviour:

- CPU
- Memory bus
- Cartridge and memory-bank controllers
- PPU
- APU
- Timers
- Interrupt handling
- DMA
- Joypad registers
- Serial registers
- Boot process
- Emulated clock
- Complete deterministic machine state

It must not depend on windowing, host audio devices, GPU APIs, file dialogs, keyboard APIs, controller APIs, wall-clock time, or frontend frameworks.

### `gb-desktop`

Owns interaction with the host computer:

- Native window
- Framebuffer presentation
- Keyboard input
- Controller input later
- File selection
- Configuration
- Audio-device output
- Application lifecycle
- User-visible errors
- Integer and aspect-correct scaling

It must not implement Game Boy hardware rules.

### `gb-testkit`

Owns reusable testing and diagnostics:

- Headless ROM execution
- Bounded-cycle execution
- Serial-output capture
- Framebuffer hashing
- Diagnostic-result detection
- Execution traces
- Reproducible failure reports
- Performance benchmarks

It may depend on `gb-core`; the core must never depend on it.

## 5. Core architecture

```mermaid
flowchart TD
    Desktop["Native desktop frontend"] --> Machine["Game Boy machine"]
    Testkit["Headless test runner"] --> Machine
    Machine --> CPU["CPU"]
    Machine --> Bus["Memory bus"]
    Bus --> Cart["Cartridge"]
    Bus --> Devices["PPU, timer, APU, joypad and DMA"]
```

### Machine coordinator

The machine coordinator owns the complete emulated console and advances it through deterministic operations.

```rust
pub struct GameBoy {
    cpu: Cpu,
    bus: Bus,
    clock: EmulationClock,
    run_state: RunState,
}

impl GameBoy {
    pub fn load_cartridge(cartridge: Cartridge) -> Result<Self, MachineError>;
    pub fn step_instruction(&mut self) -> StepResult;
    pub fn run_until_event(&mut self, event: RunEvent) -> RunResult;
    pub fn set_buttons(&mut self, buttons: ButtonState);
    pub fn framebuffer(&self) -> &FrameBuffer;
    pub fn drain_audio(&mut self, target: &mut Vec<AudioSample>);
}
```

The public API should expose meaningful operations rather than internal component mutation.

### Scheduling and timing

The CPU produces elapsed emulated cycles. Every affected hardware component advances from that same authoritative cycle count.

```text
Execute CPU operation
        ↓
Determine elapsed machine cycles
        ↓
Advance timers, PPU, APU, DMA and cartridge hardware
        ↓
Evaluate interrupts and hardware events
        ↓
Continue
```

No core subsystem independently consults host time. The desktop may pace execution, but cannot determine what occurs inside an emulated cycle.

### CPU ownership

The CPU owns:

- Registers and flags
- Program counter and stack pointer
- Opcode decoding
- Base and CB-prefixed instructions
- Instruction cycle counts
- Interrupt entry
- `HALT` and `STOP`
- Delayed interrupt-master-enable behaviour
- Arithmetic wrapping
- Invalid-opcode behaviour

The CPU accesses memory only through the bus and cannot directly inspect cartridge, PPU, or timer internals.

### Memory bus

| Address | Owner |
|---|---|
| `0000–7FFF` | Cartridge ROM and controller |
| `8000–9FFF` | PPU VRAM |
| `A000–BFFF` | Cartridge external RAM |
| `C000–DFFF` | Work RAM |
| `E000–FDFF` | Echo RAM |
| `FE00–FE9F` | PPU object attribute memory |
| `FEA0–FEFF` | Unusable range |
| `FF00–FF7F` | Hardware registers |
| `FF80–FFFE` | High RAM |
| `FFFF` | Interrupt-enable register |

The bus routes addresses; device-specific behaviour belongs to the receiving device.

### Cartridge system

Keep these concepts separate:

```text
Cartridge image
├── Header metadata
├── ROM data
├── Optional RAM
└── Cartridge controller
```

Controller progression:

1. ROM-only
2. MBC1
3. MBC3
4. MBC5
5. Less common controllers only when compatibility evidence justifies them

The desktop owns host file loading and saving. The cartridge owns the meaning and layout of save data.

### PPU

The PPU owns LCD registers, VRAM, OAM, scanline progression, PPU modes, backgrounds, windows, sprites, palettes, STAT behaviour, VBlank behaviour, LCD enable/disable behaviour, and framebuffer completion.

The frontend receives completed pixels and must not reconstruct tiles or sprites.

```rust
pub struct FrameBuffer {
    pixels: Box<[u8; 160 * 144 * 4]>,
}
```

RGBA output keeps the presentation contract independent of the emulated model. The project must not claim cycle-accurate PPU behaviour before it is actually modeled and validated.

### Timers and interrupts

The timer owns divider state, `DIV`, `TIMA`, `TMA`, `TAC`, selected divider-bit behaviour, falling-edge increments, and overflow/reload timing.

The interrupt controller owns enable state, request state, priority, and pending-interrupt determination. The CPU owns accepting and entering an interrupt.

### DMA

DMA is an explicit timed state machine, not an instantaneous memory copy. It owns its source address, transfer progress, transfer timing, access restrictions, and interaction with OAM and the bus.

### Joypad

The desktop supplies a complete logical button state. The joypad device owns Game Boy-visible selection and register behaviour.

```rust
pub struct ButtonState {
    pub a: bool,
    pub b: bool,
    pub start: bool,
    pub select: bool,
    pub up: bool,
    pub down: bool,
    pub left: bool,
    pub right: bool,
}
```

### APU

Audio should follow stable CPU, timer, interrupt, PPU, and representative-game operation.

The APU owns channel state, frame sequencing, counters, envelopes, sweep, waveform generation, registers, mixing, and deterministic sample generation. The desktop owns only buffering and host playback.

## 6. Native desktop architecture

Likely dependencies, to be confirmed when their phase begins:

| Purpose | Likely choice |
|---|---|
| Window and events | `winit` |
| Framebuffer presentation | `wgpu` |
| Audio output | `cpal` |
| File dialog | `rfd` |
| Controller input | `gilrs`, later |
| Logging | `tracing` |
| Errors | `thiserror` internally |
| Configuration | `serde` with a versioned format |

The desktop loop collects input, converts it to `ButtonState`, requests an execution budget, presents completed frames, queues audio, and handles application events.

It must never manually advance scanlines, interpret cartridge banks, modify CPU registers, synthesize Game Boy channels, treat rendering refresh as the emulated clock, or hide core defects with game-specific presentation fixes.

## 7. Future Game Boy Color boundary

CGB remains a future machine variant rather than dormant partial functionality.

Expected shared foundations:

- CPU instruction implementation
- Cartridge framework
- Frontend framebuffer and input contracts
- Test infrastructure
- State ownership principles
- Broad scheduler structure
- Error and tracing models

Expected extension areas:

- Machine selection
- CPU speed control
- Colour PPU behaviour
- VRAM and WRAM banking
- Colour palettes
- CGB DMA
- Additional registers
- Boot behaviour
- Compatibility-mode rules

Present-development rules:

- Do not scatter assumptions about DMG being the only possible machine through frontend APIs.
- Do not add unused CGB fields, branches, or abstractions.
- Do not claim CGB compatibility.
- Do not weaken DMG correctness to preserve hypothetical reuse.
- Record intentional extension points in RFCs.

## 8. Enforceable architectural boundaries

These rules belong in `AGENTS.md`.

### Core purity

```text
gb-core must remain independent of the operating system and presentation layer.
It must not depend on windowing, GPU, audio-device, controller, file-dialog,
wall-clock, or frontend libraries.
```

### Timing authority

```text
Emulated time is derived exclusively from emulated hardware progress.
Host time may pace execution but may not define hardware state transitions.
```

### Bus access

```text
The CPU accesses memory exclusively through the bus.
No CPU instruction may directly mutate cartridge or peripheral internals.
```

### Frontend isolation

```text
The desktop frontend receives pixels and samples and provides buttons,
cartridge bytes, and persistence services. It does not emulate hardware.
```

### Determinism

Given the same core version, initial state, ROM, boot configuration, input sequence, and execution budget, the core must produce the same hardware state, framebuffer, and audio samples. Host scheduling must not alter emulated outcomes.

### No game-specific patches by default

Do not add ROM-title checks, checksum-specific fixes, per-game timing branches, or frontend workarounds. Compatibility failures should first be treated as incorrect hardware emulation. Any true exception requires its own RFC and evidence.

### Unsafe Rust

`unsafe` should initially be prohibited in `gb-core`. If later required, it must have a demonstrated need, narrow scope, documented safety invariant, tests around the safe boundary, and an explicit architecture amendment.

### Dependency direction

```text
gb-desktop ──→ gb-core
gb-testkit ──→ gb-core

gb-core must not depend on either consumer.
```

### Failure handling

Malformed ROMs and unsupported cartridges return typed errors. Normal invalid input must not panic. Panics are reserved for genuinely impossible internal invariant violations.

## 9. Initial RFC catalogue

Every RFC should contain:

```text
Status: Proposed | Accepted | Superseded | Rejected
Created:
Last updated:

Context
Decision
Detailed rules
Alternatives considered
Consequences
Validation
Future amendments
```

### RFC-0001 — Project Scope and Compatibility Objective

Defines DMG-only initial scope, commercial compatibility objective, native Rust frontend, future CGB boundary, legal ROM handling, and non-goals. Initial status: **Accepted**.

### RFC-0002 — Core and Host Boundary

Defines crate responsibilities, dependency direction, frontend contracts, and the prohibition against host concerns in the core. Initial status: **Accepted**.

### RFC-0003 — Emulated Time and Scheduling

Defines cycle terminology, CPU-to-device advancement, interrupt evaluation points, host pacing, frame completion, future audio pacing, and permitted approximations by phase. Accept before CPU implementation.

### RFC-0004 — Memory Bus and Device Ownership

Defines the address map, routing ownership, echo RAM, unusable regions, hardware-register dispatch, access restrictions, and tracing. Accept before bus implementation.

### RFC-0005 — CPU Execution Contract

Defines registers, execution results, cycle accounting, flags, wrapping, interrupt entry, `EI`, `DI`, `HALT`, `STOP`, invalid opcodes, and trace format. Accept before instructions.

### RFC-0006 — Cartridge and Persistence Model

Defines parsing, validation, controllers, MBC progression, save ownership, atomic persistence, and unsupported-cartridge behaviour. Accept before banking.

### RFC-0007 — PPU and Framebuffer Contract

Defines PPU timing ownership, modes, rendering strategy, framebuffer format, frame-ready events, DMG palette separation, and the future CGB boundary. Keep proposed until initial PPU research is complete.

### RFC-0008 — Native Frontend Contract

Defines native-window and renderer responsibilities, scaling, input, fullscreen, ROM selection, error presentation, and the prohibition against frontend hardware logic. Keep proposed until the visual phase.

### RFC-0009 — Determinism and Serializable State

Defines determinism, prohibition on core wall-clock access, reset behaviour, state hashing, future save-state requirements, and versioning. This does not add save states now. Initial status: **Accepted**.

### RFC-0010 — Validation and Compatibility Evidence

Defines test-ROM handling, headless execution, framebuffer evidence, serial capture, timeouts, compatibility claims, regressions, and manual records. Initial status: **Accepted**.

Later RFCs may cover detailed timer behaviour, DMA, APU sampling, boot initialization, save-state format, CGB support, and debugger/tracing facilities. They should be created only when they become relevant.

## 10. Development roadmap

### Phase 0 — Governance and scaffold

**Goal:** Establish a buildable workspace with enforceable direction.

Deliverables:

- Workspace and three crates
- `AGENTS.md`
- Architecture document
- Foundation RFCs
- Formatting, linting, tests, and builds
- CI-ready validation script
- ROM licensing policy
- Typed top-level errors
- Blank native window

Success condition: all crates build and test, dependency direction is correct, the desktop opens a blank window, and the core has no host dependencies.

### Phase 1 — Cartridge loading and memory foundation

**Goal:** Safely load and inspect ROM-only cartridges.

Deliverables include header parsing and validation, cartridge capability metadata, ROM-only controller, basic bus routing, WRAM, HRAM, routing tests, unsupported-cartridge errors, and a headless ROM loader.

No CPU, PPU, bank switching, or boot ROM yet.

### Phase 2 — CPU foundation

**Goal:** Implement and validate the complete base and CB-prefixed instruction sets.

Suggested tasks:

```text
P2-001  Registers and flags
P2-002  Fetch/decode/execute framework
P2-003  Load and transfer instructions
P2-004  Arithmetic and flags
P2-005  Control flow and stack
P2-006  Bit operations and CB instructions
P2-007  Interrupt-control instructions
P2-008  Complete opcode-table audit
P2-009  Diagnostic ROM integration
```

Success requires explicit opcode coverage, exact cycle results, and applicable diagnostic-ROM passes. Avoid implementing every opcode in one task.

### Phase 3 — Interrupts and timers

Implement interrupt registers, priority, dispatch, `IME`, delayed `EI`, `HALT`, the HALT bug, divider, timer edges, and overflow/reload timing.

Success requires timer and interrupt diagnostics plus identical repeated headless runs.

### Phase 4 — Minimal PPU and native display

Progression:

1. LCD registers and LY
2. PPU modes and VBlank
3. Background tiles
4. DMG palette conversion
5. Frame completion
6. `wgpu` presentation
7. Scaling and resize handling
8. Window layer
9. Sprites
10. Priority and access restrictions

The first visible frame is an integration milestone, not broad-compatibility evidence.

### Phase 5 — Boot and input

Add boot-ROM mapping, optional user-provided boot ROM, documented boot-ROM-free initialization, joypad behaviour, interrupts, keyboard mapping, focus-loss handling, reset, and cartridge reload.

No proprietary boot ROM is distributed.

### Phase 6 — Cartridge banking and saves

Progression:

1. MBC1
2. Persistent external RAM
3. MBC3 without RTC
4. MBC3 RTC
5. MBC5
6. Controller-specific diagnostics

Save data must avoid partial-file corruption, use an explicit location, report failures, and remain separated from controller semantics.

### Phase 7 — Compatibility hardening

Focus on detailed PPU timing, window and sprite edge cases, DMA, LCD enable/disable, access restrictions, serial behaviour, interrupts, cartridge quirks, and boot-state accuracy.

Every compatibility regression requires a reduced test or reproducible test-ROM case. Compatibility is reported per title and tested scenario.

### Phase 8 — Audio

Add APU registers, pulse channels, wave channel, noise channel, frame sequencer, envelopes, sweep, deterministic sampling, a bounded buffer, `cpal` output, and underflow/overflow diagnostics.

Host audio must not become hardware-time authority.

### Phase 9 — Usability and compatibility release

Add ROM selection, recent files, configurable input, controller support, palette selection, fullscreen, volume and mute, save management, user-facing errors, compatibility reporting, Windows packaging, and release-mode validation.

### Phase 10 — Advanced capabilities

Potential later features include save states, rewind, fast-forward, debugger, memory and tile viewers, tracing, screenshots, link cable, and movie recording.

### Phase 11 — Game Boy Color preparation

Begin only after credible DMG compatibility. First audit the accepted RFCs and implementation against actual CGB requirements. Then define the machine variant, CPU speed, banked memory, colour PPU, CGB DMA, and compatibility modes without regressing DMG behaviour.

## 11. Explicit initial non-goals

- Game Boy Color support
- Super Game Boy enhancements
- Link cable or networking
- Netplay
- Cheats
- Save states
- Rewind or fast-forward
- Debugger UI
- Shader effects
- Mobile or web builds
- Automatic ROM downloads
- Distribution of commercial ROMs or proprietary boot ROMs
- Unsupported accuracy claims
- Premature optimization
- Game-specific compatibility hacks

## 12. Validation strategy

| Layer | Purpose |
|---|---|
| Unit tests | Individual rules and edge cases |
| Component tests | CPU, bus, timer, PPU, and cartridge behaviour |
| Integration tests | Cooperation between hardware components |
| Diagnostic ROMs | Behaviour exercised through real instruction execution |
| Headless regressions | Deterministic full-machine execution |
| Framebuffer checks | Stable visual-output verification |
| Manual testing | Interaction, presentation, and audio perception |
| Benchmarks | Performance regression detection, not correctness |

### Unit and opcode testing

Test arithmetic flags at boundaries, half-carry and carry, wrapping, stack order, bus boundaries, echo RAM, prohibited ranges, header parsing, banking, timer edges, interrupts, sprite selection, and clipping.

Maintain machine-readable opcode metadata containing opcode, mnemonic, length, cycle counts, implementation status, and test coverage. A populated match arm is not proof of correctness.

### Diagnostic ROMs

Include only legally redistributable test ROMs whose licences permit it. Otherwise document their expected location, exclude them from version control, skip clearly when unavailable, and never report skipped suites as passes.

The testkit should support serial success messages, known memory protocols, bounded execution, timeout failures, register dumps, and execution traces on failure.

### Golden outputs

Framebuffer hashes prove that output remained stable, not that it was originally correct. Every golden result should record its source, expected behaviour, trust basis, frame/cycle boundary, and palette assumptions.

### Determinism

Run identical scenarios twice and compare CPU registers, memory, interrupt state, PPU state, framebuffer hashes, cartridge state, and eventually audio. Apply input at explicit emulated cycle or frame boundaries.

### Compatibility records

Record:

```text
Title
ROM identity/checksum
Cartridge controller
Boot result
Graphics status
Input status
Audio status
Save status
Known defects
Core version tested
Test date
```

Use these ratings:

- Not tested
- Does not boot
- Boots
- Playable with major defects
- Playable with minor defects
- No known defects in tested scenarios

Do not use a vague compatible/not-compatible checkbox.

### Manual validation

Desktop checks should cover clean startup/shutdown, aspect ratio, integer scaling, cartridge reloads, focus-loss input release, stale-frame prevention, and resource stability.

Audio checks should cover crackle, pitch stability, growing delay, mute/device failure isolation, and clean shutdown.

### Performance

Track headless emulated frames per second, execution time, audio generation, allocations, framebuffer upload time, release/debug identity, and host CPU usage.

A DMG emulator should comfortably exceed real time on an ordinary modern PC in release mode. If it does not, profile before changing architecture.

### Fuzz and property testing

Useful fuzz targets include cartridge headers, bus operations, instruction decoding, save loading, configuration, and future state deserialization.

Useful properties include no out-of-bounds storage access, controlled malformed-input failures, correct width wrapping, deterministic replay, and typed unsupported-cartridge errors.

## 13. Standard validation commands

```powershell
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo test --workspace
cargo build --workspace
cargo build --workspace --release
```

Eventually consolidate routine validation:

```powershell
.\scripts\validate.ps1
```

Keep optional diagnostic and compatibility suites explicit:

```powershell
.\scripts\validate.ps1 -IncludeDiagnosticRoms
.\scripts\compatibility.ps1
```

Normal validation must not imply optional tests ran when their external data was unavailable.

## 14. Definition of done

A task is complete only when:

- Requested behaviour exists.
- Accepted RFCs are respected.
- Hardware behaviour remains in `gb-core`.
- Relevant successful and edge behaviour is tested.
- Expected invalid input returns typed errors.
- No unrelated features were introduced.
- Contract changes update documentation.
- Formatting, linting, tests, and builds pass.
- Optional suites are reported separately.
- The implementation report lists files, decisions, validation, and limitations.

Compatibility fixes additionally require a reproducible failure, identification of the incorrect hardware rule, a regression test, and evidence that the fix is not title-specific.

## 15. Recommended first delivery sequence

```text
P0-001  Create workspace and crate boundaries
P0-002  Add AGENTS.md and accepted foundation RFCs
P0-003  Add unified validation and CI structure
P1-001  Define cartridge types and parse DMG headers
P1-002  Implement ROM-only cartridge access
P1-003  Establish bus routing and internal RAM
P1-004  Build the headless test-runner foundation
P2-001  Define CPU registers, flags, and step contract
P2-002  Implement instruction fetch/decode scaffolding
```

The first implementation prompt should cover **P0-001 only**, or at most P0-001 plus the mechanical portion of P0-002.

RFC content should not be casually generated and accepted by an implementation agent in the same task. Architectural decisions should be reviewed deliberately before becoming repository authority.
