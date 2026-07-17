# Request for Comments (RFC) Lifecycle and Index

This document defines the Request for Comments (RFC) lifecycle, contribution policy, and the index of planned and historical RFCs for the RustBoy project.

For project-wide rules, see the root [AGENTS.md](../../AGENTS.md). For the general plan, see the [Architecture and Development Plan](../game-boy-emulator-architecture-plan.md).

---

## 1. Purpose of an RFC

RFCs record consequential, long-lasting architectural and behavioral decisions that establish stable repository authority. They ensure that core design constraints are reviewed deliberately before implementation.

### When an RFC is Required
An RFC is required for any change or addition affecting:
* Emulator timing authority, clock synchronization, or the component scheduling model.
* CPU execution contracts (registers, decode framework, cycle accounting).
* Memory bus routing and peripheral address/device ownership.
* Cartridge-controller frameworks and atomic save persistence.
* PPU or APU timing, execution modes, and presentation contracts.
* Responsibility boundaries between `gb-core`, `gb-desktop`, and `gb-testkit`.
* Rules and serialization formats for deterministic machine state or save states.
* Supported hardware models (e.g. extending from DMG to Game Boy Color (CGB)).
* The introduction of `unsafe` Rust.
* Permitted exceptions to the default prohibition on game-specific patches.
* Substantive changes that contradict, amend, or replace an existing Accepted RFC.

### When an RFC is Not Required
An RFC is generally not required for:
* Implementation details already permitted by and consistent with an Accepted RFC.
* Routine refactoring of code that preserves existing behavior, timings, and crate boundaries.
* Additional unit, integration, or diagnostic tests.
* Clarifying or formatting documentation.
* Cargo dependency updates that do not alter crate architecture or introduce speculative frameworks.
* Small bug fixes that restore documented hardware behavior to conform with established specifications.
* Task-local implementation decisions that do not establish a lasting contract.

> [!IMPORTANT]
> If it is unclear whether a change requires an RFC, raise the question during review. Do not silently declare a change non-architectural to bypass the RFC process.

---

## 2. Permitted RFC Statuses

Every RFC must have exactly one of the following normative statuses:

* **Proposed**: The RFC is open for review, feedback, and revision. It may guide experimental implementation or investigation, but carries no repository authority and must not be treated as settled architecture.
* **Accepted**: The RFC is explicitly approved by the **project owner**. It carries binding authority as defined in [AGENTS.md](../../AGENTS.md) and governs implementation within its defined scope until explicitly superseded.
* **Rejected**: The RFC was considered but not adopted. It is retained under version control as decision history and carries no implementation authority. The reason for rejection must be recorded in the document.
* **Superseded**: The RFC was previously Accepted but has been replaced by one or more later Accepted RFCs. It is retained for historical context but no longer governs the scope replaced. It must link explicitly to the replacing RFC(s).

> [!NOTE]
> Other statuses (such as Draft, Final, Implemented, Deprecated, or Active) are prohibited.
> The index condition **Not created** is used in the index table to show a planned topic, but it is not a valid status for a written RFC document.

---

## 3. Approval Authority

* **Explicit Project-Owner Approval**: Only the **project owner** has the authority to change an RFC's status (e.g. from Proposed to Accepted or Rejected, or to declare it Superseded).
* **Self-Approval Prohibited**: An RFC cannot accept, reject, or supersede itself.
* **No Implicit Acceptance**: Creation of a file by an agent, passing test suites, lack of objection, implementation progress, or an existing repository commit does not imply acceptance.
* **Reporting Transitions**: Automated agents must report proposed status transitions and wait for explicit project-owner approval before changing the status in the document or index.

---

## 4. Numbering, Filenames, and Metadata

### Numbering and Filenames
* **Identifiers**: RFCs must be numbered using four-digit, monotonically increasing, non-reused identifiers (e.g. `0001`, `0002`).
* **Creation Order**: The identifier records the RFC's creation order, not its priority or development phase.
* **Persistence of Numbers**: Numbers of Rejected or Superseded RFCs remain reserved and must never be reassigned.
* **Reserved Numbers**: RFC-0001 through RFC-0010 are reserved by the planned index and cannot be reassigned to unrelated subjects. If a planned topic is abandoned, the index must be updated to record that outcome rather than silently reusing its number. Number reservation does not give the planned topic RFC authority.
* **Filenames**: Files must be named strictly using the format `RFC-NNNN-short-kebab-case-title.md` (e.g. `RFC-0001-project-scope.md`).
* **Title Updates**: Renaming a title may update the descriptive portion of the filename, but the number must remain unchanged.
* **Cross-References**: Related RFC references must use the stable RFC number and title, use a relative Markdown link when the referenced RFC file exists, and avoid links to planned files that do not yet exist.

### Required Metadata
Every individual RFC file must start with a markdown header block containing:
* **RFC**: NNNN
* **Title**: Descriptive title
* **Status**: Proposed | Accepted | Rejected | Superseded
* **Created**: YYYY-MM-DD
* **Last updated**: YYYY-MM-DD
* **Supersedes**: RFC-XXXX (if applicable)
* **Superseded by**: RFC-YYYY (if applicable)

---

## 5. Required RFC Document Structure

Each RFC must follow this standard structure:

1. **Summary**: A concise, one-paragraph abstract of the decision.
2. **Context**: The background, hardware constraints, or problem statement that necessitates the decision.
3. **Decision**: The core architectural choice made.
4. **Detailed rules**: Specific, enforceable rules, address maps, state layouts, or contracts. This section must clearly distinguish mandatory behavior from explanation or optional features.
5. **Alternatives considered**: Other designs or approaches investigated, and why they were rejected.
6. **Consequences**: The architectural impact, crate dependencies, performance trade-offs, or testing needs resulting from the decision.
7. **Validation**: The exact testing, test ROMs, determinism checks, or golden outputs required to prove compliance.
8. **Future amendments**: Explicit deferred capabilities, future extension boundaries (e.g. CGB preparation), and non-goals.

---

## 6. Lifecycle Workflow

```
[Identification] ──→ [Proposal] ──→ [Review] ──→ [Decision] ──→ [Implementation]
                                                     │
                                                     ├──→ Accepted ──→ [Amendment / Supersession]
                                                     └──→ Rejected
```

1. **Identification**: Recognize the need for a lasting design decision. Allocate the next unused four-digit RFC number.
2. **Proposal**: Create the RFC document in `docs/rfc/` with `Status: Proposed`. Add it to the index table below.
3. **Review**: The proposal is discussed and refined. Substantive changes are made directly to the Proposed document. `Last updated` is updated to reflect revisions.
4. **Decision**: The project owner explicitly accepts or rejects the proposal. Update the document status and the index table. If Rejected, document the rationale at the bottom of the RFC.
5. **Implementation**: Code implementation proceeds based on the Accepted RFC. The RFC's status remains `Accepted` (do not change it to "Implemented"). If implementation reveals a substantive conflict with an Accepted RFC:
   * Affected implementation must pause;
   * The conflict must be reported to the project owner;
   * The Accepted RFC remains authoritative;
   * A new Proposed RFC is required if the accepted decision needs substantive change;
   * The old RFC becomes Superseded only after explicit project-owner acceptance of the replacement RFC.
   * Non-substantive clarification may still follow the accepted-RFC editing rules.
6. **Amendment or Supersession**:
   * **Non-substantive edits** may be made directly to an `Accepted` RFC without changing its status. Non-substantive edits include spelling and grammar corrections, formatting repairs, broken-link repairs, and clarification that does not alter requirements, scope, ownership, timing, compatibility, validation, safety, or consequences.
   * **Substantive edits** require a new Proposed RFC. Substantive edits include changes to required behavior, scope or non-goals, component ownership, dependency direction, timing or scheduling, public contracts, compatibility or hardware support, validation requirements, safety rules, or accepted consequences or alternatives.
   * **Supersession**: When a replacement RFC is explicitly accepted, the new RFC must identify the RFC it supersedes, the old RFC must identify the replacement, the old RFC status becomes Superseded, and the index and both RFC cross-references must be updated together. Partial supersession must identify exactly which parts are replaced and which remain authoritative.

---

## 7. RFC Conflict Handling

* **No Implicit Overrides**: A Proposed RFC that conflicts with an Accepted RFC does not carry authority to override it. The conflict must be called out explicitly in the proposal.
* **Stop and Report**: If two Accepted RFCs appear to conflict or contain inconsistent rules, development must stop, and the conflict must be reported to the project owner for resolution.
* **Partial Supersession**: Unaffected portions of a superseded RFC remain authoritative only if the replacing RFC explicitly states which sections are preserved.

---

## 8. Relationship with Implementation

* **Decisions, Not Tasks**: RFCs define architectural boundaries and contracts, not detailed step-by-step implementation tasks. An RFC may be implemented across multiple workspace tasks.
* **Relationship to Proposed RFCs**: A Proposed RFC cannot authorize production architectural changes. Normal implementation must follow Accepted RFCs. An explicitly approved exploratory spike may investigate a Proposed RFC; however, exploratory code must be isolated and identified as non-authoritative. Exploratory code must not silently become production implementation, and successful experimentation does not imply RFC acceptance. Proposed RFCs carry no architectural authority.
* **Implementation-Reference Guidance**: Code and tests may reference relevant Accepted RFCs where that materially helps explain a hardware rule or regression. However, excessive RFC references and comments that merely restate code should be avoided.
* **Deviations**: Any discovery during implementation that contradicts an Accepted RFC must be reported immediately.

---

## 9. Authoritative RFC Index

> [!IMPORTANT]
> None of the planned RFCs listed below are currently created or accepted. The state **Not created** is an index condition and does not carry architectural authority.

| RFC | Title | Status | Relationship or Purpose |
| :--- | :--- | :--- | :--- |
| [**RFC-0001**](RFC-0001-project-scope-and-compatibility-objective.md) | Project Scope and Compatibility Objective | Accepted | Establishes target hardware, compatibility objectives, and non-goals. |
| [**RFC-0002**](RFC-0002-core-and-host-boundary.md) | Core and Host Boundary | Accepted | Defines crate boundaries, API contracts, and isolation of host concerns. |
| [**RFC-0003**](RFC-0003-emulated-time-and-scheduling.md) | Emulated Time and Scheduling | Accepted | Details emulation cycles, CPU-to-device synchronization, and scheduler timing. |
| [**RFC-0004**](RFC-0004-memory-bus-and-device-ownership.md) | Memory Bus and Device Ownership | Accepted | Maps Game Boy addresses to emulated devices and handles bus routing. |
| [**RFC-0005**](RFC-0005-cpu-execution-model-and-scheduler-interaction.md) | CPU Execution Model and Scheduler Interaction | Accepted | Defines CPU execution authority, scheduler interaction, memory access, and interrupts. |
| [**RFC-0006**](RFC-0006-cartridge-and-mbc-architecture.md) | Cartridge and MBC Architecture | Accepted | Defines cartridge ownership, banking, persistence boundaries, and timing. |
| [**RFC-0007**](RFC-0007-interrupt-controller-architecture.md) | Interrupt Controller Architecture | Accepted | Defines request/enable states, interrupt sources, and CPU coordination. |
| [**RFC-0008**](RFC-0008-timer-architecture.md) | Timer Architecture | Accepted | Defines timer ownership, registers, progression, CPU/interrupt coordination, and timing. |
| [**RFC-0009**](RFC-0009-dma-architecture.md) | DMA Architecture | Accepted | Defines DMA transfer lifecycle, routing, requester identity, and bus contention. |
| [**RFC-0010**](RFC-0010-architectural-vocabulary.md) | Architectural Vocabulary | Accepted | Defines shared emulator terminology, ownership, and progression concepts. |
| **RFC-0011** | PPU and Framebuffer Contract | Not created | Establishes PPU timings, modes, and the interface for completed frames. |
| **RFC-0012** | Native Frontend Contract | Not created | Dictates host windowing, presentation loops, input collection, and scaling. |
| **RFC-0013** | Determinism and Serializable State | Not created | Enforces execution determinism and outlines machine-state serialization. |
| **RFC-0014** | Validation and Compatibility Evidence | Not created | Standardizes test-ROM runs, serial capture, golden tests, and compatibility logging. |

---

## 10. Potential Later RFC Topics

The following topics may require RFCs as the project progresses, but they are not allocated numbers or committed to at this stage:
* Timer edge transition and divider overflow behavior.
* DMA transfer states, scheduling, and bus access restrictions.
* APU audio sampling, mixing, and host audio-output buffering.
* Boot ROM mapping, optional user-provided boot ROMs, and initial post-boot state.
* Save-state file serialization formats.
* Game Boy Color machine model and speed control (CGB boundary extension).
* Headless trace logs, instruction dumping, and debugger interface contracts.
