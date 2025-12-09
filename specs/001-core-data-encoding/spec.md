# Feature Specification: Core Data Structures

**Feature Branch**: `001-core-data-encoding`
**Created**: 2025-12-09
**Status**: Draft
**Input**: User description: "#file:smartmuv-core_detail.md"

## Clarifications

### Session 2025-12-09
- Q: How should the system handle unknown or unsupported Solidity types during parsing? → A: **Strict Failure** - Return a specific error (e.g., `UnsupportedType`) immediately; do not create a placeholder type.
- Q: How should the system handle recursive types (e.g., structs containing arrays of themselves)? → A: **Boxed Indirection** - Use `Box<T>` for recursive variants in the `Type` enum to enable safe nesting.
- Q: How should the system prevent stack overflows from deeply nested types during serialization? → A: **Enforce Depth Limit** - Reject types nested deeper than a fixed limit (e.g., 64 levels) during parsing/construction.
- Q: Which library should be used for 256-bit integer arithmetic (U256)? → A: **alloy_primitives** - Use `alloy_primitives::U256` for modern standard compliance and performance.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Define Solidity Type System (Priority: P1)

As a core developer, I need a comprehensive type system that can represent all Solidity data types (elementary, mappings, arrays, structs) so that other modules can accurately process contract data.

**Why this priority**: This is the foundation for all other modules (parser, layout, analysis). Without types, we cannot represent contract state.

**Independent Test**: Can be tested by creating instances of complex nested types (e.g., a mapping containing an array of structs) and verifying they hold the correct structure and properties.

**Acceptance Scenarios**:

1. **Given** a Solidity `uint256` type, **When** represented in the system, **Then** it should be identified as an elementary type with a size of 32 bytes.
2. **Given** a Solidity `mapping(address => uint)` type, **When** represented, **Then** it should be identified as a mapping type containing key and value types.
3. **Given** a recursive struct definition, **When** represented, **Then** the structure should correctly link to its members without infinite recursion issues during processing.

---

### User Story 2 - Contract Intermediate Representation (Priority: P1)

As a parser developer, I need a contract intermediate representation (IR) to store the parsed result of a Solidity contract, including its inheritance chain and state variables.

**Why this priority**: The parser needs a target structure to output data to, which serves as input for the layout engine.

**Independent Test**: Can be tested by populating a contract IR object with mock data simulating a parsed contract and verifying all fields are accessible.

**Acceptance Scenarios**:

1. **Given** a contract with inheritance, **When** stored in the IR, **Then** the inheritance information should preserve the linearization order.
2. **Given** state variables, **When** stored, **Then** they should retain their definition source (contract name) and immutability flags.

---

### User Story 3 - Storage Layout Definition (Priority: P1)

As a layout engine developer, I need storage layout structures to precisely define where each variable is stored in the EVM.

**Why this priority**: Essential for the core value proposition of Smartmuv (state extraction).

**Independent Test**: Can be tested by manually defining a layout map and verifying it can be serialized and deserialized.

**Acceptance Scenarios**:

1. **Given** a variable at slot 0, offset 0, **When** represented in the layout, **Then** it should store these values correctly.
2. **Given** a dynamic array, **When** represented, **Then** it should have a reference to its dynamic slot base.

---

### User Story 4 - Key Source Analysis Structures (Priority: P2)

As an analysis developer, I need structures to represent the results of static analysis for mapping keys, including their origins.

**Why this priority**: Required for the advanced feature of recovering mapping keys from transaction history.

**Independent Test**: Can be tested by creating key source objects and verifying they carry the necessary payload (e.g., function argument index).

**Acceptance Scenarios**:

1. **Given** a key derived from a function argument, **When** represented, **Then** it should be identified as a function argument source.
2. **Given** a hardcoded key, **When** represented, **Then** it should be identified as a constant source with the specific bytes.

### Edge Cases

- **Recursive Types**: The system MUST use boxed indirection (`Box<T>`) for recursive type variants.
- **Nesting Depth**: The system MUST enforce a maximum nesting depth (e.g., 64) for types to prevent stack overflows, returning an error if exceeded.
- **Unknown Types**: The system MUST return a specific error (e.g., `UnsupportedType`) immediately when encountering an unrecognized type. It MUST NOT create a "partial" or "unknown" type variant.
- **Large Data**: How does the system handle extremely large contract definitions? Serialization should be efficient.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: The system MUST define a type system supporting Elementary, Mapping, Array, Struct, DynamicBytes, DynamicString, and UserDefinedValueType.
- **FR-002**: The system MUST define a Contract IR containing name, inheritance info, state variables, functions, and constructor.
- **FR-003**: The system MUST define Storage Layout mapping variable names to storage locations (slot, offset, size).
- **FR-004**: The system MUST define Key Source tracking for data origins (Constant, FunctionArgument, EnvVar, EventLog, OneOf, Unknown).
- **FR-005**: All core data structures MUST support serialization and deserialization to enable cross-module communication.
- **FR-006**: The system MUST define a unified Error type and Result alias for consistent error handling.
- **FR-007**: The system MUST define Source Location to track file IDs and byte ranges for error reporting.
- **FR-008**: The system MUST use `alloy_primitives::U256` for all 256-bit integer representations to ensure ecosystem compatibility.

### Success Criteria

- **SC-001**: All defined data structures can be serialized to JSON and deserialized back without data loss.
- **SC-002**: The type system can represent 100% of standard Solidity types.
- **SC-003**: The Contract IR can represent complex inheritance hierarchies (e.g., diamond inheritance) correctly.

### Key Entities *(include if feature involves data)*

- **Type**: Represents Solidity types with EVM layout properties.
- **ContractIR**: Represents a parsed contract's semantic structure.
- **StorageLayout**: Represents the calculated EVM storage map.
- **KeySource**: Represents the origin of a mapping key.
