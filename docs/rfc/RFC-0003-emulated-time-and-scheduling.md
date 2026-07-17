* **RFC**: 0003
* **Title**: Emulated Time and Scheduling
* **Status**: Proposed
* **Created**: 2026-07-17
* **Last updated**: 2026-07-17

---

## 1. Summary

This RFC proposes the emulated-time and scheduling contract for the Game Boy emulator. The proposal establishes:
* A single, deterministic, monotonically advancing emulated timeline owned by `gb-core`.
* The **DMG tick** as the canonical emulated scheduling unit.
* Key timing relationships: within the DMG scope, 1 DMG tick equals 1 CPU T-cycle and 1 PPU dot, while 1 CPU M-cycle equals exactly 4 DMG ticks.
* The requirement to support sub-instruction execution timing and interleaving where hardware evidence requires it.
* A strict separation between emulated timing (driven by emulated clock progress) and host pacing (driven by presentation and host APIs).
* Rules prohibiting the scheduler from skipping or reordering emulated hardware transitions to match host performance.
* An evidence hierarchy for timing-related architectural and component design decisions.

This RFC defines emulated timing semantics and component progression boundaries. It does not select a concrete scheduler data structure or claim whole-emulator cycle accuracy. The repository currently contains only an initial workspace scaffold and does not yet implement this timeline.

---

## 2. Context

Game Boy components (CPU, memory, timers, PPU, APU, DMA) progress concurrently on real hardware. Observed behavior and correct software execution often depend on when reads, writes, register changes, interrupt requests, or DMA memory accesses occur relative to one another. Merely recording an instruction's total duration is insufficient if its internal memory accesses occur at incorrect points in time, causing devices to observe state belonging to the future or past of an operation.

Additionally, host displays (refresh rates), audio device callbacks, OS threads, and CPU execution speeds are completely unrelated to Game Boy hardware time. Using ambiguous terms like "cycle" (which can refer to T-cycles, M-cycles, PPU dots, or host durations) causes code multiplication errors and incorrect component scheduling. 

Therefore, a shared, platform-independent semantic timeline is required before later RFCs define CPU instruction execution, memory bus routing, and peripheral timing contracts. We do not claim that every commercial game requires T-cycle-level behavior, nor that instruction-granularity implementations cannot run software.

---

## 3. Decision

We propose establishing a single monotonic emulated timeline based on the DMG tick. The scheduling model coordinates components based on emulated progress and isolates host presentation pacing from emulated timing.

---

## 4. Detailed rules

### Timing Terminology
To avoid ambiguity, code, tests, and documentation must not use the unqualified term "cycle" where its precise timing unit matters. We define:
* **DMG tick**: The canonical unit of emulated machine timeline progress. Within the DMG scope, it is equivalent to one CPU T-cycle and one PPU dot. It represents a scheduling unit and does not imply that every hardware component performs a state transition on every tick.
* **CPU T-cycle**: One CPU clock period in the DMG timing domain. Equivalent to one DMG tick.
* **CPU M-cycle**: A CPU machine cycle. Exactly 4 CPU T-cycles (4 DMG ticks).
* **PPU dot**: The fundamental dot period of the Picture Processing Unit. Equivalent to one DMG tick. It does not imply that one pixel is completed on every dot.
* **Host time**: Real-world time measured by the OS or desktop frontend. Not part of emulated state.
* **Host frame**: One host monitor display refresh. Unrelated to Game Boy frame rates.
* **Audio sample**: A synthesized output sample produced at a target sample rate.

Acceptable explicit timing names in the codebase include `dmg_ticks`, `cpu_t_cycles`, `cpu_m_cycles`, `ppu_dots`, `host_elapsed`, and `audio_samples`. These serve as terminology examples and do not predetermine Rust API type names. We do not require wrapping these units in distinct Rust structs.

### Future CGB Timing Boundary
* **DMG-Only Focus**: This RFC defines clock relationships solely for the DMG scope.
* **No CGB Timing Logic**: No CGB double-speed, half-dot mechanisms, alternate clock ratios, or timing branches may be introduced.
* **Future CGB RFC**: Extending timing models to support Game Boy Color (CGB) requires a separate Proposed and Accepted RFC. That future RFC will define whether to extend or replace the tick representation. Speculative CGB timing structures must not weaken DMG correctness.

### Monotonic Authoritative Timeline
* **Monotonicity**: Emulated time advances only monotonically. Normal execution cannot move the timeline backwards.
* **Epoch Reset**: A reset command establishes a new machine epoch rather than subtracting elapsed ticks. Loading a cartridge resets the machine state through a lifecycle operation.
* **Pacing Independence**: Pausing or resuming host execution does not affect the core's internal tick count. Speed differences on the host change execution throughput, not the emulated outcomes.
* **Host Clocks**: No component in `gb-core` may consult host system clocks to advance itself. Hardware registers and component counters wrap according to their own rules, but the machine timeline advances monotonically.
* **No Hidden Time**: Emulated time advances only through explicit authoritative core execution. Components must not independently advance machine time, and no component may implicitly consume emulated time outside the execution contract. Helper functions and internal implementation structures must not create additional hidden progression of the authoritative timeline.
* **Platform Determinism Objective**: The architectural goal of the project is that given:
  * An identical ROM;
  * An identical initial machine state;
  * An identical emulated input sequence;
  * An identical sequence of execution requests;
  the authoritative emulated state must evolve identically regardless of the host operating system, host CPU architecture, desktop presentation timing, or host execution speed. This is an architectural objective rather than proof of complete hardware accuracy.

### Component Progression Contract
All time-sensitive core components (CPU, memory bus side effects, timers, interrupts, PPU, APU, DMA, joypad registers, serial hardware, and cartridge bank controllers) progress relative to the shared timeline:
* Each component owns its hardware-specific transition rules. The scheduler coordinates progression but must not duplicate component rules.
* Components may internally accumulate elapsed ticks when behaviorally valid, provided they do not observe state belonging to a future point in the emulated timeline.
* Coarse progression (batching) is permitted only if it produces identical observable results and ordering as finer-grained tick-by-tick progression.
* Components must not silently fall behind or jump ahead of the authoritative timeline.
* Precise component transition rules belong to their respective future RFCs.

### Duration vs. Operation Ordering
Matching an operation's total duration is necessary but not sufficient if hardware-visible events occur at incorrect times. The timing architecture must be capable of representing (when evidence requires):
* CPU opcode fetch timing.
* Operand reads and memory writes.
* Internal CPU operations.
* Interrupt requests and acceptance.
* Bus-visible side effects.
* DMA transfer progression.
* Timer Divider (DIV) and Timer Counter (TIMA) state changes.
* PPU access restrictions and mode transitions.

*Note: This RFC does not define the timing of any individual opcode, bus phase, or component event. These contracts belong to future component RFCs (e.g. CPU execution details belong to planned RFC-0005).*

### Sub-Instruction Timing Boundary
The core architecture must not make whole-instruction completion the only possible synchronization boundary. The scheduling contract must permit:
* Memory accesses at defined points within an instruction.
* Peripheral hardware progression between CPU-visible operations.
* Device interrupt requests becoming pending before instruction completion.
* Interrupt acceptance at CPU-eligible boundaries.
* Conditional instructions consuming different emulated durations.
* Interrupt service routines consuming emulated execution time.

*Note: The exact Rust representation of micro-operations, T-cycle execution methods, HALT bugs, and STOP timings are deferred.*

### Deterministic Equal-Time Ordering
* **Deterministic Tie-Breaking**: If multiple hardware transitions share the identical emulated timestamp or boundary, their execution order must be explicit and deterministic.
* **No Host Dependencies**: Ordering must not depend on Rust collection iteration order, thread scheduling, host timing, or incidental function-call order.
* **Documentation**: Component RFCs must document equal-time priorities where they affect software-visible behavior. Track unresolved priorities as accuracy limitations.

### Bus Interaction Boundary
* **Emulated Access Points**: CPU and DMA memory accesses are events occurring at defined points on the shared timeline.
* **Side Effects**: Bus-visible side effects take effect at their emulated access point. Reads observe the value valid at that specific tick, and writes become visible on that tick. Accesses must not be retroactively applied at the beginning or end of an instruction if doing so alters observable behavior.
* *Note: Address routing belongs to planned RFC-0004; CPU phases belong to planned RFC-0005.*

### Interrupt Boundary
* **Requesting**: Peripherals request interrupts on the shared timeline according to their own timing rules.
* **Tracking**: Pending request flags track state.
* **CPU Acceptance**: The CPU checks pending requests and accepts them at CPU-eligible boundaries. Acceptance and service routines consume documented emulated ticks.
* **Isolation**: Host events cannot directly trigger Game Boy interrupts.

### HALT and STOP Boundary
* **Clock Continuity**: A CPU state in which normal instruction fetching is suspended (HALT or STOP) does not automatically stop emulated time for other components.
* **Component Progression**: Timers, PPU, and APU continue to advance or pause according to validated DMG behavior. The scheduler must support advancing these peripherals without executing opcodes.

### Host Pacing Boundary
As defined in Accepted RFC-0002, the host desktop frontend controls pacing (when and how much execution is requested).
* **Pacing Inputs**: The desktop may use host clocks, thread sleeps, OS event loops, audio buffer demand, display refresh feedback, or a pacing controller.
* **Prohibitions**: Host pacing must not mutate emulated time, inject fake cycles, skip required core transitions, reorder core events, reset timing drift by altering core registers, or use monitor refresh as the authoritative Game Boy frame clock.
* **Throughput**: Fast or slow host performance changes real-world execution throughput, but must not alter core results for equivalent scenarios.

### Catch-Up and Presentation Skipping
If the host computer falls behind:
* **Permitted**: Delaying presentation, skipping display of a completed frame (presenting only the newest framebuffer), increasing execution request sizes within safe policy bounds, reporting performance warnings, or recovering audio buffers.
* **Prohibited**: Skipping CPU instructions, omitting timer steps, jumping PPU states forward without intermediate mode transitions, dropping DMA transfers, altering interrupt request states, skipping APU simulation, or changing the emulated timeline to match host time.
* *Note: Skipping presentation of a completed frame is permitted; skipping emulation of that frame is prohibited.*

### Frame and Audio Boundaries
* **Game Boy Frame**: A frame-complete event is produced by emulated PPU progression. A host display refresh does not trigger frame completion.
* **Audio output**: The APU produces synthesized samples according to its emulated timing. Host audio callback demand may influence pacing requests but does not alter emulated state.
* *Note: Frame timing belongs to planned RFC-0007. Sample rates and buffering rules belong to a later APU RFC.*

### Scheduler Implementation Neutrality
This RFC defines observable scheduling semantics, not a specific Rust implementation. Permitted implementation strategies include:
* Fixed-tick stepping of all components.
* CPU M-cycle or operation stepping.
* Event-driven scheduling (using an event queue).
* CPU micro-operation scheduling.
* Component-local accumulated time with catch-up synchronization.
* Hybrid models.

Any implementation is acceptable provided it preserves the canonical timeline, maintains hardware-visible ordering, supports fine-grained interleaving where required, remains deterministic, and respects Accepted component RFCs.

### Execution Request Semantics
* **Explicit Budgets**: Consumers request core execution using explicit emulated budgets, events, or core operations.
* **API Documentation**: Execution APIs must document their timing unit and whether they stop exactly at the requested boundary or complete an indivisible operation. Any overshoot must be deterministic and reported.
* **Consistency**: Consumers cannot directly advance individual components independently, leaving the core in an inconsistent state.

### Single Logical Mutation Order
* **Deterministic Scheduler**: `gb-core` has one authoritative logical ordering of state mutations. DMG core execution must utilize a deterministic single logical scheduler.
* **No Core Concurrency**: Parallel computation must not permit concurrent, nondeterministic mutation of authoritative hardware state. Parallel execution requires separate architectural review and proof of identical outcomes.
* **Pacing Threads**: This rule does not restrict ordinary host threads used by `gb-desktop` for presentation or audio.

### Timing Evidence Hierarchy
Architectural and component timing decisions must prioritize evidence in the following order:
1. Reproducible observations on original DMG hardware.
2. Documented reverse-engineering research applicable to the DMG, including Gekkio's *Game Boy: Complete Technical Reference* (recognized as an incomplete but major research source).
3. Hardware-validated diagnostic ROMs and test suites (e.g. Mooneye test suites).
4. Maintained technical documentation such as *Pan Docs*.
5. Agreement among high-accuracy emulator implementations.
6. Provisional implementation assumptions.

*Note: Higher-ranked evidence carries more weight. Emulator agreement alone does not prove hardware correctness. Test ROMs must be understood before integration. Model-specific findings must not be generalized. Convenient implementation structures do not constitute timing evidence.*

### Accuracy Claims
* **Capability, Not Proof**: RFC-0003 establishes a timing architecture capable of representing accurate behavior; it does not prove the implementation is accurate.
* **Sufficiency**: Deterministic scheduling is necessary but not sufficient for hardware accuracy. Correct total instruction durations are necessary but may not be sufficient for internal ordering.
* **Claims**: Subsystem-level T-cycle correctness does not make the entire emulator cycle-accurate. The project must not advertise whole-emulator cycle accuracy without defined criteria and sufficient validation evidence.

---

## 5. Alternatives considered

* **A. Execute complete CPU instructions, then advance every device by the total duration**: While simple to implement, this loses internal read/write access ordering and causes devices to observe states too early or too late. Rejected as the sole architectural model.
* **B. Require every component to advance once per DMG tick**: This provides straightforward semantics but imposes severe runtime performance costs and constrains scheduler design. Rejected as a mandatory implementation constraint.
* **C. Require an event-queue scheduler**: While event queues can efficiently skip inactive intervals, they introduce complexity (event invalidation, sorted inserts). Rejected as the sole mandatory architecture, though permitted.
* **D. Use CPU M-cycles as the only canonical unit**: This is convenient for instruction tables but is too coarse to represent sub-cycle PPU or timer state transitions. Rejected as the sole canonical unit.
* **E. Use host elapsed time as the core clock**: This makes hardware progression dependent on host scheduling and platform performance, destroying determinism. Rejected.
* **F. Add CGB double-speed support to the base timing representation now**: Proposing double-speed or half-dot timing models now introduces speculative abstractions into a DMG-only roadmap. Rejected.
* **G. Promise whole-emulator cycle accuracy**: Prematurely promising cycle accuracy before timing rules and validation evidence are established is unjustified. Rejected as an initial claim.

---

## 6. Consequences

* **Positive**:
  * Timing terminology is standardized, reducing clock-ratio bugs.
  * All core components share a single, monotonic authoritative timeline.
  * Subsequent component RFCs share a common scheduling contract.
  * Sub-instruction timing and interleaving remain architecturally possible.
  * Host presentation cannot alter emulated timing.
  * Headless, deterministic test validation remains possible.
  * Scheduler code can be refactored without altering observable behavior.
* **Negative/Neutral**:
  * Crate interfaces must enforce correct event ordering.
  * Coarse batching strategies require proof of behavioral equivalence.
  * Scheduling logic may require more complex state machines.
  * Execution APIs must document units clearly.
  * Host catch-up cannot bypass core execution.
  * Component RFCs must resolve equal-time priorities.
  * Gaining high compatibility requires continuous hardware research.
  * Future CGB timing will require an explicit architectural amendment.

---

## 7. Validation

Compliance with this RFC is verified by checking that:
* Core timing APIs and fields use explicit units (e.g. `dmg_ticks`, `cpu_m_cycles`).
* Conversion tests verify timing relationships (e.g., $1 \text{ M-cycle} = 4 \text{ DMG ticks}$).
* DMG documentation and code comments consistently relate one DMG tick, one CPU T-cycle, and one PPU dot.
* Deterministic scenarios produce identical results across repeated runs.
* Host CPU scheduling delays do not alter emulated core states.
* Presentation frame dropping does not skip APU or timer progression.
* Components remain synchronized to the authoritative machine timeline.
* Timing-sensitive bus operations occur at their documented emulated points.
* Equal-time ordering has regression test coverage where evidence exists.
* Coarse batching is validated against fine-grained progression where equivalence is claimed.
* Diagnostic ROM results list model applicability and skipped suites.
* No CGB timing structures are present.
* No cycle-accuracy marketing claims are made.
* Crate dependency checks confirm host clock integration is isolated in `gb-desktop`.
* *Note: Validation checks scheduling-contract compliance, not complete hardware correctness. These tests are not required to exist in the current empty scaffold, but become mandatory as implementation is introduced.*

---

## 8. Future amendments

Future Proposed RFCs may suggest:
* Refined canonical timing representations.
* Hardware-revision-specific event ordering.
* Controlled parallel core execution.
* Scheduler performance optimizations.
* A formal accuracy classification.
* Clock relationships for another hardware model (e.g. CGB).
* Serializable scheduler states.
* New execution boundary contracts.

Any substantive timing change requires a new Proposed RFC and explicit project-owner acceptance.
