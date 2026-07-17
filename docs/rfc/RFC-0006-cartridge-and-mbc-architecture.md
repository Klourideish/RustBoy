* **RFC**: 0006
* **Title**: Cartridge and MBC Architecture
* **Status**: Accepted
* **Created**: 2026-07-17
* **Last updated**: 2026-07-17

---

## 1. Summary

This RFC defines the architectural model for cartridges, cartridge-owned address regions, and cartridge controllers in the Game Boy emulator. The proposal establishes:
* The cartridge component as the authoritative owner of cartridge-provided hardware, mutable external RAM, banking state, and register configurations.
* Direct integration with the routing model of RFC-0004, where the global routing layer delegates cartridge-space transactions to the cartridge.
* The cartridge controller (such as a Memory Bank Controller, or MBC) as part of the cartridge domain, responsible for bank selection, write parsing, and RAM enable states, while prohibiting it from acting as a global scheduler.
* The boundaries for cartridge type selection and header metadata parser limits.
* The persistence boundary, separating the emulated cartridge RAM state from host-managed file storage.
* Integration with the monotonic timeline of RFC-0003 and the requester model of RFC-0004.
* Specific validation rules and deterministic failure paths for malformed or unsupported cartridges.

This RFC remains implementation-neutral and does not prescribe specific programming language structures, traits, generic layouts, storage serialization formats, or cartridge controller mapping algorithms.

---

## 2. Context

The Game Boy CPU exposes a 16-bit address space, meaning it can direct-address only limited portions of ROM and external RAM at any single time. To support larger commercial software, cartridges utilize a cartridge controller (such as a Memory Bank Controller, or MBC) to dynamically swap banks of ROM or RAM into the visible address ranges.

If the global bus routing layer or the CPU directly manages bank-switching logic or cartridge register states, the architecture becomes tightly coupled and fragile. This makes extending the emulator with different cartridge controller variants difficult and prevents isolated testing of cartridge logic.

Additionally, Game Boy cartridges often feature battery-backed external RAM to persist save data across sessions. Accessing the host filesystem directly from within the emulator core violates the crate boundaries of RFC-0002, hurting determinism and portability. 

To preserve core determinism and modular design:
* Cartridge registers, ROM/RAM banking, and peripheral states must be owned entirely by the cartridge component.
* File I/O and persistence must be managed exclusively by the host frontend, crossing the core boundary through platform-neutral data buffers.
* Address translation must occur dynamically within the cartridge when receiving transactions routed by the global bus.

---

## 3. Decision

We propose establishing the cartridge component as the sole authority over cartridge hardware, storage, and cartridge controller state. The cartridge is integrated under the routing model of RFC-0004 as a routed device. External persistence is separated from emulated RAM state, and cartridge execution is bound strictly to the monotonic timeline of RFC-0003 and the requester identity rules of RFC-0004.

---

## 4. Detailed rules

### 4.1 Cartridge Authority and State Ownership
* **Authority Boundary**: The cartridge component authoritatively owns all cartridge-specific hardware and emulation state. This includes:
  * Immutable ROM data.
  * Mutable external cartridge RAM (SRAM).
  * Current ROM and RAM banking register configurations.
  * Cartridge controller state (e.g., banking mode registers, RAM-enable registers).
  * Cartridge-specific peripheral registers and hardware extensions (e.g., real-time clocks, rumble motors, sensors).
* **Prohibitions**: The cartridge component **must not** own, manage, or modify:
  * CPU states or registers.
  * Global scheduling or time advancement.
  * Internal Work RAM (WRAM), Video RAM (VRAM), OAM, or PPU/APU states.
  * DMA execution or memory transfer routines.
  * Host filesystem directories, file paths, autosave intervals, or save-file names.

### 4.2 Cartridge as a Routed Device
* **Routing Model Integration**: Under the rules of RFC-0004, the CPU and other authorized requesters access cartridge-owned address regions strictly through the authoritative routing layer.
* **Delegated Transactions**: The routing layer does not know about ROM banks, RAM banks, or mapper write registers. It delegates cartridge-owned address transactions directly to the cartridge.
* **Internal Resolution**: The cartridge receives the transaction (address, write/read operation, value, and requester identity) and resolves it internally based on its current cartridge controller banking state.
* **No Direct Indexing**: Requesters must not bypass routing to directly index the backing ROM or RAM storage arrays.

### 4.3 ROM Ownership and Immutability
* **Immutability**: Cartridge ROM data is immutable during emulation. No emulation transaction can modify the underlying ROM content.
* **Bank Mapping**: Writing to cartridge ROM address regions must be interpreted by the cartridge controller as a command (e.g. updating bank selection registers) rather than a write to ROM storage.
* **Deterministic Fallbacks**: Invalid or out-of-bounds bank selections must resolve deterministically according to validated hardware behavior.

### 4.4 External Cartridge RAM
* **Mutable State**: External cartridge RAM is mutable storage owned by the cartridge.
* **Access Control**: Reads and writes to cartridge RAM address regions must pass through cartridge controller logic.
* **Enable/Disable State**: The controller regulates access to external RAM (e.g., locking access when the RAM-enable register is disabled). The routing layer delegates the transaction, and the cartridge resolves it deterministically according to validated hardware behavior (for example, ignoring writes and returning hardware-compatible values on read when RAM is disabled). The CPU must not directly mutate RAM storage.

### 4.5 Cartridge Controller Responsibilities
* **Localized Domain**: The cartridge controller (or equivalent mapper) belongs entirely inside the cartridge domain.
* **Core Responsibilities**:
  * Interpreting write transactions to cartridge control regions to update banking registers.
  * Selecting the active ROM bank visible in the mappable address window.
  * Selecting the active RAM bank (if multi-bank RAM is present).
  * Enabling and disabling external RAM access.
  * Managing cartridge-specific banking modes and registers.
  * Exposing cartridge-specific extensions.
* **System Boundaries**: The controller must not coordinate system-wide scheduling or perform routing for non-cartridge memory regions.
* *Note: The specific programming details of cartridge controllers (such as traits, generic structures, or class hierarchies) are deferred.*

### 4.6 Cartridge Type Selection and Metadata
* **Deterministic Construction**: Cartridge behavior is determined at loading using cartridge header metadata (or validated cartridge configuration overrides if needed).
* **Metadata Scope**: Needed metadata includes:
  * Declared cartridge type (indicating the required cartridge controller behavior).
  * ROM size declaration (specifying banking limits).
  * RAM size declaration (specifying RAM presence and limits).
  * Checksum or validation metadata for validation at load time.
* **Explicit Failure**: If the metadata describes an unsupported cartridge controller behavior or an invalid/truncated ROM image, loading must fail explicitly. Silent fallback to a generic controller is prohibited.
* **Host Isolation**: Decorative metadata (e.g. game title, region code) must not affect emulated hardware state.

### 4.7 Persistence and Battery-Backed RAM
* **Separation of State**: Live external RAM state is owned and managed by the cartridge component during emulation.
* **Host Boundary (RFC-0002)**: The logical core must not access the host filesystem. The host desktop frontend is responsible for:
  * Reading persistent save-data bytes from the host disk and delivering them to the core at startup.
  * Requesting save-data snapshots from the core and writing them to the host disk.
* **Battery-Backing Property**: Battery-backed capability (declared in metadata) indicates that the RAM state is eligible for persistence across sessions, but does not alter the emulated cartridge behavior. Non-battery-backed RAM is initialized to a deterministic state at boot.
* **Timing Invariance**: Persistent snapshot operations must not alter emulated core timing or behavior.

### 4.8 Cartridge-Specific Hardware and Timeline Integration
* **Timeline Integration**: All ordinary ROM and RAM accesses occur at emulated access points on the canonical monotonic timeline of RFC-0003.
* **Extensions**: Future cartridge hardware extensions (such as real-time clocks, rumble controllers, tilt sensors, or cameras) remain cartridge-owned.
* **Timed Hardware**: Any timed cartridge peripheral must synchronize its state updates through the authoritative scheduler model of RFC-0003.
* **Host Pacing Independence**: Host wall-clock time must not directly control core execution or advance cartridge state. Any external real-time inputs (e.g., real-time clock synchronization) must cross the core-host boundary as explicit, deterministic scheduler inputs.
* **Graceful Degradation**: If cartridge hardware extensions are unsupported by the host frontend, the cartridge must degrade or fail deterministically according to hardware evidence.

### 4.9 Requester Identity and Diagnostics
* **Requester-Specific Access**: Cartridge behavior may vary based on requester identity only where hardware evidence requires it (e.g., if a DMA transfer is restricted from cartridge RAM).
* **No Inference**: The cartridge must not infer requester identity through implementation side channels.
* **Diagnostic Boundary**: Diagnostic or inspection accesses (observational reads from test kits or debugger tools) must not alter the cartridge's internal banking registers, update controller modes, or trigger register side effects.

### 4.10 Reset and Lifecycle Behaviour
* **Core Lifecycle**: Loading, resetting, unloading, and replacement are explicit core lifecycle operations.
* **State Preservation on Reset**: A CPU reset must not discard persistent cartridge RAM states, although it may restore controller registers to their boot defaults. Cartridge RAM state must only be discarded or replaced during explicit lifecycle operations (such as cartridge unloading or replacement).

### 4.11 Determinism
* Given identical cartridge ROM bytes, initial controller/RAM state, emulated input transactions, and scheduling ticks, the cartridge must produce identical read/write outputs.
* Host scheduling, file performance, thread pacing, and system clocks must not influence cartridge outcomes.

---

## 5. Alternatives considered

* **Option A: Routing-Layer-Owned Banking**
  * *Description*: The global address router tracks active banks and performs bank-switching calculations, passing resolved offsets to a flat cartridge buffer.
  * *Why Rejected*: This separates bank selection from write command register logic, which varies dramatically per controller. It forces the global router to implement cartridge-specific register maps and mapper behaviors, leading to a complex, fragile router that cannot be modularly extended.
* **Option B: Direct Memory Pointers**
  * *Description*: The CPU or global router obtains direct memory access to ROM and RAM storage buffers, indexing them directly.
  * *Why Rejected*: This bypasses authoritative routing and ownership boundaries. It prevents representing dynamic access permissions, diagnostic isolation, and cartridge-specific hardware side effects.
* **Option C: Cartridge-Owned File I/O**
  * *Description*: The cartridge component manages its own save-file paths and writes SRAM directly to the host disk.
  * *Why Rejected*: This violates the strict separation of host concerns from the core defined in RFC-0002, making the core dependent on host-OS filesystems and breaking platform portability.

---

## 6. Consequences

* **Positive**:
  * Clean separation of concerns: global bus routes to cartridge; cartridge resolves banking.
  * Cartridge state, registers, and RAM are fully modular and testable in isolation.
  * The host filesystem remains isolated, preserving core determinism.
  * Dynamic, requester-based permissions can be enforced at the cartridge boundary.
  * Supports future extensions (RTC, sensors) without modifying the core routing layer.
* **Negative/Neutral**:
  * Snapshotting for save states must query the cartridge for both SRAM and internal cartridge controller register states.
  * State-dependent routing requires the cartridge to coordinate its internal banking state with the global core routing layer.
  * Loading and lifecycle operations must explicitly coordinate SRAM initialization.

---

## 7. Validation

Compliance with this RFC is verified by checking that:
* The core compiles successfully and passes all workspace checks.
* Verification is performed to ensure:
  * Cartridge ROM, SRAM, and controller registers are owned authoritatively by the cartridge component, and no filesystem access is performed by the cartridge.
  * All accesses to cartridge space occur through the routing layer using requester identity.
  * Writes to cartridge ROM address regions update controller registers rather than mutating ROM data.
  * Disabled cartridge resources resolve access requests according to validated hardware behavior.
  * Diagnostic observation of cartridge memory does not mutate banking or controller state.
  * Loading an unsupported cartridge controller behavior or malformed ROM halts execution with an explicit error.
  * No programming-language-specific details, traits, dynamic dispatch mechanisms, or storage serialization formats are architecturally prescribed.

---

## 8. Future amendments

Future Proposed RFCs may suggest:
* Concrete mapping rules, registers, and timing for individual cartridge controller variants.
* Real-time clock (RTC) synchronization formats and rumble/sensor APIs.
* Standardized save-state snapshot serialization formats.

Any substantive change to cartridge execution or cartridge controller boundaries requires a new Proposed RFC and project-owner approval.
