* **RFC**: 0005
* **Title**: CPU Execution Model and Scheduler Interaction
* **Status**: Accepted
* **Created**: 2026-07-17
* **Last updated**: 2026-07-17

---

## 1. Summary

This RFC defines the architectural execution contract for the CPU and its relationship with the emulated scheduler and monotonic timeline. The proposal establishes:
* The CPU as an execution participant rather than the global clock or scheduling authority.
* The scheduler as the coordinator of system progression, which advances components relative to the canonical timeline of RFC-0003.
* An instruction execution model defined by ordered progression, supporting multiple hardware-significant sub-instruction access points.
* Memory access integration, requiring all hardware-visible transactions to route through the authoritative routing model of RFC-0004.
* The interrupt lifecycle, separating requests, recognition, acceptance, and servicing.
* Distinct HALT and STOP execution states, ensuring HALT does not block overall system progression.
* Integration with the DMA engine while maintaining the requester identity from RFC-0004.

This RFC remains implementation-neutral and does not prescribe specific programming language structures, traits, lookup-table formats, JIT/interpreter execution engines, or decoder designs.

---

## 2. Context

In the Nintendo Game Boy DMG architecture, the CPU executes instruction streams that are fetched from memory. Other core components—including the PPU, timers, APU, and DMA controller—progress concurrently. Observed hardware behavior and software execution depend heavily on when memory is accessed, when interrupts are recognized, and how timing conflicts are resolved.

If CPU execution is coupled with global system scheduling, or if the CPU itself acts as the primary timekeeper, the architecture becomes fragile and difficult to test. This prevents isolated validation of components and limits scheduler design options.

Additionally, CPU instructions are not monolithic, instantaneous updates. They occur over multiple cycles and make memory reads or writes at precise sub-instruction intervals. To ensure deterministic emulation, the emulator requires:
* A clear separation of concerns where the CPU owns only its internal execution and state.
* A scheduler that coordinates time progression across all components.
* A strict boundary ensuring that CPU execution interacts with memory and other peripherals solely through established routing and scheduling interfaces.

---

## 3. Decision

We propose establishing the CPU as an execution participant within the logical core. The CPU is the sole owner of its internal architectural state and execution progression, while global timing and scheduling are delegated to the scheduler. The CPU accesses memory exclusively through the routing layer using its requester identity, and integrates directly with the monotonic timeline of RFC-0003.

---

## 4. Detailed rules

### 4.1 CPU Execution Authority and State Ownership
* **Architectural State Ownership**: The CPU is the sole authoritative owner of its architectural state. This state consists of:
  * CPU registers (general-purpose registers, accumulator, and flags).
  * Program Counter (PC) and Stack Pointer (SP).
  * Interrupt Master Enable (IME) flag.
  * Local CPU execution state (normal, halted, stopped).
* **Isolation of State**: No other component or host interface may directly mutate this private CPU state, except through validated core lifecycle operations (such as a system reset) or diagnostic observation.
* **Timing Limits**: The CPU does not act as the system's global timing or timer authority. It progresses on the timeline of RFC-0003 by consuming emulated time when executing operations, but does not control the progression of other hardware components.

### 4.2 Scheduler Interaction Model
* **Division of Responsibility**:
  * **Scheduler**: Coordinates the overall system progress. It decides when to advance the CPU, when to run the PPU, and when to execute other timed events on the timeline of RFC-0003.
  * **CPU**: Responsible only for executing instruction steps and reporting its progress (e.g. consumed time or next execution boundary) to the scheduler.
* **Independence**: The CPU does not contain global scheduling logic (e.g. it does not schedule PPU modes or advance the timer). The scheduler does not execute CPU instructions or manage CPU registers.
* **Neutrality**: This model does not prescribe the scheduling algorithm or data structures (e.g., tick-by-tick step loop, event queue, or catch-up model). Any scheduler is permitted as long as it coordinates components according to RFC-0003 and respects the CPU's execution boundaries.

### 4.3 Instruction Progression and Sub-Instruction Access Points
* **Ordered Progression**: CPU instruction execution is modeled as a sequence of discrete hardware-significant steps.
* **Access Points**: An instruction is not a single instantaneous update. It may consist of multiple access points that occur at distinct points on the emulated timeline, including:
  * Opcode fetch.
  * Operand reads.
  * Memory or register writes.
  * Stack operations (push/pop).
* **Interleaving**: The execution model must support interleaved execution where other components (e.g. PPU or DMA) can progress or access memory between the CPU's sub-instruction access points if the timing rules of RFC-0003 require it.
* **Implementation Neutrality**: The RFC does not specify the code structure for achieving this (e.g., it does not require microcode, coroutines, state machines, or specific T-cycle/M-cycle types).

### 4.4 Memory Access Integration and Requester Identity
* **Mandatory Routing**: The CPU must perform all hardware-visible memory and register transactions (including opcode fetch, operand read/write, stack, and I/O registers) exclusively through the authoritative routing model established by RFC-0004.
* **Bypass Prohibition**: The CPU must not bypass the routing model to directly read or write storage inside WRAM, VRAM, OAM, or the cartridge.
* **Requester Identity**: When performing transactions, the CPU must identify itself as the `CPU` requester. This allows the routing layer to enforce state-dependent access permissions (e.g., locking VRAM during rendering).

### 4.5 Monotonic Timeline Integration
* **Time Consumption**: The CPU advances along the canonical monotonic timeline of RFC-0003. Each CPU operation or instruction step consumes a deterministic number of emulated ticks (equivalent to CPU T-cycles).
* **Single Clock Source**: The CPU does not maintain an independent, competing authoritative clock or tick counter. It consumes ticks provided by or reported to the scheduler.
* **Non-concurrency**: CPU execution must be single-threaded relative to the core's logical mutations to ensure determinism.

### 4.6 Interrupt Lifecycle
To establish clear boundaries between the CPU and other peripherals, the interrupt process is divided into four distinct architectural phases:
1. **Interrupt Request**: Triggered by a peripheral (e.g., timer, serial, PPU) setting a flag in the Interrupt Flag (IF) register. The requesting component owns the timing of this request.
2. **Interrupt Recognition**: The CPU checks the interrupt registers at defined eligible execution boundaries (e.g., instruction fetch boundaries).
3. **Interrupt Acceptance**: The CPU accepts the interrupt if the Interrupt Master Enable (IME) flag is set and there is a recognized pending interrupt. The CPU transitions its execution state.
4. **Interrupt Servicing**: The CPU executes the interrupt vector jump, pushing the PC to the stack and disabling IME. This servicing process consumes emulated time on the timeline.
* *Note: The exact timing, priorities, and instruction cycles of individual interrupt vectors are deferred to opcode implementation.*

### 4.7 HALT and STOP States
* **HALT State**:
  * Represents a CPU state where instruction fetching is suspended until an interrupt is requested.
  * While the CPU is in the HALT state, it does not execute instructions but may still consume emulated time (e.g., idling in M-cycles).
  * The HALT state must not pause the global emulated timeline or halt the progression of other components (such as PPU, timers, or APU).
* **STOP State**:
  * Represents a lower-power state entered via the `STOP` instruction.
  * The wake conditions and exact CPU behavior are implementation-specific unless established by hardware evidence.
* *Note: Detailed hardware behaviors (like the HALT bug) are deferred to implementation.*

### 4.8 DMA Interaction
* **Separation of Concerns**:
  * The DMA engine (to be defined in a later DMA RFC) executes DMA memory transfers. The CPU does not execute these transfers, nor does it own the DMA's timing.
  * The DMA may influence CPU execution (e.g., by locking the bus or stalling the CPU).
* **Bus Conflict**: If the DMA is active, the routing layer or scheduler may restrict or redirect the CPU's memory accesses based on the requester identity (as defined in RFC-0004), but the CPU itself remains responsible only for its own instruction execution.

---

## 5. Alternatives considered

* **Option A: CPU-Driven Monolithic Scheduler**
  * *Description*: The CPU runs in a loop, directly calls the timer progression, PPU scanline rendering, and APU mixing functions inline.
  * *Why Rejected*: This violates the separation of concerns, couples the components tightly, and makes event-driven or alternative scheduler designs impossible. It prevents isolated testing of other components without mocks of the CPU.
* **Option B: Whole-Instruction Cycle Batching**
  * *Description*: The CPU executes a whole instruction, then advances other components by the total duration of that instruction at once.
  * *Why Rejected*: While simple, this does not allow sub-instruction timing interleaving, leading to accuracy failures in games that write to registers (e.g., PPU registers or timer registers) mid-instruction.
* **Option C: Hardware-Signal Level Simulation**
  * *Description*: Simulating Z80 pins and bus clock transitions directly.
  * *Why Rejected*: This is unnecessarily complex for the objective of achieving commercial DMG game compatibility and carries massive performance penalties.

---

## 6. Consequences

* **Positive**:
  * Clear architectural separation between instruction execution (CPU) and time coordination (scheduler).
  * Supports sub-instruction interleaving and precise memory access ordering.
  * Simplifies unit testing of the CPU in isolation (using mock buses and mock clocks).
  * Incorporates into the requester-based routing model of RFC-0004.
  * Standardizes the lifecycle phases of interrupts, preventing timing ambiguities.
* **Negative/Neutral**:
  * Requires the scheduler and CPU to communicate execution boundaries and consumed ticks.
  * Adds complexity to the execution state machine to handle sub-instruction accesses and stalls.
  * Opcode execution must accept requester identity contexts.

---

## 7. Validation

Compliance with this RFC is verified by checking that:
* The core compiles successfully and passes all workspace checks.
* Verification is performed to ensure:
  * CPU execution does not directly increment the global clock or timers.
  * All CPU memory access requests (including opcode fetch) go through the memory bus routing layer using the CPU requester identity.
  * CPU state (registers, PC, SP, IME) is owned exclusively by the CPU component.
  * Mocking a pending interrupt causes the CPU to transition from HALT/normal to the interrupt recognition/acceptance cycle.
  * Simulating CPU execution in the HALT state allows other components (like PPU or timers) to continue progressing on the timeline.
  * No programming-language-specific details, traits, structs, or decoder implementation details are architecturally prescribed.

---

## 8. Future amendments

Future Proposed RFCs may suggest:
* Concrete register bit layouts and flag mask specifications.
* Opcode tables, decoder designs, and instruction execution logic.
* Cycle-accurate timing tables for individual instructions.
* Detailed DMA transfer mechanics and conflict timing.
* Specific HALT and STOP hardware-bug edge behaviors.

Any substantive change to CPU execution or scheduler interaction boundaries requires a new Proposed RFC and project-owner approval.
