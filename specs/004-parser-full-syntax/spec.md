# Feature Specification: Advanced Parser & Semantic Analysis

**Feature Branch**: `004-parser-full-syntax`
**Created**: 2025-12-09
**Status**: Draft
**Input**: User description: "Implement full Solidity syntax parsing, Semantic Analysis, and Yul support based on Solang architecture."

## User Scenarios & Testing

### User Story 1 - Parse Full Function Bodies (Priority: P1)

As a developer, I need the parser to correctly process all Solidity statements and expressions within function bodies, so that I can analyze the logic flow of the contract.

**Why this priority**: The MVP only handles function signatures. Without bodies, no behavioral analysis is possible.

**Independent Test**: Can be tested by parsing a contract with complex logic (loops, ifs, calls) and verifying the Internal Representation (IR) contains the structured statements.

**Acceptance Scenarios**:

1. **Given** a contract with `if`, `for`, `while`, and `return` statements, **When** parsed, **Then** the IR reflects these control structures nested correctly.
2. **Given** complex expressions (binary operations, function calls, member access), **When** parsed, **Then** the expression tree is correctly built.
3. **Given** a contract with `try-catch` blocks, **When** parsed, **Then** the error handling structure is captured.

---

### User Story 2 - Semantic Analysis & Symbol Resolution (Priority: P1)

As an analyzer, I need the system to resolve variable references to their declarations and determine types, so that I can understand data flow and dependencies.

**Why this priority**: Parsing gives a syntax tree. Semantic analysis gives meaning (linking `x` to `uint256 x`). Essential for any security or optimization analysis.

**Independent Test**: Can be tested by providing a contract where a function uses state variables and local variables, and verifying the output links usages to definitions.

**Acceptance Scenarios**:

1. **Given** a function accessing a state variable, **When** analyzed, **Then** the reference is resolved to the specific `StateVariable` definition.
2. **Given** a variable shadowing a state variable, **When** analyzed, **Then** the reference resolves to the local variable, not the state variable.
3. **Given** a user-defined struct, **When** used as a type, **Then** the type is resolved to the struct definition.

---

### User Story 3 - Solana Specific Annotations (Priority: P2)

As a Solana developer, I need the parser to recognize `@payer`, `@space`, and `@program_id` annotations, so that I can validate Solana-specific constraints.

**Why this priority**: Critical for the specific target ecosystem (Solana) to handle account management logic.

**Independent Test**: Parse a contract with `@payer(user)` doc comments and verify the annotation is extracted and attached to the relevant field/function.

**Acceptance Scenarios**:

1. **Given** a state variable with `/// @payer(my_account)`, **When** parsed, **Then** the `payer` metadata is associated with the variable.
2. **Given** a contract with `@program_id("...")`, **When** parsed, **Then** the program ID is extracted.

---

### User Story 4 - Yul Assembly Support (Priority: P3)

As an advanced user, I need the parser to handle `assembly { ... }` blocks, so that I don't lose context for low-level optimizations.

**Why this priority**: Used in high-performance contracts, but less common than standard Solidity.

**Independent Test**: Parse a contract with an assembly block and verify the Yul AST is preserved.

**Acceptance Scenarios**:

1. **Given** an `assembly { let x := 1 }` block, **When** parsed, **Then** the Yul AST is included in the function body.

### Edge Cases

- **Circular Dependencies**: How does the system handle recursive struct definitions (e.g., Struct A contains Struct B contains Struct A)?
- **Shadowing**: How does the system resolve a variable name that exists in Global, Contract, and Function scopes simultaneously?
- **Invalid Annotations**: How does the system handle malformed Solana annotations (e.g., `@payer` with no argument)?
- **Assembly Errors**: How does the system handle invalid Yul syntax within a valid Solidity file?

## Requirements

### Functional Requirements

- **FR-001**: System MUST convert all standard Solidity statements (Block, If, While, DoWhile, Continue, Break, Return, Throw, Emit, TryCatch, Revert) into the Internal Representation.
- **FR-002**: System MUST convert all standard Solidity expressions (Binary, Unary, FunctionCall, MemberAccess, IndexAccess, New, Tuple) into the Internal Representation.
- **FR-003**: System MUST support Recursive Structs and Enums in the Type System.
- **FR-004**: System MUST implement a Symbol Table to track identifiers across scopes (Global, Contract, Function, Block).
- **FR-005**: System MUST perform Type Resolution to link usage of types to their definitions.
- **FR-006**: System MUST extract Solana-specific annotations (`@payer`, `@space`, `@seed`) from documentation comments.
- **FR-007**: System MUST parse and represent Yul inline assembly blocks within the IR.
- **FR-008**: System MUST provide source location mappings (file, line, column) for all IR nodes to support LSP features.

### Success Criteria

- **Parsing Completeness**: Able to parse 100% of the syntax in the OpenZeppelin v4 contracts library without error.
- **Resolution Accuracy**: 100% of valid identifier references in a test corpus are correctly linked to their declarations.
- **Solana Support**: Correctly extracts annotations from 100% of test cases containing valid Solana doc-comments.

### Key Entities

- **SymbolTable**: Maps identifiers to `Symbol` definitions within a specific `Scope`.
- **Scope**: Represents a visibility region (Global, Contract, Function, Block).
- **Namespace**: Hierarchical organization of symbols.
- **Type**: Extended type system including UserDefined (Struct, Enum, Contract) and Recursive types.

### Assumptions

- The input Solidity code is syntactically valid (parsing errors are handled by the upstream parser).
- The upstream parser provides a valid Parse Tree (PT) that covers all standard Solidity constructs.

## Clarifications

### Session 2025-12-09
- Q: Should the parser resolve imports and analyze multiple files? → A: **Single File Only**: Analyze only the provided source text. Imports are noted but not recursively parsed/resolved.
- Q: How should the analyzer handle semantic errors? → A: **Collect All Errors**: Continue analyzing the rest of the file even after finding errors, collecting a list of all issues found.
- Q: How should Yul assembly blocks be handled? → A: **Store AST Only**: Parse the assembly block into a Yul AST but do not attempt to resolve variables or check types within it.
