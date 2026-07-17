* **RFC**: 0008
* **Title**: Timer Architecture
* **Status**: Accepted
* **Created**: 2026-07-17
* **Last updated**: 2026-07-17

---

## 1. Summary

This RFC defines the architectural model for the Game Boy timer subsystem. The proposal establishes:
* The timer subsystem as the authoritative owner of all timer-specific registers (such as the Divider register, Timer counter, Timer modulo, and Timer control) and internal progression state.
* The separation between hardware progression (driven by timeline advancement under RFC-0003) and hardware observation (routed transactions under RFC-0004).
* The CPU and scheduler interaction boundaries, ensuring that CPU execution and timer progression remain separate architectural concerns.
* Integration with the interrupt lifecycle defined by RFC-0007 for timer overflow events.
* Specific validation rules, lifecycle behaviors, and determinism requirements for the timer component.
* Side-effect-free diagnostic observation of timer registers and state.

This RFC remains implementation-neutral and does not prescribe specific programming language structures, APIs, scheduler algorithms, register layouts, bit manipulation routines, or detailed clock-frequency timing.

---

## 2. Context

In the Game Boy DMG architecture, the timer peripheral provides software with configurable time-tracking and periodic interrupt capabilities. The timer subsystem updates its registers (specifically the Divider register, Timer counter, Timer modulo, and Timer control registers) concurrently with CPU execution and other hardware components.

If the CPU directly owns timer registers, or if the global scheduler independently manages the internal progress of the timer, the architecture violates component boundaries and hurts determinism. Additionally, the timer interacts with the system-wide interrupt controller upon counter overflows, which must be modeled through clean, asynchronous interfaces rather than direct method calls or IME mutation.

To ensure correct, modular, and deterministic timing:
* The timer subsystem must authoritatively own all of its emulated state and register logic.
* Timer progression must be driven strictly by the canonical emulated timeline.
* Hardware observation (reads/writes) must be cleanly decoupled from hardware progression (time advancement).
* Interaction with the CPU and interrupt controller must cross defined core boundaries.

---

## 3. Decision

We propose establishing the timer subsystem as the sole authority over timer hardware state and register interpretation. The timer is integrated as a routed device under RFC-0004 and progresses on the monotonic timeline of RFC-0003. Peripherals trigger interrupt requests via the controller defined in RFC-0007, and diagnostic inspection remains strictly side-effect-free.

---

## 4. Detailed rules

### 4.1 Timer Subsystem Authority
* **Authority Boundary**: The timer subsystem authoritatively owns all timer-specific hardware state. This includes:
  * The Divider register (DIV) state.
  * The Timer counter (TIMA) state.
  * The Timer modulo (TMA) state.
  * The Timer control (TAC) state.
  * Internal clock counters and state machine progression required by validated hardware.
* **Prohibitions**: The timer subsystem **must not** own, manage, or modify:
  * CPU registers, execution control, or the CPU-owned Interrupt Master Enable (IME) flag.
  * Shared interrupt request (IF) or interrupt enable (IE) register states.
  * Cartridge banking, CPU bus routing, or DMA execution.
  * PPU rendering, APU wave synthesis, or host-specific pacing.
  * Frontend presentation states or host timers.

### 4.2 Hardware Progression vs. Observation
The architecture separates the timer's internal state updates from external observation:
* **Hardware Progression**: The timer progresses solely because canonical emulated time advances on the monotonic timeline of RFC-0003. Progression is independent of CPU register transactions.
* **Hardware Observation**: Requesters inspect or write to the timer's registers through routed memory accesses. Observing the state (reading a register) does not advance the timer's internal counters or timeline.
* **Determinism**: Progression must follow deterministic rules, ensuring that equivalent elapsed ticks on the timeline produce equivalent clock updates.

### 4.3 Timer Register Ownership
* **Register Interpretation**: The timer subsystem is the sole authoritative interpreter of its routed registers.
* **Access Control**:
  * Routed reads expose the timer's current state at the requested emulated tick.
  * Routed writes modify the timer's state according to validated hardware behavior.
  * Direct mutation of timer registers outside of routed transactions is prohibited.
  * Diagnostic observation remains strictly non-mutative.

### 4.4 CPU and Scheduler Interaction
* **CPU Interaction**: The CPU accesses timer registers strictly through the routing layer of RFC-0004. The CPU does not advance timer hardware merely by executing instructions, nor does it directly manipulate the internal clock dividers.
* **Scheduler Integration**:
  * The timer progresses along the canonical timeline of RFC-0003.
  * The scheduler coordinates when the timer progresses, ensuring its state updates are ordered deterministically relative to CPU and other device executions.
  * The scheduler preserves timer visibility at all observation points. The timer does not maintain an independent clock or advance its own timeline.

### 4.5 Interrupt Controller Integration
* **Request Generation**: When a timer overflow or validated timer event occurs, the timer requests an interrupt through the controller boundary using the lifecycle defined in RFC-0007.
* **Lifecycle Boundary**:
  * The timer requests an interrupt through the interrupt-controller boundary. The interrupt controller records and owns the shared pending interrupt state; the timer never owns the Interrupt Flag (IF) or interrupt enable state.
  * The timer never services interrupts, never mutates the CPU IME flag, and never directly invokes CPU interrupt handlers.

### 4.6 Reset and Lifecycle Behaviour
* **Reset**: A system reset (power-on, CPU reset, or diagnostic reset) establishes a deterministic initial state for the timer registers and internal dividers.
* **State Preservation**: Core reset operations must not alter the ownership boundaries of the timer subsystem.
* **Host Isolation**: Host window focus, pause events, or frontend lifecycle changes must not mutate the emulated timer state.

### 4.7 Diagnostics and Inspection
* **Side-Effect-Free Observation**: Diagnostic observation of the timer's registers or internal states must not trigger state transitions, advance internal counters, reset dividers, or request interrupts.
* **Mutation**: Debugger mutation of timer registers remains outside the scope of this RFC.

### 4.8 Determinism
* Given equivalent initial timer state, routed transactions, scheduler ordering, timeline ticks, requester identity, and external inputs, the timer must produce equivalent emulated behavior.
* Host scheduling, rendering performance, thread execution speed, and debugger refresh frequency must not influence timer state transitions.

### 4.9 Unsupported and Invalid Interactions
* **Invalid Writes**: Writes to unsupported TAC configurations or illegal states must resolve deterministically according to validated hardware evidence where available. Write transactions not defined by accepted hardware evidence must resolve explicitly and deterministically, preserving ownership boundaries.
* **Invalid Observations**: Reading unmapped registers or observing undefined timer states must resolve deterministically according to validated hardware evidence where available. Observations not defined by accepted hardware evidence must resolve explicitly and deterministically.
* **Impossible Transitions**: Impossible clock state transitions must not silently succeed or cause undefined core behavior, and must resolve deterministically.

---

## 5. Alternatives considered

* **Option A: CPU-Driven Timer Updates**
  * *Description*: The CPU increments the timer registers directly at the end of each instruction based on the instruction's cycle count.
  * *Why Rejected*: This violates component isolation, couples the timer tightly to CPU instruction timing, and makes it impossible for other bus-mastering units (like the DMA) or the scheduler to observe timer changes at sub-instruction resolution.
* **Option B: Scheduler-Managed Clock Dividers**
  * *Description*: The scheduler directly updates the DIV and TIMA registers and passes them to the bus router.
  * *Why Rejected*: This splits timer logic across the scheduler and the bus router, violating the timer subsystem's authority over its own state and making isolated timer testing impossible.
* **Option C: Host-Clock-Synchronized Timer**
  * *Description*: The emulated timer uses host system clock callbacks to advance itself.
  * *Why Rejected*: This completely breaks core execution determinism, as host thread scheduling and OS latency would directly alter emulated results.

---

## 6. Consequences

* **Positive**:
  * Decouples timer registers and clock dividers from CPU execution.
  * Integrates with the timeline of RFC-0003 and the routing layer of RFC-0004.
  * Standardizes timer overflow requests using the interrupt lifecycle of RFC-0007.
  * Guarantees side-effect-free diagnostic observation.
* **Negative/Neutral**:
  * Requires the scheduler and timer component to coordinate tick progression boundaries.
  * Address resolution must route register transactions dynamically, adding a logical translation step.

---

## 7. Validation

Compliance with this RFC is verified by checking that:
* The core compiles successfully and passes all workspace checks.
* Verification is performed to ensure:
  * Timer register state and internal dividers are owned authoritatively by the timer subsystem.
  * All accesses to timer registers route through RFC-0004.
  * Timer progression is driven by canonical timeline ticks and is separate from CPU step execution.
  * Timer overflow events request interrupts through the RFC-0007 controller boundary.
  * Diagnostic observation does not modify timer registers or reset clock dividers.
  * Invalid register accesses or TAC states resolve deterministically according to validated hardware evidence.
  * No programming-language-specific details, traits, or bitwise algorithms are prescribed.

---

## 8. Future amendments

Future Proposed RFCs may suggest:
* Precise divider increment rules and clock frequency specifications.
* Exact TIMA increment frequencies and overflow latencies.
* Timer edge-detection rules and TAC bit layouts.
* Obscure hardware quirks (such as timer write-stall behavior or interrupt delay edge cases).

Any substantive change to timer execution or boundary definitions requires a new Proposed RFC and project-owner approval.
