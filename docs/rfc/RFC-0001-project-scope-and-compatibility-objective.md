* **RFC**: 0001
* **Title**: Project Scope and Compatibility Objective
* **Status**: Accepted
* **Created**: 2026-07-17
* **Last updated**: 2026-07-17

---

## 1. Summary

This RFC proposes the architectural scope and compatibility objectives for the emulator. The project proposes to build a native desktop emulator, written in Rust, that initially targets the original monochrome Nintendo Game Boy (DMG). The long-term objective is to achieve strong compatibility with legally obtained commercial DMG software using a platform-independent emulation core. We propose preserving deliberate architectural room for potential future Game Boy Color (CGB) support without implementing CGB behavior or introducing speculative abstractions during the DMG phases. This document defines a scope proposal and does not claim any current compatibility or hardware support for the early workspace scaffold.

---

## 2. Context

Emulator projects often expand rapidly across multiple hardware revisions, peripherals, and enhancement features. Attempting to support multiple hardware targets early in a project's lifecycle significantly expands the implementation, validation, and maintenance surface. Target hardware like the Game Boy DMG contains substantial and complex CPU, memory, timer, interrupt, PPU, APU, cartridge, DMA, serial, and input behavior. Focusing strictly on the original DMG first provides a bounded, achievable path toward high-fidelity correctness.

However, an architecture designed under permanently monochrome DMG-only assumptions could make later Game Boy Color (CGB) support unnecessarily disruptive. Therefore, the project needs both a strict DMG implementation boundary and a controlled future CGB extension boundary. We do not claim that DMG emulation is simple, nor do we commit to implementing CGB support.

---

## 3. Decision

We propose the following project boundaries and objectives:

### Project Identity and Technologies
* **Implementation Language**: Game Boy emulation and native application implementation code must be written in Rust. Supporting documentation, scripts (such as PowerShell), configuration files, CI files, manifests, and packaging metadata may use appropriate non-Rust formats.
* **Platform**: Build as a native desktop application. The frontend must not run inside or depend on a web browser, WebView, React, or JavaScript runtimes. No native windowing, GPU, audio, file-dialog, or controller libraries are selected in this RFC.
* **Development Priority**: Correctness, deterministic behavior, testability, and maintainability take priority over user-facing enhancements, UI polish, or premature optimization.

### Target Hardware and Architecture
* **Emulated Hardware**: Original monochrome Nintendo Game Boy (DMG) only.
* **Architecture**: A platform-independent core (`gb-core`) that remains isolated from host operating system APIs, presentation layers (windowing, audio, graphics), and wall-clock schedules.
* **Target Desktop Platform**: Windows desktop is the initial user-facing target for development and packaging (matching the project owner's environment). The `gb-core` crate must remain independent of Windows, and platform-independent Rust contracts should be preferred. Support for Linux and macOS packaging is not an initial deliverable, and this RFC does not promise future support on these platforms.

---

## 4. Detailed rules

### Compatibility and Accuracy Terminology
We distinguish between the following concepts:
* **Strong Compatibility**: A long-term engineering objective defined as:
  * Successful boot and sustained gameplay.
  * Correct CPU-visible behavior.
  * Stable graphics.
  * Responsive input.
  * Functional audio (once the APU phase is implemented).
  * Correct cartridge banking for supported memory-bank controllers (MBCs).
  * Reliable battery-backed saves where applicable.
  * Absence of title-specific hacks.
  * Repeatable results under the project's validation process.
  * *Note: Compatibility is evaluated per title, revision, cartridge type, and tested scenario. A game that "boots" is not considered playable; "playable" does not mean free of defects; and untested software is not considered compatible. Current scaffold status must be reported separately from this long-term goal. Universal compatibility is not promised. Detailed compatibility evidence and reporting rules are planned for the future RFC-0010.*
* **Determinism**: The same initial state, emulated input sequence, and execution budget produce the identical resulting machine state and outputs. Determinism is a strict requirement but does not itself prove hardware accuracy.
* **Behavioral Correctness**: Observed behavior matches documented or validated hardware behavior within the implemented scope.
* **Timing Accuracy**: Must be claimed only for behavior supported by evidence.
* **Cycle Accuracy**: Not an initial project promise. The project must not advertise cycle accuracy without defined criteria and sufficient validation evidence. Subsystems may achieve cycle-level behavior without making the entire emulator cycle-accurate.

### DMG Scope Boundaries
The intended DMG project domain includes:
* The DMG CPU instruction set and interrupt behavior.
* Memory mapping.
* Timers.
* PPU graphics.
* APU audio.
* Joypad input.
* DMA.
* Serial behavior needed for hardware fidelity and diagnostics.
* ROM-only cartridges and commonly required memory-bank controllers (MBCs).
* Battery-backed cartridge RAM.
* Boot behavior.
* Native presentation and host input/output.

### Future CGB Boundary
* **No Speculative Implementation**: CGB is not supported. No CGB fields, speed-switching, palettes, DMA, PPU rules, registers, or fake machine modes may be implemented or claimed during the DMG phases.
* **Architectural Future-Proofing**: The architecture must preserve room for future CGB support without replacing shared foundations. Possible shared foundations (e.g. CPU instruction execution, cartridge frameworks, frontend contracts, scheduler structure, and testing infrastructure) are extension candidates, not guaranteed reuse.
* **Research and Design**: Actual reuse must be confirmed through future CGB research and design, rather than assumed. Future-proofing must not weaken DMG correctness.
* **Project Boundary**: Even with suitable boundaries, future CGB support would remain a substantial design, implementation, and validation project. The project does not commit to implementing CGB. A future CGB machine model requires its own Proposed and explicitly Accepted RFC.

### Enforceable Scope and Claim Rules
* **Status Representation**: Project documents and reports must distinguish target behavior from current implementation. Unsupported hardware and software features must not be represented as supported.
* **Evidence Detail**: Compatibility findings must identify the tested title, revision or ROM identity, cartridge type, and scenario where known.
* **Incremental Development**: Partial development phases may deliver incomplete behavior without changing the long-term objective.
* **No Hacks**: Title-specific checks and fixes remain prohibited by default.
* **Core Integrity**: Frontend convenience features must not move emulated hardware behavior outside `gb-core`.
* **Optimisation Discipline**: Performance optimisation must follow measurement or profiling and preserve validated behavior.
* **Scope Discipline**: Enhancements must not silently broaden the accepted hardware or feature scope.

### Initial Roadmap Non-Goals
The following items are outside the initial DMG compatibility roadmap:
* Game Boy Color support.
* Super Game Boy enhancements.
* Link-cable and multiplayer emulation.
* Networking and netplay.
* Cheats.
* Save states.
* Rewind.
* Fast-forward.
* Debugger UI.
* Memory, tile, and sprite viewer UI.
* Shader-based visual effects.
* Visual filters that alter emulation output.
* Mobile applications.
* Web builds.
* Browser or WebView frontend.
* Automatic ROM downloading.
* Bundled commercial ROMs.
* Bundled proprietary boot ROMs or firmware.
* Unsupported cycle-accuracy claims.
* Title-specific compatibility hacks.
* Premature optimisation.

These items are not necessarily prohibited forever, but they remain outside the initial DMG compatibility roadmap. Adding any of these features later requires deliberate scope review, and any architectural additions require a new Proposed RFC and explicit project-owner acceptance under the RFC lifecycle. (This list does not apply to logging, tracing needed for tests, headless diagnostics, or ordinary development tooling).

### Legal and Data Boundaries
* **Game/Firmware Distribution**: The repository must not distribute commercial game ROMs, proprietary Nintendo boot ROMs/firmware, decryption keys, or other copyrighted data.
* **User Responsibility**: Users are responsible for ensuring they may lawfully use supplied ROMs, boot ROMs, save data, or other copyrighted material.
* **Homebrew & Diagnostics**: Permitted homebrew/diagnostic ROMs can be included in the repository only if their licenses allow redistribution, and their license and source are fully documented.
* **Test Isolation**: Tests requiring externally supplied ROM data must distinguish missing/skipped execution from passing results.
* **Jurisdictional Disclaimer**: Laws governing ROMs and related data vary by jurisdiction. This project documentation does not provide legal advice.

---

## 5. Alternatives considered

* **A. Implement DMG and CGB together from the beginning**: This would broaden the initial scope significantly, expanding the PPU, memory, timing, and validation surface. Rejected to focus resources on achieving DMG correctness first.
* **B. Build DMG with no consideration for future CGB extension**: While this permits simpler short-term assumptions, it increases the risk that otherwise shared CPU, cartridge, scheduling, frontend, or test foundations would require avoidable replacement or restructuring. We do not promise that any specific component will be reusable.
* **C. Use a browser/WebAssembly or WebView frontend**: This offers cross-platform advantages but conflicts with the project's selected native desktop application path. Rejected to ensure a native system binary.
* **D. Target a learning-only emulator without commercial compatibility goals**: This would lower the accuracy and validation burden but does not align with the project's destination. Rejected.
* **E. Promise cycle accuracy from the beginning**: This is an aspirational label that cannot be justified before the timing model and validation evidence are established. Rejected as an initial claim.

---

## 6. Consequences

* **Positive**:
  * Establishes a bounded initial target and clear criteria for rejecting premature feature creep.
  * Subsequent component RFCs can focus exclusively on DMG behavior.
* **Negative/Neutral**:
  * The architecture must maintain minimal, deliberate extension boundaries without speculative CGB implementation.
  * Future CGB support would still require substantial new design, implementation, and validation.
  * Commercial compatibility requires extensive test evidence and iterative hardware investigation.
  * High-priority user features (e.g. save states, debuggers) are deferred.
  * Native desktop direction reduces early frontend portability.
  * Public compatibility descriptions will be more conservative to avoid unsupported claims.

---

## 7. Validation

Compliance with this RFC is verified by checking that:
* Crate and dependency boundaries reflect a platform-independent core and native host consumer (no browser/WebView runtimes are present).
* Project documentation identifies DMG as the only initial target.
* No CGB implementation, CGB fields, or CGB compatibility claims are present.
* Compatibility logs list testing titles per the evidence rules.
* The repository contains no prohibited proprietary ROM or firmware data.
* **Proposed RFC-0001 Authority**: While RFC-0001 is Proposed, later proposals and tasks should identify conflicts during review, but RFC-0001 carries no binding authority. If RFC-0001 becomes Accepted, later RFCs and implementation must remain consistent with it unless an explicitly Accepted replacement RFC supersedes the relevant scope.
* *Note: This validation demonstrates scope compliance, not Game Boy hardware correctness.*

---

## 8. Future amendments

Future Proposed RFCs may suggest amendments to:
* Add support for a new hardware model (such as a Game Boy Color CGB machine model).
* Expand packaging and official support to Linux or macOS.
* Adopt advanced emulator features (such as save states or debuggers).
* Refine compatibility objectives.
* Adopt a defined accuracy classification based on test evidence.
