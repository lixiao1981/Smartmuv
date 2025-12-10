# Feature Specification: Advanced Parser Features

**Feature Branch**: `002-parser-advanced`
**Created**: 2025-12-09
**Status**: Draft
**Input**: `docs/Smartmuv_Parser.md` and previous MVP implementation.

## Context

The MVP parser (`001-smartmuv-parser`) successfully handles state variables, basic types, and simple inheritance. This feature aims to extend the parser to support more complex Solidity constructs required for deep analysis.

## User Scenarios & Testing

### User Story 1 - Parse Function Definitions (Priority: P1)

As an analyzer, I need to know the functions defined in a contract, including their signatures, visibility, and mutability, so that I can analyze their behavior (in future steps).

**Acceptance Criteria**:
1.  **Given** a contract with functions, **When** parsed, **Then** `ContractIR.functions` is populated.
2.  Function name, visibility (public/private/etc), and mutability (pure/view/payable) are correctly extracted.
3.  Input and Output parameters are parsed into `Type`s.
4.  Constructor is parsed into `ContractIR.constructor`.

### User Story 2 - Resolve Imports (Priority: P2)

As a user, I want to parse contracts that import other files (e.g., OpenZeppelin libraries) so that I don't get "Undefined Type" errors.

**Acceptance Criteria**:
1.  **Given** a Solidity file importing another local file, **When** parsed with `FileSystemImportResolver`, **Then** the imported file is loaded and symbols are resolved.
2.  **Given** a missing import, **When** parsed, **Then** a clear `ImportError` is returned (or warning if best-effort).

### User Story 3 - Scoped Symbol Resolution (Priority: P3)

As a developer, I want the parser to correctly handle name shadowing and nested scopes (e.g., struct defined inside a contract vs global).

**Acceptance Criteria**:
1.  **Given** a struct defined inside a contract, **When** used within that contract, **Then** it resolves correctly.
2.  **Given** a struct defined globally, **When** used, **Then** it resolves correctly.

## Requirements

### Functional Requirements

-   **FR-001**: System MUST parse function signatures into `smartmuv-core::ir::FunctionIR`.
-   **FR-002**: System MUST parse constructor definition into `smartmuv-core::ir::FunctionIR`.
-   **FR-003**: System MUST implement `FileSystemImportResolver` to read files from disk.
-   **FR-004**: System MUST recursively parse imported files to populate the symbol table.
-   **FR-005**: System MUST support scoped symbol resolution (Global -> Contract).
-   **FR-006**: System MUST parse Event definitions (optional, but useful for completeness).
-   **FR-007**: System MUST parse Custom Error definitions.

### Out of Scope (for this iteration)

-   **Function Body Analysis**: We will parse the *existence* of the body block, but we will NOT yet convert statements into a CFG or detailed IR. That is a separate "Analysis" feature.
-   **Complex Inheritance Linearization**: We will list base contracts, but C3 linearization calculation is deferred.

## Success Criteria

-   **SC-001**: Can parse a standard ERC20 contract (including imports and functions) without errors.
-   **SC-002**: `ContractIR` contains full function lists with correct types.
