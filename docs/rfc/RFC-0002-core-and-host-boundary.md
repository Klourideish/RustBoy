* **RFC**: 0002
* **Title**: Core and Host Boundary
* **Status**: Proposed
* **Created**: 2026-07-17
* **Last updated**: 2026-07-17

---

## 1. Summary

This RFC proposes the responsibility, dependency, and communication boundaries between the three crates in the workspace: `gb-core`, `gb-desktop`, and `gb-testkit`. 

* **`gb-core`** owns all emulated Game Boy hardware behavior, authoritative internal states, and deterministic emulated clock progression.
* **`gb-desktop`** owns native host integration, presentation, input mapping, and application lifecycles.
* **`gb-testkit`** owns headless test orchestration, diagnostics, and correctness validation.
* **Dependency Flow** points strictly toward `gb-core`. The core receives data and input through platform-neutral contracts and returns emulated outputs and typed results without controlling host devices.

This RFC defines crate boundaries and architectural roles, not detailed API signatures for components that do not yet exist.

---

## 2. Context

Emulator implementations can easily become coupled to host operating system details such as window events, GPU graphics contexts, sound card buffers, filesystem layouts, wall-clock time, and test frameworks. If this coupling occurs:
* Deterministic behavior is harder to guarantee and validate.
* Host scheduling and platform differences can influence execution results inside the core.
* Reproducible headless testing is weakened, making it difficult to run verification tests in non-GUI or automated environments.

Furthermore, placing emulator hardware logic inside the desktop frontend or test suite creates competing, redundant implementations that are difficult to align. Placing host integration rules inside the core makes hardware behavior hard to validate independently. Although the workspace already contains the three target crates, their lasting responsibilities, communication limits, and dependency flow require Accepted architectural authority to prevent boundaries from eroding.

---

## 3. Decision — Dependency Direction

We propose the following crate dependency boundaries:

```
gb-desktop ──→ gb-core
gb-testkit ──→ gb-core
```

### Prohibitions
* `gb-core` **must not** depend on `gb-desktop` or `gb-testkit`.
* `gb-desktop` **must not** depend on `gb-testkit`.
* `gb-testkit` **must not** depend on `gb-desktop`.
* Circular dependencies and optional reverse dependencies (e.g. features designed to bypass these boundary rules) are strictly prohibited.

### Crate Type Isolation
* **Shared Emulator-Domain Types**: Belong in `gb-core` if they are part of the core's public contract.
* **Host-Only Types**: Belong strictly in `gb-desktop`.
* **Diagnostic Orchestration and Report Types**: Belong strictly in `gb-testkit`.
* **Utility Crates**: A future shared utility crate requires separate architectural review. It must not be created prematurely merely to avoid deciding component ownership.
* **External Dependencies**: Third-party dependencies must be added only to the crate that owns the relevant responsibility (e.g., windowing dependencies belong in `gb-desktop`).

---

## 4. Crate Responsibilities

### gb-core Ownership
`gb-core` is the platform-independent emulation core. It owns all behaviors observable by emulated software, including eventually:
* Authoritative machine coordination.
* CPU state, registers, flags, and instruction decoding/execution.
* Memory bus routing and mapped peripheral access.
* Cartridge header parsing, capability metadata, and controller (MBC) banking.
* Internal RAM (WRAM, HRAM) and emulated hardware registers.
* System timers and interrupt generation/acceptance.
* PPU emulation, modes, scanline timing, and pixel generation.
* APU emulation, channels, mixing, and audio sample generation.
* Direct Memory Access (DMA) transfer progression.
* Joypad register selection and input register behavior.
* Serial link registers and transfer timing.
* Boot ROM mapping and post-boot machine initialization.
* Emulated clock cycle progress.
* Deterministic reset.
* Complete authoritative emulated state.

`gb-core` **must not**:
* Create windows or process host OS events.
* Interact with host GPU or rendering APIs.
* Open, manage, or write to host audio playback devices.
* Poll keyboards, game controllers, or mouse devices.
* Display user-facing file dialogs or alert boxes.
* Determine host save-data file paths or read/write directly from the host filesystem.
* Inspect host wall-clock time to pace or determine hardware behavior.
* Sleep threads or pace core execution to match real-world speed.
* Maintain application state like recent-file lists or user configurations.
* Depend on Windows-specific or host-OS-specific APIs.

### gb-desktop Ownership
`gb-desktop` is the native desktop frontend. It owns all interactions with the host environment, including:
* Native application startup, main loop, and clean shutdown.
* Window creation, event loops, and OS event processing.
* Presentation of completed framebuffers to the display.
* Integer and aspect-correct display scaling.
* Host keyboard and controller mapping to logical button states.
* Delivering logical button states to `gb-core`.
* Opening file dialogs and accessing the host filesystem.
* Loading cartridge bytes and optional boot-ROM bytes from user-selected files.
* Deciding save-data file locations.
* Atomic, durable writing of battery-backed save data to the host disk.
* Host audio-device selection, initialization, and sample buffering.
* User configuration persistence and recent-file history.
* Application logs and console/UI log presentation.
* Presenting user-visible errors and alerts.
* Desktop packaging and native lifecycle behaviors.
* Pacing core execution in real-time (without becoming the clock authority).

`gb-desktop` **must not**:
* Decode or execute Game Boy CPU instructions.
* Implement mapped memory registers or address routing.
* Intercept or interpret MBC bank-switching writes.
* Render tiles or sprites directly from emulated VRAM.
* Implement scanline, interrupt, or pixel fetcher PPU modes.
* Emulate APU channels, envelopes, or sweeps.
* Generate hardware interrupts.
* Modify private core states to hide frontend timing errors or audio lags.
* Contain title-specific emulation hacks.
* Directly mutate private `gb-core` fields.

*Note: The desktop may scale completed framebuffers or resample core audio data for host presentation, provided these transformations do not alter emulated hardware logic.*

### gb-testkit Ownership
`gb-testkit` owns reusable testing and validation facilities. It is responsible for:
* Headless execution of `gb-core` instances.
* Running the emulator core to bounded cycle limits or specific emulated events.
* Orchestrating diagnostic-ROM test runs (e.g., loading test data, detecting timeouts).
* Capturing serial link output and interpreting test result codes.
* Setting up specific test scenarios.
* Injecting deterministic input streams at exact emulated cycle budgets.
* State comparison, hashing, and framebuffer golden output verification.
* Gathering execution traces through deliberate core-provided contracts.
* Formatting failure reports, register dumps, and state snapshots.
* Collecting compatibility evidence records.
* Headless performance benchmarks.

`gb-testkit` **must not**:
* Re-implement or duplicate CPU, PPU, APU, bus, cartridge, timer, interrupt, or DMA behaviors.
* Special-case diagnostic ROMs (e.g. bypassing the normal CPU path to force a pass).
* Determine pass/fail test criteria based on host wall-clock execution speeds.
* Modify private core fields via test-only backdoors to simplify test setup.
* Become a runtime dependency of `gb-core` or `gb-desktop`.

---

## 5. Permitted Boundary Inputs

Data crossing from a consumer (`gb-desktop` or `gb-testkit`) into `gb-core` must be platform-neutral. Permitted inputs include:
* Immutable cartridge ROM bytes or a typed core-owned cartridge object.
* Optional boot-ROM bytes.
* Logical Game Boy button states (translated from host inputs).
* Explicit emulated execution requests or budgets (e.g. step one instruction, or run until a specific emulated budget or event is reached).
* Core lifecycle commands (reset, load cartridge).
* Externally persisted cartridge RAM/RTC state supplied as bytes or typed core-owned state.
* Future deterministic test events scheduled in an explicit emulated time or event domain.

### Requirements
* `gb-core` must not receive host filesystem paths. Cartridge and boot data must be supplied as memory slices or data objects.
* Host keyboard scan-codes and controller buttons must be mapped to logical emulator controls before entering `gb-core`.
* Host system timestamps must not be passed into `gb-core`. Deterministic input pacing must occur in the emulated time or event domain.
* Input data must be validated at the boundary, returning typed errors rather than panicking.

---

## 6. Permitted Boundary Outputs

Data returned from `gb-core` to a consumer must describe emulated outcomes rather than host operations. Permitted outputs include:
* Completed framebuffer pixels in a documented, platform-neutral core-owned format whose exact representation is deferred.
* Synthesized audio samples in a documented core-owned format.
* Battery-backed cartridge RAM/RTC state (meaning and emulated contents owned by the core) requiring host storage.
* Typed execution results, run states, and machine events (e.g., VBlank, error states).
* Typed loading and validation errors.
* Read-only diagnostic snapshots, trace events, or register dumps.
* Future versioned serializable machine state only after a separately Proposed and explicitly Accepted RFC defines it.

### Requirements
* `gb-core` does not display, play, or save outputs. It only provides data and signals completed segments.
* Consumers must not infer private hardware state from unstable internal layouts. Diagnostic tools must use public, read-only observation contracts.
* This RFC does not establish a complete save-state serialization contract.

---

## 7. Timing and Pacing Boundary

We distinguish between three distinct timing domains:
* **Emulated Timing**: Owned entirely by `gb-core`. Derived exclusively from emulated clock cycle progress. Determines all register, PPU, timer, APU, and interrupt state transitions.
* **Host Pacing**: Owned entirely by `gb-desktop`. Measures real-world time to determine how many emulated cycles should be requested from `gb-core` per host frame. May utilize host clocks, thread sleeps, event loops, or audio-buffer demand, but must not alter the core's deterministic transitions.
* **Test Execution**: Owned by `gb-testkit` orchestration. Requests core execution based on explicit emulated budgets or events. Must remain independent of host computer speed.

*Note: Detailed emulated time and scheduling belong to planned RFC-0003, and deterministic state management belongs to the planned RFC-0009. We do not predetermine their designs.*

---

## 8. Persistence Boundary

We separate emulated persistence rules from host storage mechanisms:
* **`gb-core`** owns:
  * Cartridge controller rules (whether SRAM or RTC exists).
  * The meaning and emulated contents of persistent cartridge state.
  * Validation and application of incoming save bytes or typed state.
* **`gb-desktop`** owns:
  * Selecting host filesystem locations.
  * Reading and writing save files to disk.
  * Ensuring atomic and durable file writing.
  * Translating filesystem failures into user-facing errors.
  * The persistence workflow during application shutdown.
* **`gb-testkit`** may:
  * Provide in-memory storage buffers.
  * Simulate power cycles to verify save persistence and reload rules.
  * Validate controller behaviors without accessing real user disks.

*Note: RFC-0002 does not decide whether a future host save file is raw cartridge data, a container, or another versioned representation. Planned RFC-0006 will propose detailed cartridge and persistence rules but currently has no authority. The core must not silently select or access host filesystem locations.*

---

## 9. Error and Panic Boundary

* **Typed Errors**: Expected invalid external inputs (e.g., corrupt ROM headers, unsupported MBC, invalid cartridge save data) must return typed, platform-neutral `Result::Err` values from the core.
* **OS-Neutral Core Errors**: Core errors must describe emulation-domain failures without reference to OS-specific or GUI error types.
* **Translation**: `gb-desktop` translates core errors into log entries or user-visible messages. `gb-testkit` translates them into diagnostic reports.
* **Panic Prohibitions**: Normal malformed inputs must not cause panics. Panics in `gb-core` are strictly reserved for impossible internal invariant violations.
* **Error Handling**: Consumers must not silently discard core errors to force execution.
* **Encapsulation**: Error types must not expose private, unstable implementation structures.

---

## 10. Diagnostic and Observability Boundary

* **Same-Path Execution**: Core diagnostic facilities (tracing, register snapshots, counters) must observe the same hardware execution path used during normal execution.
* **Read-Only**: Diagnostic facilities must be read-only by default. Test-only mutation backdoors are prohibited unless authorized by a separate Accepted RFC.
* **Deterministic Neutrality**: Enabling or disabling diagnostics must not alter emulated outputs or core states (apart from resource and performance costs).
* **Role Separation**: `gb-testkit` interprets, formats, and validates diagnostic output. `gb-desktop` may display diagnostics, but does not define their hardware meaning.

---

## 11. Public API Evolution

* **Contracts Over Signatures**: This RFC establishes crate boundaries and ownership, not permanent Rust method signatures.
* **Early API Revisions**: The public API of `gb-core` may evolve deliberately during early development, provided changes are coordinated across affected workspace crates, consistent with Accepted RFCs, appropriately tested, and not used to bypass encapsulation or dependency boundaries.
* **Priority**: Correctness and correctness-evidence take precedence over prematurely stabilizing a crate API. Publishing `gb-core` as a standalone library is not an initial project goal.

---

## 12. Explicit Boundary Non-Goals

Proposing boundary roles in RFC-0002 does not decide:
* Detailed component implementation details (e.g. CPU opcode execution details).
* Address bus routing or memory map logic (reserved for the planned RFC-0004).
* The exact cycle scheduler model (reserved for the planned RFC-0003).
* Framebuffer memory layouts.
* Audio sample sample-rates or formats.
* Selection of specific native desktop libraries (e.g., windowing or audio crates).
* Save-file storage formats.
* Save-state serialization structures.
* Debugger wire protocols.
* Diagnostic trace file formats.
* Game Boy Color machine models.
* Link cable and serial networking protocols.
* Public API stability for third-party consumers.

---

## 13. Alternatives considered

* **A. Single crate containing core, desktop, and tests**: While this simplifies early compilation and module wiring, it significantly increases the risk of architectural leakage. Rejected to maintain strict boundary enforcement.
* **B. Core directly owns windows, inputs, audio, and files**: This would simplify application construction but would make headless validation, platform independence, and alternative frontends substantially harder or more tightly coupled. Rejected.
* **C. Frontend owns emulated hardware behavior**: Placing behaviors like video scanline rendering or audio mixing in the frontend appears convenient but divides emulated timing authority and makes determinism harder to validate. Rejected.
* **D. Testkit duplicates emulator components**: Creating simplified CPU or memory components for testing diagnostics is convenient, but risks validating a separate implementation rather than the real core. Rejected.
* **E. Introduce a general shared-utilities crate immediately**: Creating a shared utility crate immediately risks bypasses to the core/host boundaries before actual common needs are proven. Rejected as premature.

---

## 14. Consequences

* **Positive**:
  * The boundary preserves the ability to validate the core headlessly in CI or test runners, and reduces host coupling.
  * Host presentation frameworks can be replaced or updated without affecting emulation correctness.
  * Tests run against the identical emulation code used by the native desktop application.
  * Deterministic test inputs are easier to inject and verify.
  * Future platform work does not require moving hardware behavior.
  * Component ownership remains reviewable.
* **Negative/Neutral**:
  * Data conversions are required at the crate boundaries.
  * Types crossing the boundary must be designed in platform-neutral formats.
  * Frontend convenience features cannot bypass the core's public contracts.
  * Explicit persistence cooperation is required between core-owned emulated semantics and desktop-owned host storage.
  * API refactorings may require coordinated edits across multiple workspace crates.

---

## 15. Validation

Compliance with this RFC is verified by checking that:
* Cargo manifests confirm the permitted dependency direction.
* `gb-core` source files and dependencies contain no integration with windowing, GPU, host audio, file-dialog, controller, OS-specific, or wall-clock libraries.
* `gb-desktop` does not contain Game Boy logic.
* `gb-testkit` does not duplicate Game Boy hardware logic.
* Cartridge and boot data enter the core as memory bytes or data objects rather than host filesystem paths.
* Host keyboard/controller inputs are translated into logical controls before entering `gb-core`.
* Desktop presentation and audio playback consume completed core output structures.
* Core tests exercise `gb-core` through supported public contracts.
* Host CPU scheduling does not determine core test results.
* Persistence boundaries isolate emulated save data from host filesystem operations.
* Diagnostics do not alter normal core execution.
* Code reviews reject reverse or circular crate dependencies.
* *Note: This validation confirms boundary compliance, not Game Boy correctness.*

---

## 16. Future amendments

Future Proposed RFCs may suggest:
* Adding alternative frontends or consumers.
* Creating a shared utility or support crate with defined boundaries.
* Stabilizing the public library API of `gb-core`.
* Proposing controlled diagnostic mutation mechanisms.
* Integrating platform-specific hardware acceleration.
* Supporting Game Boy Color (CGB) or another hardware model.
* Proposing unsafe exceptions in the core.
