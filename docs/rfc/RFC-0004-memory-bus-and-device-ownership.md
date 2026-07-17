* **RFC**: 0004
* **Title**: Memory Bus and Device Ownership
* **Status**: Accepted
* **Created**: 2026-07-17
* **Last updated**: 2026-07-17

---

## 1. Summary

This RFC defines the authoritative hardware access routing and device ownership model for the Game Boy emulator. The proposal establishes:
* A single, authoritative, hardware-visible 16-bit address space ($0000\text{--}FFFF$) exposed within the core.
* A logical routing model that owns address resolution and delegates accesses to owning components.
* Strict separation between address resolution (owned by the routing layer) and hardware behavior/storage (owned by individual components).
* Requester identity as an architectural concept to govern access permissions and bus conflicts.
* Dynamic, state-dependent address mapping (e.g., boot ROM overlays and peripheral memory locks).
* Rules for handling Echo RAM, unusable address ranges, and open-bus fallback behavior without duplicating physical storage or silently leaking writes.
* The boundary between normal emulated accesses (which can trigger hardware side effects and occur at emulated access points on the timeline of RFC-0003) and diagnostic/inspection accesses (which must remain strictly side-effect-free).

This RFC defines the architectural boundaries and contracts for memory access routing. It remains implementation-neutral and does not prescribe specific programming language structures, traits, lookup-table designs, or ownership models.

---

## 2. Context

In the Game Boy DMG architecture, multiple hardware components share a single physical 16-bit address space. The CPU reads instructions and reads/writes registers and memory. The PPU exposes VRAM and OAM, which are locked from CPU access during specific rendering phases. The DMA controller takes over the bus to copy data from ROM or RAM directly into PPU OAM. Peripherals like the timer, APU, joypad, and serial interface expose control and status registers in the hardware I/O range.

If individual components (such as the CPU or PPU) directly manage system-wide address mapping, or if peripheral behaviors are implemented inside a monolithic bus controller, the emulator's architecture quickly becomes coupled and fragile. This makes unit testing components in isolation difficult, prevents representing alternative bus-mastering requesters (like the DMA), and risks duplicating state or introducing synchronization bugs.

Furthermore, several memory regions have unique behaviors:
* **Echo RAM** mirrors Work RAM. Writing to Echo RAM must immediately reflect in WRAM without duplicating memory storage.
* **Unusable RAM** is prohibited on real hardware, and reads or writes in this range must behave deterministically according to hardware evidence.
* **Boot ROM Overlay** initially overlays cartridge ROM but is disabled dynamically by writing to a register.

To ensure deterministic, clean, and testable boundaries, the emulator needs a clear separation of concerns: a routing layer that maps accesses to components based on the requester and current machine state, and independent components that own their respective storage, behaviors, and timing.

---

## 3. Decision

We propose establishing a single logical routing model for all hardware-visible address space accesses in the core. The architecture enforces a strict division of labor between address routing and device behavior, incorporates requester identity, and defines the integration with the timeline of RFC-0003.

---

## 4. Detailed rules

### 4.1 Address Space Ownership and Resolution
The emulated system exposes a single logical 16-bit address space ($0000\text{--}FFFF$) that must be resolved through a unified routing model. The routing layer is responsible for decoding addresses and delegating accesses to their authoritative owners based on the current machine state. Address resolution is governed by the following ownership principles:
* **Cartridge System Ownership**: Address ranges allocated to external cartridge ROM and external RAM resolve to the cartridge subsystem.
* **Component-Specific Storage**: Memory blocks allocated to Work RAM (WRAM) and High RAM (HRAM) resolve to their respective core storage components.
* **Peripheral Ownership**: Memory-mapped hardware registers resolve to the specific peripheral devices (such as the PPU, timer, APU, joypad, or serial controller) that own their associated hardware behaviors.
* **Unusable Ranges and Fallbacks**: Any address space range that is not backed by physical hardware or registers resolves to the routing layer's fallback handler.

For example, when an address is routed, the global 16-bit address is translated into a component-relative offset before delegating the read or write transaction to the owning device.

### 4.2 Separation of Routing and Behaviour
We enforce a strict boundary between address routing and component behavior:
* **Routing Layer Responsibilities**:
  * Decodes the 16-bit address and routes the request to the correct owning device.
  * Identifies the requesting component and verifies access privileges.
  * Manages active mapping overlays (e.g., boot ROM).
  * Provides fallback behaviors for unusable or open-bus ranges.
* **Component Responsibilities**:
  * Stores its own internal memory and registers.
  * Implements all hardware-specific state transitions, register behaviors, and read/write side effects.
  * Performs local value validation (e.g., masking read-only or unused bits).

#### Bus Neutrality Prohibitions
To preserve architectural boundaries, the routing layer **must not** implement or contain:
* Timer incrementing, divider register progression, or timer interrupt triggers.
* PPU rendering, scanline mode transitions, pixel fetching, or LCD status logic.
* Cartridge ROM/RAM banking, Mapper Bank Controller (MBC) switching registers, or save-persistence writing.
* DMA execution, copy transfer loops, or OAM copy timing.
* Interrupt acceptance, priority resolution, or CPU execution control.
* APU sound wave synthesis, channel envelopes, sweeps, mixing, or audio buffering.
* Joypad button de-bouncing or input scanning.

### 4.3 Address Ownership and Fallbacks
Every address in the 16-bit range must resolve to exactly one authoritative owner for the current machine state.
* **Echo RAM (Mirrored Memory)**: Memory ranges defined as mirrors of other storage (for example, the Echo RAM range mirroring the Work RAM range) must resolve directly to the authoritative owner of the underlying storage. State must not be duplicated, and writes to mirrors must instantly affect the primary storage.
* **Unusable Ranges**: Accesses to ranges designated as unusable by the hardware must be handled deterministically according to hardware evidence. Reads must return deterministic fallback values driven by hardware evidence, and writes must be safely ignored without mutating adjacent memory regions.
* **Unmapped/Open Bus Fallback**: Any register or memory address that does not map to active physical storage or a peripheral register (including unused bits in status registers) must resolve to deterministic fallback behavior driven by hardware evidence. Accesses must never silently fall through into unrelated storage.

### 4.4 Requester Identity
Memory accesses can be influenced by the identity of the component initiating the transaction.
* The routing model must support representing the identity of the **requester** (i.e. hardware units inside the emulated machine, such as the CPU or the DMA controller).
* **Access Permissions**: The routing layer can permit, deny, or modify memory transactions based on requester identity. For example:
  * When a peripheral (such as the PPU) locks its storage from the CPU, a CPU read will return a fallback value and a CPU write will be ignored, whereas the peripheral's internal execution engine retains access.
  * During a DMA transfer, the DMA requester is granted access to the source range and target storage, while the CPU's access to the contested bus is restricted or modified.
* **Diagnostic Boundary**: Diagnostic or inspection facilities (such as external test kits or debugger tools) operating outside the emulated machine must be clearly distinguished from these internal emulated hardware requesters.
* *Note: This RFC establishes that requester identity is an architectural parameter of bus transactions; it does not define specific programming APIs or signatures.*

### 4.5 Timeline and RFC-0003 Integration
* **Emulated Access Points**: All hardware-visible read and write operations are emulated access points on the canonical monotonic timeline established by RFC-0003.
* **Reads**: A read observes the emulated hardware state valid at that exact DMG tick.
* **Writes**: A write applies its side effects immediately on that tick, making updates visible to other components.
* **Address Resolution Timing**: Address resolution itself consumes no additional emulated time. The routing layer must not advance the emulated timeline or consume ticks. This does not imply that hardware bus accesses are outside the authoritative timeline; rather, any emulated duration or stall associated with a bus access is governed by the requesting component or the scheduler according to the rules of RFC-0003, not the routing layer itself.
* **Stalls and Arbitration**: Any timing penalties (such as CPU stalls due to memory access conflicts or DMA bus contention) are scheduled and accounted for by the CPU execution model or the DMA controller, not by the routing layer.

### 4.6 Cartridge and Boot ROM Boundaries
* **Cartridge System Boundary**: Address ranges allocated to external cartridge ROM and external RAM resolve to the cartridge subsystem. The routing layer must not implement bank switching, banking registers, or MBC types. The cartridge component itself must manage internal banking, which remains transparent to the routing layer. The architecture must permit machine-state-dependent mapping of cartridge ranges.
* **State-Dependent Mappings (Boot ROM)**: The routing layer must support state-dependent address overlays, such as those used by the boot ROM. When the boot ROM overlay is active, reads within its configured range resolve to the boot ROM component. Once the overlay is deactivated via a register write, subsequent accesses within that range resolve to the cartridge ROM. The boot ROM implementation and specific disable register mechanics are deferred.

### 4.7 Emulated Access vs. Inspection (Diagnostics)
The architecture must distinguish between two categories of memory access:
1. **Emulated Accesses**: Hardware-visible reads and writes occurring on the emulated timeline. These operations can trigger hardware side effects (e.g., reading a status register clears an interrupt flag, writing to an IO register resets a counter).
2. **Inspection Accesses**: Observational reads initiated by diagnostic tools, test kits, or frontends to view memory or check state without triggering emulated hardware side effects.
* **Inspection Constraints**: Diagnostic observation must be strictly non-mutative and side-effect-free. It must not alter hardware registers, reset timers, clear interrupt flags, modify PPU modes, or advance emulated time. The routing layer must support side-effect-free diagnostic observation of any address without disturbing the emulated machine state.

### 4.8 Device Interaction Boundary
Components within the core must communicate hardware-visible state changes through the authoritative routing model.
* Direct coupling (e.g., a component holding a reference to another peripheral's registers) is prohibited for hardware-visible interactions.
* Components do not need arbitrary references to each other. The CPU reads and writes peripheral registers by issuing transactions to the routing model. This preserves modularity and isolation.

---

## 5. Alternatives considered

* **Option A: Monolithic CPU-owned Bus**
  * *Description*: The CPU owns WRAM, HRAM, and contains a massive routing switch block that directly calls peripheral methods.
  * *Why Rejected*: This couples the CPU tightly to all other hardware components, making it impossible to run headless PPU, DMA, or memory-only unit tests in the testkit without constructing a CPU instance. It also fails to accommodate other bus-mastering requesters like the DMA.
* **Option B: Peer-to-Peer Component References**
  * *Description*: Every component holds references to every other component it interacts with (e.g. CPU holds reference to PPU, which holds reference to Interrupts).
  * *Why Rejected*: This introduces tight coupling and complex circular dependencies, making modular reasoning difficult. It violates the dependency flow principles established by RFC-0002.
* **Option C: Cycle-by-Cycle Pin Emulation**
  * *Description*: Emulating the individual electrical signals (address pins, data pins, read/write lines) on every T-cycle.
  * *Why Rejected*: While highly accurate, this level of emulation introduces extreme design complexity and severe performance overhead. A logical transaction-based routing model is sufficient to achieve high compatibility with commercial DMG games.

---

## 6. Consequences

* **Positive**:
  * Clear separation between address mapping (routing) and component state/behavior.
  * Unified handling of Echo RAM and unusable regions without duplicating physical storage.
  * Support for requester-based permissions, allowing clean emulation of DMA lockouts and PPU access limits.
  * Diagnostic inspection is safely isolated from hardware side-effects.
  * Core components remain decoupled, simplifying isolated testing and regression coverage.
  * The timeline of RFC-0003 remains the single source of emulated time.
* **Negative/Neutral**:
  * Memory access interfaces will require representing requester identity.
  * State-dependent routing (like boot ROM overlays) requires access to the relevant machine state.
  * Address decoding adds a logical layer that may impact execution speed, requiring performance measurement in the implementation phase.

---

## 7. Validation

Compliance with this RFC is verified by checking that:
* The core compiles successfully and passes all workspace checks.
* Verification is performed to ensure:
  * Echo RAM aliases resolve to the same underlying storage without duplication.
  * High RAM and Work RAM addresses are routed to independent storage.
  * Accesses to unusable or unmapped ranges resolve to deterministic fallback behavior and ignore writes without mutating adjacent storage.
  * Requester-based transactions correctly restrict or modify accesses based on the requester identity and mock lock states.
  * Diagnostic observation does not trigger register side-effects.
  * Address resolution does not increment the emulated timeline.
  * No programming-language-specific details or compiler-specific layouts are architecturally prescribed.

---

## 8. Future amendments

Future Proposed RFCs may suggest:
* Concrete address maps and mapping rules for CGB features (such as VRAM bank switching and WRAM banking).
* Detailed DMA conflict arbitration rules and CPU stall timings.
* Memory-mapped register lists for specific components (PPU, APU, Serial) as those components are designed.
* Standardized diagnostic debugger APIs.

Any substantive change to address space routing or device ownership boundaries requires a new Proposed RFC and project-owner approval.
