# Feature Specification: SmartMuv-EVM Storage Optimization

**Feature Branch**: `005-evm-storage-opt`  
**Created**: 2025-12-10  
**Status**: Draft  
**Input**: User description: "SmartMuv-EVM Storage Optimization"

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Analyze Storage Access Patterns (Priority: P1)

As a smart contract developer, I want to analyze the storage access patterns of my contract during execution so that I can identify hot and cold storage slots.

**Why this priority**: This is the foundation for any optimization. Without accurate access data, we cannot make informed decisions about storage layout.

**Independent Test**: Can be tested by running the `StorageSniffer` against a set of transactions and verifying that the generated heatmap accurately reflects the storage accesses (SLOAD/SSTORE) that occurred.

**Acceptance Scenarios**:

1. **Given** a Solidity contract with known storage operations, **When** I run the analysis tool with a transaction trace, **Then** the system produces a report listing all accessed slots, their access frequency, and access type (read/write).
2. **Given** a contract using `DELEGATECALL`, **When** I run the analysis, **Then** the storage accesses are correctly attributed to the context owner (the calling contract), not the implementation contract.
3. **Given** a contract with no storage operations, **When** I run the analysis, **Then** the report shows zero storage activity.

---

### User Story 2 - Generate Optimized Storage Layout (Priority: P1)

As a smart contract developer, I want to generate an optimized storage layout based on access frequency and variable size so that I can minimize gas costs.

**Why this priority**: This is the core value proposition. It translates the analysis data into actionable optimizations.

**Independent Test**: Can be tested by feeding a mock storage profile and variable list into the `StaticSlotPacker` and verifying that the output layout packs high-frequency variables together and respects size constraints.

**Acceptance Scenarios**:

1. **Given** a list of variables with access frequencies and sizes, **When** I run the optimizer, **Then** it produces a new layout where frequently accessed variables are packed into the same slots where possible.
2. **Given** a set of variables that exceed 256 bits when combined, **When** I run the optimizer, **Then** it correctly splits them across multiple slots.
3. **Given** variables with specific alignment requirements, **When** I run the optimizer, **Then** the new layout respects these alignment constraints.

---

### User Story 3 - Handle Proxy Contracts Safely (Priority: P2)

As a developer of upgradeable contracts, I want the optimization to respect existing storage layouts so that I don't corrupt state during an upgrade.

**Why this priority**: Critical for safety in the most common enterprise use case (proxies).

**Independent Test**: Can be tested by providing an existing layout file and a list of new variables, then verifying that the old variables remain in their original slots.

**Acceptance Scenarios**:

1. **Given** an existing storage layout and new variables, **When** I run the optimizer in "incremental" mode, **Then** the existing variables retain their slot indices.
2. **Given** an existing layout, **When** I run the optimizer, **Then** new variables are packed into remaining space or new slots without overwriting existing data.

### Edge Cases

- **Inline Assembly**: If the contract uses inline assembly to access specific slots (e.g., `sload(0)`), the optimizer must detect this and mark those slots as unmovable.
- **Hash Collisions**: The system must ensure that reordered variables do not end up with colliding storage slot indices (though rare for sequential slots, critical for mappings).
- **Complex Types**: Mappings and dynamic arrays must be handled correctly, typically by assigning them a base slot that doesn't conflict with others.

## Clarifications

### Session 2025-12-10
- Q: How should the tool accept input? (Source vs JSON) -> A: Support both source parsing and JSON input.
- Q: How should dynamic types (mappings/arrays) be handled during reordering? -> A: Conservative mode: Do not reorder dynamic types; keep them fixed and only pack primitives around them.
- Q: How should the tool ingest transaction traces? -> A: Parse standard JSON-RPC trace outputs (e.g., `debug_traceTransaction`).
- Q: What format should be used for configuration and output files? -> A: JSON (Standard).

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: The system MUST intercept and record all `SLOAD` and `SSTORE` operations during EVM execution.
- **FR-002**: The system MUST track the context of storage operations to handle `DELEGATECALL` correctly.
- **FR-003**: The system MUST calculate access frequency and identify "hot" vs "cold" slots based on EIP-2929 rules.
- **FR-004**: The system MUST accept input either as raw Solidity source code (parsed internally) OR as a pre-processed JSON variable list.
- **FR-005**: The system MUST generate a new storage layout that minimizes expected gas cost based on the "Weighted Bin Packing" model.
- **FR-006**: The system MUST support an "incremental" mode that locks specified variables to their current slots.
- **FR-007**: The system MUST detect inline assembly blocks that reference storage slots and exclude those slots from reordering.
- **FR-008**: The system MUST output the optimized layout in a machine-readable format (e.g., JSON) suitable for source code refactoring tools.
- **FR-009**: The system MUST NOT reorder dynamic types (mappings, dynamic arrays) and MUST treat their base slots as fixed anchors in the layout.
- **FR-010**: The system MUST support parsing of standard JSON-RPC trace formats (e.g., `debug_traceTransaction`) to populate the storage profile.
- **FR-011**: The system MUST use JSON for all configuration files (e.g., optimization options) and output reports.

### Key Entities

- **Storage Profile**: A collection of data describing how a contract's storage was accessed during a set of transactions. Includes `SlotTrace`s.
- **Slot Trace**: Detailed record for a single storage slot, including key, access count, read/write patterns, and value changes.
- **Optimization Target**: A representation of a state variable to be optimized, including its ID, bit size, alignment, and access frequency.
- **Packed Slot**: A proposed storage slot in the optimized layout, containing one or more variables.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: Gas cost for storage-heavy operations (e.g., DAO voting, staking) is reduced by at least 10% in benchmark scenarios.
- **SC-002**: The analysis phase (StorageSniffer) introduces no more than 20% overhead to EVM execution time.
- **SC-003**: The optimization algorithm (StaticSlotPacker) completes within 1 second for contracts with up to 500 state variables.
- **SC-004**: 100% of generated layouts are free from storage slot collisions.
