* **RFC**: 0009
* **Title**: DMA Architecture
* **Status**: Accepted
* **Created**: 2026-07-17
* **Last updated**: 2026-07-17

---

## 1. Summary

This RFC defines the architectural model for Direct Memory Access (DMA) in the Game Boy emulator. The proposal establishes:
* The DMA subsystem as the authoritative owner of DMA-specific transfer state, transfer progression, and control-register interpretation.
* The DMA transfer lifecycle, defining it as a persistent hardware progression over canonical emulated time rather than an instantaneous bulk memory copy.
* Integration with the routing model of RFC-0004, requiring all DMA source reads and destination writes to route through the bus using a distinct DMA requester identity.
* The division of responsibilities where the DMA subsystem owns transfer sequencing, while source and destination devices retain authority over their own storage and behaviors.
* CPU interaction rules that separate CPU execution restrictions from CPU bus access restrictions during active transfers.
* Timeline and scheduler integration under RFC-0003, ensuring deterministic ordering, bus contention behavior, and sub-instruction progression.
* Boundaries preserving future PPU (RFC-0008) and interrupt controller (RFC-0007) integrations.
* Side-effect-free diagnostic observation and core lifecycle behaviors.

This RFC remains implementation-neutral and does not prescribe specific programming language structures, APIs, transfer loops, buffers, scheduler algorithms, register layouts, cycle tables, or per-byte timing parameters.

---

## 2. Context

In the Game Boy DMG, Direct Memory Access provides a mechanism to quickly copy data (such as sprite attributes) from ROM or RAM to PPU-owned Object Attribute Memory (OAM). Because this transfer takes place in emulated real-time alongside CPU execution, it introduces timing concerns, bus contention, and memory access restrictions.

If the emulator implements DMA as an instantaneous host-side buffer copy (e.g. `memcpy`), it erases hardware-visible timing delays, bypasses bus routing, and prevents accurate emulation of bus contention. Peripherals and CPU execution must observe the correct hardware state at any given emulated cycle.

To ensure modularity and timing determinism:
* DMA must be modeled as a hardware state machine that progresses over emulated time.
* All DMA transactions must route through the global bus, honoring device ownership boundaries.
* The CPU and other devices must interact with the DMA subsystem through well-defined routed interfaces.
* Contention for the bus must resolve deterministically based on requester identity and timeline progress.

---

## 3. Decision

We propose establishing the DMA subsystem as the sole authority over DMA transfer states and control register interpretation. The DMA participates as a routed requester under RFC-0004, progressing on the canonical timeline of RFC-0003. We define an explicit transfer lifecycle that persists across scheduler coordination points, ensuring that CPU access restrictions and bus contention resolve deterministically according to validated hardware behavior.

---

## 4. Detailed rules

### 4.1 DMA Subsystem Authority
* **Authority Boundary**: The DMA subsystem authoritatively owns all DMA-specific transfer state. This includes:
  * The current transfer lifecycle phase (e.g., whether the DMA is idle, requested, active, completing, or complete).
  * Transfer source state (tracking the current read source configuration).
  * Transfer destination progress (tracking the current write destination configuration).
  * Transfer progression counters and registers.
  * Interpretation of routed DMA control registers.
  * DMA-originated requester identity used when issuing transactions on the routing layer.
* **Prohibitions**: The DMA subsystem **must not** own, manage, or modify:
  * CPU execution state, program counters, or registers.
  * Global emulated time or timeline scheduling.
  * Global bus routing tables or cartridge banking configurations.
  * Shared interrupt controller states (IF, IE) or the CPU-owned IME flag.
  * Storage or internals of target devices (e.g., PPU VRAM/OAM, WRAM, ROM).
  * Host-side memory copies or frontend presentation state.

### 4.2 DMA Transfer Lifecycle
Rather than an instantaneous bulk copy, DMA transfers follow an explicit hardware lifecycle:
* **Lifecycle Phases**: The transfer state machine progresses through defined architectural phases:
  1. **Idle**: No transfer is active. The subsystem awaits initiation.
  2. **Requested / Initiated**: A routed write to a control register requests a transfer. The subsystem prepares the transfer parameters.
  3. **Active**: The transfer is actively processing, copying data byte-by-byte or word-by-word at defined intervals.
  4. **Completing / Complete**: The transfer completes its sequence, releasing access locks.
* **State Persistence**: The transfer state persists across scheduler coordination points, progressing incrementally on the canonical timeline.
* **Timing Independence**: The lifecycle model must support non-instantaneous transfers. Instantaneous copies that erase observable timing or contention behavior are prohibited.

### 4.3 Progression vs. Observation
We apply the progression and observation distinction:
* **Progression**: DMA transfers progress solely because canonical emulated time advances on the timeline of RFC-0003.
* **Observation**: Requesters inspect DMA control or diagnostic registers through routed memory reads. Observation exposes the current transfer state but does not advance the state machine or complete the transfer.
* **Writes**: Routed writes to control registers may alter the DMA transfer lifecycle according to validated hardware behavior, with the resulting lifecycle transition determined by validated hardware evidence.
* **Diagnostics**: Diagnostic tools must not advance DMA progression.

### 4.4 Bus Routing and Requester Integration
* **Routing Integration**: All reads and writes performed by the DMA subsystem must pass through the authoritative routing layer of RFC-0004.
* **No Direct Indexing**: The DMA subsystem must not bypass routing to directly index or mutate memory arrays inside other components.
* **Requester Identity**: DMA transactions use the dedicated DMA requester identity. Devices (such as external RAM or cartridge ROM) may respond differently based on this identity (e.g. blocking CPU access while permitting DMA access) only where validated hardware evidence requires it.
* **No Impersonation**: The DMA must not impersonate the CPU when accessing the bus. Diagnostic tools must not impersonate the DMA requester.

### 4.5 Source and Destination Responsibilities
* **Ownership Split**:
  * The DMA subsystem owns transfer sequencing and progress tracking.
  * The routing layer resolves transaction destinations.
  * Source devices own source-visible state and read behavior.
  * Destination devices own destination-visible state and write behavior.
* **Execution Boundary**: Neither the CPU, the scheduler, nor the host frontend performs raw memory copies on the DMA's behalf.
* **PPU and Device Integration**: When the destination is PPU-owned memory (like OAM), the DMA writes must cross the PPU's authoritative boundary. The DMA does not obtain ownership of PPU storage.

### 4.6 CPU Interaction and Access Restrictions
* **Access Restrictions**: Active DMA transfers may restrict CPU bus accesses or affect execution eligibility based on validated hardware behavior.
* **Separation of Concepts**: CPU execution restrictions (whether the CPU can execute instructions) and CPU bus restrictions (whether the CPU's memory requests are blocked or modified) are separate concepts and must not be collapsed.
* **No Direct CPU Mutation**: The DMA subsystem does not directly pause, resume, or mutate the CPU execution state. The CPU owns its own state and observes restrictions through routed transaction outcomes and scheduler-visible status flags.
* *Note: Precise access and execution restriction rules are deferred.*

### 4.7 Bus Contention and Contention Rules
* **Contention Modeling**: Contention is modeled as hardware-visible access behavior, not as a transfer of component ownership.
* **Deterministic Rules**: Active DMA may affect which transactions are permitted by the router and how they resolve. Blocked or restricted accesses must resolve explicitly and deterministically.
* **Router Authority**: Contention rules do not grant the DMA permanent ownership of the bus router or target devices. The bus remains the authoritative routing boundary.

### 4.8 Timeline and Scheduler Integration
* **Timeline Integration**: DMA state transitions occur at defined emulated tick boundaries on the canonical timeline of RFC-0003.
* **Scheduler Coordination**: The scheduler orders DMA progression relative to CPU and other hardware cycles.
* **No Independent Clock**: The DMA subsystem does not maintain an independent clock or advance the global timeline.
* **Sub-Instruction Progress**: The architecture must support hardware-visible progression finer than a single CPU instruction where validated hardware behavior (such as sub-instruction bus cycles or contention timing) requires it.

### 4.9 Interrupt Controller Integration
* **Boundary Preservation**: The DMA subsystem does not own IF, IE, or CPU IME states, and does not directly invoke interrupt handlers.
* **Request Generation**: If a validated DMA mode or hardware variant generates an interrupt, it must request it through the RFC-0007 boundary. Interrupt behavior must not be invented if not present in the target DMG hardware.

### 4.10 Control-Register Access
* **Control Transactions**: CPU-visible DMA control writes route through RFC-0004. Such writes may initiate or alter the DMA transfer lifecycle according to validated hardware behavior, with the resulting lifecycle transition determined by validated hardware evidence.
* **Reads**: Reads expose hardware-visible state where such observation exists.
* **No Direct Mutation**: Direct mutation of DMA internal state is prohibited.

### 4.11 Reset and Lifecycle Behaviour
* **Reset**: A system reset (power-on, core reset, or diagnostic reset) establishes a deterministic initial DMA state. Active transfers are explicitly resolved to deterministic states according to validated hardware behavior, and no memory ownership is transferred.
* **Cartridge Replacement**: Cartridge replacement must not leave invalid source references or partially authoritative transfer states.
* **Host Isolation**: Host pause or window focus events must not mutate DMA state.

### 4.12 Diagnostics and Inspection
* **Side-Effect-Free Observation**: Diagnostic observation of the timer's or DMA's registers or internal states must not trigger state transitions, advance internal counters, or request interrupts.
* **Inspection Scope**: Diagnostics may inspect the current lifecycle phase, progress, and control registers. Diagnostic inspection must remain side-effect-free, executing no reads or writes with hardware-visible side effects, and must not advance or alter the DMA transfer lifecycle.
* **Mutation**: Debugger mutation of DMA registers remains outside the scope of this RFC.

### 4.13 Determinism
* Given equivalent initial machine state, DMA control transactions, routed source and destination behaviors, requester identity, scheduler ordering, timeline ticks, and external inputs, the DMA subsystem must evolve identically.
* Host scheduling, rendering performance, thread execution speed, debugger refresh frequency, and host memory-copy performance must not influence emulated DMA outcomes.

### 4.14 Unsupported and Invalid Interactions
* **Invalid Sources**: Invalid source configurations must not silently access unrelated memory and must resolve deterministically.
* **Invalid Destinations**: Invalid destination addresses must not bypass ownership boundaries.
* **Impossible Transitions**: Impossible state transitions must not corrupt core states and must resolve deterministically.
* **Unsupported Modes**: Unsupported future DMA modes must fail explicitly rather than silently executing incorrect DMG transfers.

---

## 5. Alternatives considered

* **Option A: Instantaneous Host-Side Buffer Copies**
  * *Description*: When the DMA register is written, the core executes an immediate bulk copy (`memcpy`) of the entire address range in a single emulated cycle.
  * *Why Rejected*: This erases all intermediate bus state and timing delays, making it impossible to accurately simulate bus contention, sub-instruction CPU execution, and OAM availability to the PPU during transfers.
* **Option B: DMA-Owned Destination Buffers**
  * *Description*: The DMA subsystem maintains its own internal buffer of destination data and updates the PPU periodically.
  * *Why Rejected*: This violates device ownership, as OAM memory belongs to the PPU. It creates duplicate storage and bypasses the routing boundaries of RFC-0004.
* **Option C: CPU-Driven DMA Stepping**
  * *Description*: The CPU manually executes the transfer loop inside its step function whenever a DMA transfer is active.
  * *Why Rejected*: This violates component boundaries by forcing the CPU to manage DMA progression, and prevents representing independent DMA execution when the CPU is blocked or executing other code.

---

## 6. Consequences

* **Positive**:
  * Accurately models the temporal progression of DMA transfers.
  * Integrates with the timeline of RFC-0003 and the routing layer of RFC-0004.
  * Protects device boundaries by routing all DMA reads and writes.
  * Supports deterministic bus contention and CPU access restrictions based on requester identity.
* **Negative/Neutral**:
  * Sub-instruction progression requires the scheduler to coordinate at finer tick resolutions.
  * Snapshot serialization must capture the active transfer state, source progress, and destination progress.

---

## 7. Validation

Compliance with this RFC is verified by checking that:
* The core compiles successfully and passes all workspace checks.
* Verification is performed to ensure:
  * DMA transfer state, source progress, and destination progress are owned authoritatively by the DMA subsystem.
  * All DMA reads and writes route through RFC-0004.
  * The DMA accesses the bus using the dedicated DMA requester identity and does not impersonate the CPU.
  * DMA progression is driven by timeline ticks and persists across scheduler steps.
  * CPU execution and CPU bus restrictions are treated as separate concepts.
  * Diagnostic observation does not modify transfer registers or advance the transfer state.
  * Invalid configurations or unsupported modes resolve deterministically according to validated hardware evidence.
  * No programming-language-specific details, traits, or bitwise algorithms are prescribed.

---

## 8. Future amendments

Future Proposed RFCs may suggest:
* Concrete control-register addresses and bit layouts.
* Exact transfer source and destination address ranges, and transfer lengths.
* Startup delay cycles and byte-transfer cadence specifications.
* Complete CPU access restriction rules and bus contention matrices.
* PPU mode integration details and OAM access timing.
* CGB DMA modes (such as HDMA or GDMA).

Any substantive change to DMA execution or boundary definitions requires a new Proposed RFC and project-owner approval.
