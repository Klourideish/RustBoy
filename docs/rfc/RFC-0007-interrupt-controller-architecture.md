* **RFC**: 0007
* **Title**: Interrupt Controller Architecture
* **Status**: Accepted
* **Created**: 2026-07-17
* **Last updated**: 2026-07-17

---

## 1. Summary

This RFC defines the architectural model for interrupt request states, interrupt register ownership, source interaction, and CPU-facing interrupt coordination in the Game Boy emulator. The proposal establishes:
* The interrupt controller as the authoritative owner of the shared pending interrupt request state and interrupt enable state.
* Direct integration with the four-phase interrupt lifecycle established by RFC-0005 (request, recognition, acceptance, and servicing).
* The separation of concerns between pending requests, interrupt enable flags, the CPU-owned Interrupt Master Enable (IME) flag, and execution eligibility.
* Memory access integration, requiring all hardware-visible transactions to route through the authoritative routing model of RFC-0004.
* Subsystem-independent interrupt source interfaces that allow peripherals (timer, PPU, serial, joypad) to trigger persistent request states without directly calling CPU handlers.
* Priority and ordering mechanisms to resolve simultaneous pending requests deterministically.
* The boundary between normal emulated transactions (occurring on the timeline of RFC-0003) and diagnostic/inspection accesses (which must remain strictly side-effect-free).

This RFC remains implementation-neutral and does not prescribe specific programming language structures, traits, generic layouts, bit-manipulation routines, or CPU vector-servicing instruction implementations.

---

## 2. Context

In the Game Boy DMG architecture, hardware components (such as the timer, PPU, serial interface, and joypad controller) run concurrently with CPU execution. These peripherals generate asynchronous events that require CPU attention, coordinated via interrupts.

If each peripheral directly calls CPU interrupt handlers or mutates CPU registers, the system's crate and component boundaries are breached. This makes it impossible to unit-test peripherals or the CPU in isolation, hurts execution determinism, and complicates CPU state tracking.

Furthermore, interrupt behavior is governed by three distinct states:
* **Interrupt Flag (IF)**: A shared register tracking pending interrupt requests from all sources.
* **Interrupt Enable (IE)**: A shared register masking which pending interrupts are eligible to alert the CPU.
* **Interrupt Master Enable (IME)**: A private CPU flag that globally enables or disables interrupt servicing.

To maintain timing determinism, modular design, and robust testing boundaries:
* A logical interrupt controller must own the shared pending request and enable states.
* Peripherals must trigger requests through a clean boundary rather than directly calling handlers or mutating private CPU flags.
* The CPU must observe eligibility from the controller on defined execution boundaries.
* Diagnostic tools must observe interrupt registers without triggering side effects.

---

## 3. Decision

We propose establishing a central logical interrupt controller as the sole authority over shared pending request and enable register states. The controller integrates with the lifecycle of RFC-0005, routes register transactions under RFC-0004, and synchronizes requests to the timeline of RFC-0003. CPU eligibility is determined observationally at instruction boundaries, and simultaneous requests resolve through deterministic priority ordering.

---

## 4. Detailed rules

### 4.1 Interrupt Controller Authority
* **Authority Boundary**: The interrupt controller authoritatively owns the shared pending request state, enable state, and priority ordering logic.
* **Prohibitions**: The interrupt controller **must not** own, manage, or modify:
  * CPU general registers, PC, SP, or execution states.
  * CPU-owned Interrupt Master Enable (IME) flag.
  * Global scheduling, timeline tick advancement, or peripheral execution cycles (such as PPU mode clocks or timer increments).
  * Host input polling or frontend presentation logic.

### 4.2 Interrupt Lifecycle Integration
The controller integrates directly with the lifecycle phases established by RFC-0005:
1. **Interrupt Request**: Source devices trigger requests according to their own timing rules. The request crosses the interrupt controller boundary, setting the pending state.
2. **Interrupt Recognition**: The CPU observes the controller's request and enable state at eligible execution boundaries (e.g. instruction fetch points).
3. **Interrupt Acceptance**: The CPU accepts the interrupt if the CPU-owned IME flag is enabled (unless HALT wake rules bypass IME). The CPU transitions its execution state.
4. **Interrupt Servicing**: The CPU enters vector servicing (pushing PC, disabling IME).
* **Boundaries**: Peripherals own the trigger conditions; the controller tracks pending requests and enables; the CPU owns recognition, acceptance, and servicing. The controller does not execute vectors or mutate CPU state directly.

### 4.3 Interrupt Request and Enable Semantics
* **Persistent State**: An interrupt request is modeled as a persistent register state inside the controller, not a transient callback or thread signal.
* **Latch Behavior**: Once set, a request remains pending until explicitly cleared according to validated hardware behavior.
* **Multiple Requests**: Repeated requests from a source while its flag is already pending must resolve deterministically (e.g., remaining pending without corrupting or duplicating state).
* **Enable Separation**: The interrupt enable state is distinct from pending request flags, CPU IME, and CPU HALT/STOP states. Eligibility for CPU acceptance requires:
  * A pending request flag is active.
  * The corresponding enable flag is active.
  * CPU IME is active (unless HALT wake rules bypass IME).
  * CPU execution eligibility rules from RFC-0005 are met.
* These concepts must remain architecturally distinct and must not be collapsed into a single boolean state.

### 4.4 Interrupt Sources
* **Modular Sources**: Components (timer, PPU, serial, joypad) act as independent interrupt sources.
* **Source Scope**: Each source owns the specific hardware condition (e.g. counter overflow, mode match) that triggers the request. The source does not own the shared register state, cannot mutate CPU IME, and cannot force direct vector entry.
* *Note: The specific register bits, trigger conditions, and register indexes are deferred to subsystem specifications.*

### 4.5 CPU-Facing Interrupt Query and Priority
* **Observational Query**: The CPU queries the interrupt controller at eligible execution boundaries to determine if an enabled interrupt is pending.
* **Non-Mutative Recognition**: The recognition check is strictly observational and must not clear the pending request unless validated hardware evidence couples it.
* **Deterministic Priority**: If multiple enabled interrupts are pending simultaneously, the controller exposes them in a deterministic order based on hardware priority. Lower-priority interrupts remain pending until cleared.
* *Note: Concrete bit positions, vector addresses, and priority lists are deferred.*

### 4.6 Request Clearing and Acknowledgement
* **Explicit Distinction**: A source condition ending, request flag clearing, CPU acceptance, and CPU vector execution are distinct events.
* **Clear Behavior**: The clearing of a pending request flag must follow validated hardware evidence (e.g., some flags are cleared automatically on CPU vector entry, while others are cleared by routed register writes or source conditions).
* **No Implicit Clearing**: It must not be assumed that reading registers or accepting interrupts automatically clears all pending flags.

### 4.7 Routed Register Access and Requester Identity
* **Mandatory Routing**: The CPU and external diagnostics access interrupt registers through the authoritative routing layer of RFC-0004.
* **No Direct Mutation**: Requesters must not directly mutate the controller's internal state. Writes are processed by the controller to update flags according to hardware rules.
* **Requester Identity**: Hardware-visible register transactions use the requester identity. Sources use an explicit core interface rather than impersonating CPU register writes.

### 4.8 Timeline and Scheduler Integration
* **Timeline Integration**: Interrupt requests and register updates occur at emulated access points on the canonical monotonic timeline of RFC-0003.
* **Scheduler Ordering**: State changes are ordered relative to CPU step intervals. The scheduler must preserve deterministic request visibility at CPU recognition boundaries.
* **Clock Authority**: The controller does not advance the global timeline or maintain an independent clock.

### 4.9 HALT and STOP Interaction
* **Wake Eligibility**: Pending enabled requests influence CPU wake and execution eligibility as defined in RFC-0005.
* **Exposition**: The controller exposes the request state; the CPU owns the transition out of HALT or STOP. The controller does not directly resume CPU execution.
* *Note: Specific HALT/STOP wake timing and IME edge cases remain deferred.*

### 4.10 Reset, Diagnostics, and Lifecycle
* **Side-Effect-Free Observation**: Diagnostic observation must not alter pending flags, update enable masks, acknowledge, or accept interrupts.
* **Reset**: Core reset establishes deterministic default states for both the interrupt request and enable registers. Reset does not discard persistent cartridge states.
* **Host Portability**: Host window focus, thread delays, or UI events must not mutate interrupt states.

### 4.11 Determinism
* Given equivalent initial state, source requests, routed transactions, CPU eligibility parameters, and scheduler ticks, the interrupt controller must evolve identically.
* Host scheduling, file performance, thread pacing, and callback delays must not affect results.

---

## 5. Alternatives considered

* **Option A: Monolithic CPU-owned Interrupts**
  * *Description*: The CPU directly stores the IF and IE registers, and peripherals call CPU methods to set bits.
  * *Why Rejected*: This violates component boundaries, couples peripherals directly to the CPU, and makes headless testing of peripherals or the interrupt controller in isolation impossible.
* **Option B: Transient Event Callback Bus**
  * *Description*: Peripherals publish transient event objects to a callback bus, which invokes the CPU handler immediately.
  * *Why Rejected*: This does not model the persistent register state (IF/IE) of the Game Boy hardware, making it impossible to emulate games that check pending flags without enabling interrupts.
* **Option C: Direct Memory Access mapping**
  * *Description*: The bus router writes to a shared memory block for IF/IE, and the CPU indexes it directly.
  * *Why Rejected*: This bypasses the controller's routing ownership and prevents representing register write side effects or requester-based access limits.

---

## 6. Consequences

* **Positive**:
  * Centralized, modular management of interrupt request and enable states.
  * Peripherals can trigger requests through a clean interface without coupling to the CPU.
  * Safe diagnostic observation without debugger-induced side-effects.
  * Integrates with the timeline of RFC-0003 and the routing boundary of RFC-0004.
* **Negative/Neutral**:
  * Requires explicit coordination between the scheduler, CPU execution boundaries, and peripheral requests.
  * Interrupt checks must occur at every CPU instruction boundary, requiring efficient query design in the implementation.

---

## 7. Validation

Compliance with this RFC is verified by checking that:
* The core compiles successfully and passes all workspace checks.
* Verification is performed to ensure:
  * Interrupt register state is owned authoritatively by the interrupt controller component.
  * All accesses to interrupt registers route through RFC-0004.
  * A source request sets the pending flag without directly invoking handlers.
  * CPU query recognition is observational and does not mutate state.
  * Simultaneous requests resolve in a deterministic order based on priority.
  * Diagnostic observation does not alter pending flags or clear state.
  * No programming-language-specific traits, structs, or bitwise algorithms are prescribed.

---

## 8. Future amendments

Future Proposed RFCs may suggest:
* Concrete register addresses (such as `$FFFF` and `$FF0F`) and bit layout definitions.
* Detailed vector addresses and instruction execution timelines.
* Specific HALT and STOP wake timing.
* Specific delayed EI/DI behaviors and RETI execution cycles.

Any substantive change to interrupt execution or controller boundaries requires a new Proposed RFC and project-owner approval.
