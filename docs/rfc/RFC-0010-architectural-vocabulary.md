* **RFC**: 0010
* **Title**: Architectural Vocabulary
* **Status**: Accepted
* **Created**: 2026-07-17
* **Last updated**: 2026-07-17

> [!NOTE]
> This RFC is intentionally non-normative. It does not establish new architectural behaviour. Its purpose is to define the terminology used by the accepted RFC series so that future architecture, implementation, and reviews share a common language.

---

## 1. Summary

This RFC standardizes the architectural terminology already established throughout the accepted RFC series. It introduces no new subsystem architecture, timing rules, routing mechanisms, or component interfaces. It exists solely as a vocabulary reference to ensure future RFCs, implementation source files, code reviews, and contributor discussions share a common and precise language. Subsystem-specific RFCs remain the sole authoritative source for all emulated hardware behaviors and logical constraints.

---

## 2. Context

As the emulator project progresses, multiple emulated subsystems (including the CPU, scheduler, memory bus, cartridge controllers, interrupt controller, timer, and Direct Memory Access engine) share common concepts. Consistent terminology prevents ambiguity, clarifies reviews, and guides future RFC drafting. 

Establishing precise definitions for shared concepts—such as authority, ownership, boundaries, progression, and observation—reduces misunderstandings without altering or introducing any emulator behaviors.

---

## 3. Decision

The project formally adopts the architectural vocabulary defined in Section 4. These definitions describe the logical architecture of the emulator rather than the raw physics of Game Boy hardware. If any informal wording in implementation code, discussions, or future documents conflicts with this vocabulary, the accepted RFC terminology and definitions take precedence.

---

## 4. Architectural Vocabulary

### 4.1 Authority
* **Definition**: The exclusive architectural responsibility for defining the behavior and progression of a concern.
* **Purpose**: Ensures that only one subsystem defines a particular aspect of emulation.
* **Examples**:
  * The CPU subsystem has authority over execution and instruction flow.
  * The timer subsystem has authority over timer progression.
  * The DMA subsystem has authority over transfer progression.
* **See Also**: Ownership, Boundary, Requester

### 4.2 Ownership
* **Definition**: The exclusive architectural responsibility for a defined state domain.
* **Purpose**: Prevents concurrent writing conflicts and enforces subsystem boundaries without tying responsibility to physical storage.
* **Examples**:
  * The cartridge component owns external RAM states.
  * The PPU subsystem owns Video RAM (VRAM) and Object Attribute Memory (OAM) states.
* **See Also**: Authority, Component Isolation

### 4.3 Boundary
* **Definition**: The logical separation line between distinct components, subsystems, or domains.
* **Purpose**: Isolates concerns and regulates state and execution flows.
* **Examples**:
  * The logical partition between the emulation core and the host application.
  * The state serialization interface for snapshot operations.
* **See Also**: Component Isolation, Core, Host

### 4.4 Requester
* **Definition**: An architectural participant that initiates routed transactions.
* **Purpose**: Identifies the source of memory transactions for access validation and contention.
* **Examples**:
  * The CPU requesting instruction bytes.
  * The DMA engine requesting writes to OAM.
* **See Also**: Requester Identity, Routed Transaction

### 4.5 Requester Identity
* **Definition**: The unique architectural identifier associated with a requester.
* **Purpose**: Allows memory-mapped devices to enforce access restrictions or contention behaviors.
* **Examples**:
  * Enforcing address restrictions when the requester is the CPU during active PPU rendering.
  * Restricting accesses to WRAM during active DMA cycles.
* **See Also**: Requester, Routed Transaction

### 4.6 Routed Transaction
* **Definition**: A memory read or write transaction directed through the routing layer.
* **Purpose**: Ensures all memory accesses are validated, mapped, and handled according to device ownership.
* **Examples**:
  * CPU writing to a cartridge register address.
  * DMA reading a byte from WRAM.
* **See Also**: Requester, Requester Identity, Device

### 4.7 Device
* **Definition**: A routed architectural component participating in emulated behavior.
* **Purpose**: Identifies a modular participant in routed transactions.
* **Examples**:
  * Address-mapped components such as the cartridge, Timer, PPU, or Work RAM (WRAM).
* **See Also**: Subsystem, Routed Transaction

### 4.8 Subsystem
* **Definition**: A collection of logical components representing a functional hardware module.
* **Purpose**: Organizes emulator logic into modular, testable units.
* **Examples**:
  * The Interrupt Controller subsystem.
  * The CPU subsystem.
* **See Also**: Device, Component Isolation

### 4.9 Lifecycle
* **Definition**: The architectural progression of a component or system through defined states.
* **Purpose**: Regulates state transitions throughout emulated progression.
* **Examples**:
  * Progression of a DMA transfer from idle to active, or a system transitioning through power cycles.
* **See Also**: Reset, Transfer Lifecycle

### 4.10 State
* **Definition**: The complete architectural condition of a subsystem or the emulated machine at a particular point on the canonical timeline.
* **Purpose**: Captures the exact emulated configuration to guarantee determinism.
* **Examples**:
  * Active register configurations and internal memory states.
* **See Also**: Emulated State, Progression, Observation

### 4.11 Progression
* **Definition**: The architectural evolution of emulated state caused by advancement of the canonical timeline.
* **Purpose**: Drives state updates independently of external inspection.
* **Examples**:
  * A clock divider incrementing or a rendering pipeline advancing.
* **See Also**: Observation, Canonical Timeline

### 4.12 Observation
* **Definition**: The non-mutative inspection of emulated state.
* **Purpose**: Allows external tools to read values without triggering hardware side effects.
* **Examples**:
  * A debugger reading CPU registers, or a test kit checking VRAM contents.
* **See Also**: Progression, Diagnostic Observation

### 4.13 Canonical Timeline
* **Definition**: The authoritative monotonic coordinate system of emulated time ticks.
* **Purpose**: Provides a single synchronization reference for all emulated components.
* **Examples**:
  * Scheduling timer interrupts, or synchronizing PPU modes.
* **See Also**: Scheduler, Scheduler Coordination

### 4.14 Scheduler
* **Definition**: The coordinator of canonical timeline progression.
* **Purpose**: Coordinates device execution steps to guarantee deterministic interleaving without directly executing or stepping the subsystem logic.
* **Examples**:
  * Coordinating the progression of the CPU, timer, and PPU.
* **See Also**: Canonical Timeline, Scheduler Coordination

### 4.15 Scheduler Coordination
* **Definition**: The interaction point where subsystems coordinate progression, coordinate visibility, and coordinate interaction along the canonical timeline.
* **Purpose**: Resolves concurrent resource contention and preserves visibility between components.
* **Examples**:
  * Coordinating progression of CPU instruction boundaries and timer events.
* **See Also**: Scheduler, Canonical Timeline

### 4.16 Determinism
* **Definition**: The invariant property where equivalent initial state and input ticks produce identical states.
* **Purpose**: Guarantees identical emulation outcomes across different host platforms.
* **Examples**:
  * A test ROM run producing identical frame buffer pixels on Windows, macOS, and Linux.
* **See Also**: Deterministic Resolution

### 4.17 Deterministic Resolution
* **Definition**: The consistent architectural outcomes derived from validated hardware behavior when resolving invalid, unmapped, or concurrent actions.
* **Purpose**: Prevents undefined behavior or divergence in the core.
* **Examples**:
  * Resolving conflicting access requests or unmapped routing transactions to defined fallback conditions.
* **See Also**: Determinism, Validated Hardware Behaviour

### 4.18 Validated Hardware Behaviour
* **Definition**: Behavior matching empirical evidence gathered from physical Game Boy hardware.
* **Purpose**: Serves as the ultimate specification for correct emulator outcomes.
* **Examples**:
  * Opcode instruction timings, register bit layouts, and MBC banking configurations.
* **See Also**: Determinism, Deterministic Resolution

### 4.19 Core
* **Definition**: The platform-independent emulation logic.
* **Purpose**: Enforces Game Boy timing, state transitions, and memory isolation.
* **Examples**:
  * `gb-core` containing CPU execution, PPU rendering, and memory routing.
* **See Also**: Host, Boundary

### 4.20 Host
* **Definition**: The platform-dependent application environment.
* **Purpose**: Manages file persistence, native windowing, audio presentation, and physical user input collection.
* **Examples**:
  * `gb-desktop` handling file save paths and mapping physical keyboard keys.
* **See Also**: Core, Boundary

### 4.21 Emulated State
* **Definition**: The logical representation of emulated hardware registers and memory spaces inside the core.
* **Purpose**: Distinguishes active emulated configurations from host configuration variables.
* **Examples**:
  * Live registers, cartridge RAM states, and CPU status flags.
* **See Also**: State, Core

### 4.22 Execution
* **Definition**: The architectural process through which the CPU progresses instruction execution.
* **Purpose**: Defines active machine logic progress.
* **Examples**:
  * The architectural progression of instructions and logical flow.
* **See Also**: Execution Eligibility

### 4.23 Execution Eligibility
* **Definition**: The CPU's readiness to execute instructions.
* **Purpose**: Determines whether the CPU progresses execution or remains in a low-power mode.
* **Examples**:
  * CPU entering HALT or STOP mode, or waking up due to a pending interrupt.
* **See Also**: Execution, Bus Access Restriction

### 4.24 Bus Access Restriction
* **Definition**: The routing layer's blocking or modification of memory transactions.
* **Purpose**: Enforces access permissions during bus contention or device conflicts.
* **Examples**:
  * Blocking CPU writes to OAM while DMA is active.
* **See Also**: Bus Contention, Routed Transaction

### 4.25 Interrupt Request
* **Definition**: The action where a peripheral requests CPU attention through the interrupt controller boundary.
* **Purpose**: Records an interrupt request through the interrupt controller boundary.
* **Examples**:
  * A timer overflow signaling the interrupt controller to record a pending request.
* **See Also**: Interrupt Recognition, Interrupt Acceptance, Interrupt Servicing

### 4.26 Interrupt Recognition
* **Definition**: The CPU checking the interrupt controller boundary for pending enabled requests.
* **Purpose**: Determines if any pending enabled interrupts are eligible for acceptance.
* **Examples**:
  * CPU checking controller state at instruction fetch boundaries.
* **See Also**: Interrupt Request, Interrupt Acceptance, Interrupt Servicing

### 4.27 Interrupt Acceptance
* **Definition**: The CPU acknowledging an eligible request from the interrupt controller.
* **Purpose**: Triggers CPU state transitions (such as waking from low-power modes).
* **Examples**:
  * CPU waking from HALT mode due to a pending request recognized at the controller boundary.
* **See Also**: Interrupt Request, Interrupt Recognition, Interrupt Servicing

### 4.28 Interrupt Servicing
* **Definition**: The CPU executing the vector routine for an accepted interrupt.
* **Purpose**: Branching execution to the vector handler.
* **Examples**:
  * CPU jumping to the V-Blank vector address and disabling the Interrupt Master Enable flag.
* **See Also**: Interrupt Request, Interrupt Recognition, Interrupt Acceptance

### 4.29 Transfer Lifecycle
* **Definition**: The architectural progression of a transfer through defined transfer states.
* **Purpose**: Governs transfer states under subsystem-defined progression.
* **Examples**:
  * DMA transitioning between defined transfer states.
* **See Also**: Lifecycle, Deterministic Resolution

### 4.30 Diagnostic Observation
* **Definition**: Observation that produces no architectural side effects.
* **Purpose**: Inspects emulated state safely during debugging or validation.
* **Examples**:
  * Test kit verifying frame pixels, debugger inspecting internal timer.
* **See Also**: Observation, Diagnostic Boundary

### 4.31 Reset
* **Definition**: The lifecycle transition to the architecturally defined initial state.
* **Purpose**: Guarantees a predictable starting state for emulation.
* **Examples**:
  * Restoring CPU execution registers and timer configurations to boot values.
* **See Also**: Lifecycle, Emulated State

### 4.32 Component Isolation
* **Definition**: The architectural separation of subsystems to prevent direct coupling.
* **Purpose**: Ensures modularity, testability, and clear boundary enforcement.
* **Examples**:
  * Cartridge component not directly referencing CPU execution state.
* **See Also**: Boundary, Subsystem

---

## 5. Vocabulary Principles

The vocabulary is governed by several core principles derived from the accepted RFC series:
* **Architecture describes responsibilities rather than implementations**: This vocabulary defines who is responsible for behavior, not how behavior is implemented. It establishes logical ownership and authority boundaries without prescribing programming language structures or memory layout designs.
* **Implementation Independence**: Architectural definitions describe concepts that remain valid regardless of implementation language, internal organisation, scheduling strategy, memory layout, or future refactoring.
* **Authority does not imply physical storage**: A subsystem can have authority over a behavior without physically holding the backing buffers, provided all accesses route through its authority.
* **Ownership is architectural rather than implementation-specific**: Ownership boundaries are enforced at the logical interface level (e.g. routing) rather than requiring specific programming language constraints (like pointer encapsulation).
* **Observation never implies progression**: Observing state must never advance the emulated timeline, update clock dividers, clear interrupt requests, or cause side effects.
* **Requesters do not bypass routing**: No emulated component may index another component's storage directly; all hardware transactions must flow through the bus routing layer.
* **Scheduler coordination is not subsystem ownership**: The scheduler coordinates timing but does not own or mutate the internal register configurations of the scheduled components.
* **Host behaviour is never authoritative for emulated behaviour**: Emulated logic must remain independent of host scheduling, Wall-clock time, filesystems, and events.
* **Equivalent architectural inputs must produce equivalent architectural outputs**: Core evolution must remain deterministic given the same inputs and starting configuration.

---

## 6. Relationship to Existing RFCs

This RFC complements and clarifies the architectural terms used in:
* **RFC-0003**: Emulated Time and Scheduling
* **RFC-0004**: Memory Bus and Device Ownership
* **RFC-0005**: CPU Execution Model and Scheduler Interaction
* **RFC-0007**: Interrupt Controller Architecture
* **RFC-0008**: Timer Architecture
* **RFC-0009**: DMA Architecture

It does not override, replace, or modify any behavioral rules, timing cycles, routing tables, or ownership boundaries established by those RFCs.

---

## 7. Consequences

* **Positive**:
  * Establishes a shared, consistent vocabulary for implementation work, review passes, and developer onboarding.
  * Prevents ambiguity during architecture planning and code reviews.
  * Reduces risk of semantic drift across different component implementations.
* **Neutral**:
  * No behavioral changes are introduced to the emulator core.
  * Zero runtime performance or implementation-language impact.

---

## 8. Validation

Compliance with this RFC is verified by checking that:
* The core compiles successfully and passes all workspace checks.
* Verification is performed to ensure:
  * Terminology defined herein matches the usage and authority hierarchy of RFC-0001 through RFC-0009.
  * No subsystem behavior, memory map routing, or interrupt timing is redefined or modified.
  * No programming-language-specific details, traits, or code structures are prescribed.

---

## 9. Future amendments

Future Proposed RFCs may:
* Define additional architectural terms.
* Refine definitions for greater clarity or consistency.
* Link to specific vocabulary entries.

Any substantive change to defined vocabulary meanings requires a new Proposed RFC and project-owner approval.
