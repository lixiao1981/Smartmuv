# Feature Specification: Smartmuv Parser Implementation

**Feature Branch**: `002-smartmuv-parser`  
**Created**: 2025-12-09  
**Status**: Draft  
**Input**: User description: "Implement Smartmuv Parser based on docs/Smartmuv_Parser.md"

## Clarifications

### Session 2025-12-09
- Q: Should the parser extract function bodies/signatures for analysis? → A: No, strictly limit `ContractIR` to state variables, types, and inheritance for this MVP (State Vars Only).
- Q: Should the parser handle file imports and multi-file resolution? → A: Yes, implement a file system resolver or callback mechanism to load imported files (Multi-File/Import Resolution).
- Q: How should the parser handle unresolved types (e.g. missing imports)? → A: Treat unresolved types as generic `bytes` or `address` and log a warning (Best Effort).
- Q: Should the recursion depth limit be hardcoded or configurable? → A: Allow the user to specify the recursion limit via configuration (Configurable).
- Q: Where should `ContractIR` and `Type` be defined? → A: Define `ContractIR` and `Type` in the `smartmuv-core` crate to allow sharing without circular dependencies (`smartmuv-core`).

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Parse Solidity Source to IR (Priority: P1)

As a developer or the analysis module, I want to parse a Solidity source file so that I can get a structured Intermediate Representation (IR) for further analysis.

**Why this priority**: This is the core functionality. Without it, no analysis can happen.

**Independent Test**: Can be tested by feeding a valid Solidity file and checking the output IR structure.

**Acceptance Scenarios**:

1. **Given** a valid Solidity file with a contract and state variables, **When** parsed, **Then** a Contract IR is returned with correct name and state variables.
2. **Given** a Solidity file with structs and enums, **When** parsed, **Then** the IR correctly reflects these types.
3. **Given** a Solidity file with a contract inheriting from others, **When** parsed, **Then** the IR correctly lists the inheritance.

---

### User Story 2 - Handle Invalid Solidity Code (Priority: P2)

As a user, I want to receive clear error messages when my Solidity code is invalid so that I can fix it.

**Why this priority**: Essential for usability and robustness.

**Independent Test**: Feed invalid Solidity code and check error output.

**Acceptance Scenarios**:

1. **Given** a Solidity file with syntax errors, **When** parsed, **Then** a syntax error is returned with details.
2. **Given** a Solidity file with undefined types, **When** parsed, **Then** an undefined type error is returned.

---

### User Story 3 - Prevent Recursion Limits (Priority: P3)

As a system administrator, I want the parser to reject deeply nested types to prevent stack overflows or excessive resource usage.

**Why this priority**: Security and stability.

**Independent Test**: Feed a Solidity file with deeply nested types (e.g., > 64 levels).

**Acceptance Scenarios**:

1. **Given** a Solidity file with type nesting depth > 64, **When** parsed, **Then** a recursion limit error is returned.

### Edge Cases

- What happens when a contract inherits from multiple contracts? (Should be handled by inheritance field)
- What happens when a struct is defined after it is used? (Should be handled by multi-pass parsing)
- What happens when an unsupported Solidity feature is encountered? (Should return unsupported feature error)

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: System MUST parse Solidity source code into an abstract syntax tree.
- **FR-002**: System MUST resolve user-defined types (Structs, Enums) using a symbol table.
- **FR-003**: System MUST support multi-pass parsing to handle forward references of types.
- **FR-004**: System MUST convert Solidity AST types to the corresponding `smartmuv-core::types::Type` enum variants.
    - **Acceptance Criteria**:
        - `uint256` maps to `Type::Uint(256)`.
        - `address` maps to `Type::Address`.
        - `mapping(address => uint)` maps to `Type::Mapping(Box<Type::Address>, Box<Type::Uint(256)>)`.
        - Unresolved user-defined types map to `Type::Bytes` (as per FR-011).
- **FR-005**: System MUST generate a valid `smartmuv-core::ir::ContractIR` struct containing contract name, inheritance, and state variables.
- **FR-006**: System MUST validate type recursion depth against a configurable limit (default 64).
- **FR-007**: System MUST return unified errors for syntax, undefined types, and recursion limits.
- **FR-008**: System MUST ignore non-state-affecting elements like Modifiers, Pragmas, and Imports (after resolution).
- **FR-009**: System MUST NOT extract function bodies or signatures in this version.
- **FR-010**: System MUST resolve imports by loading referenced files via a configurable resolver mechanism.
- **FR-011**: System MUST treat unresolved types as a generic fallback type (e.g., `bytes`) and log a warning instead of failing.

### Key Entities *(include if feature involves data)*

- **Contract IR**: Represents a parsed contract with its state variables and inheritance.
- **Type**: Represents the data type of a variable (Primitive, Struct, Enum, Mapping, Array).
- **Symbol Table**: Holds the context for type resolution.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: Parser successfully converts 100% of valid supported Solidity constructs to Contract IR.
- **SC-002**: Parser rejects invalid Solidity code with specific error types (Syntax, Undefined, Recursion) in 100% of test cases.
- **SC-003**: Parser handles forward references of types correctly in all cases.
- **SC-004**: Parser enforces recursion limit of 64 levels.
