# Feature Specification: SmartMuv Analysis Module

**Feature Branch**: `006-smartmuv-analysis`
**Created**: 2025-12-10
**Status**: Draft
**Input**: User description: "Implement smartmuv-analysis module as defined in docs/smartmuv-analysis-module.md"

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Core Contract Analysis (Priority: P1)

As a developer using the SmartMuv CLI or API, I want to analyze a single smart contract's intermediate representation (IR) so that I can extract storage access patterns and mapping keys.

**Why this priority**: This is the fundamental capability of the analysis engine. Without this, no downstream analysis is possible.

**Independent Test**: Can be tested by feeding a parsed `ContractIR` into the analysis engine and verifying the output contains expected mappings and keys.

**Acceptance Scenarios**:

1. **Given** a `ContractIR` for a contract with a simple mapping `mapping(address => uint) balances`, **When** the contract is analyzed, **Then** the result identifies the `balances` mapping and its key type as `address`.
2. **Given** a contract function that writes to `balances[msg.sender]`, **When** analyzed, **Then** the result includes a `KeyInfo` indicating the key source is `TransactionSender`.
3. **Given** a contract with complex control flow (loops, if/else), **When** analyzed, **Then** the CFG is correctly traversed and all reachable mapping writes are detected.

---

### User Story 2 - Batch Analysis with Configuration (Priority: P2)

As a system operator, I want to run analysis on multiple contracts in parallel with configurable timeouts and limits, so that I can process large datasets efficiently.

**Why this priority**: Essential for the "full network analysis" goal of SmartMuv.

**Independent Test**: Run batch analysis with a set of contracts and verify parallel execution (via logs or timing) and adherence to timeouts.

**Acceptance Scenarios**:

1. **Given** a list of 100 contracts and `parallel: true` config, **When** batch analysis is triggered, **Then** the analysis completes faster than serial execution (on multi-core machine).
2. **Given** a contract with an infinite loop or very complex logic, **When** analyzed with a timeout set, **Then** the analysis terminates gracefully for that function and reports a timeout error, while continuing with others.

---

### User Story 3 - Key Backtracking for Data Flow (Priority: P1)

As a security researcher, I want to know where a mapping key comes from (e.g., user input, storage, constant), so that I can assess the control a user has over storage writes.

**Why this priority**: Critical for vulnerability detection (e.g., arbitrary storage overwrite).

**Independent Test**: Analyze contracts with known data flow patterns (e.g., passing a param to a mapping index) and verify key source output.

**Acceptance Scenarios**:

1. **Given** `mapping[arg1] = value`, **When** analyzed, **Then** key source is identified as `FunctionParameter`.
2. **Given** `mapping[SLOAD(x)] = value`, **When** analyzed, **Then** key source is identified as `FromStorage`.
3. **Given** a key derived from a conditional assignment (Phi node), **When** analyzed, **Then** all potential sources are listed in the result.

### Edge Cases

- What happens when the analysis exceeds the configured timeout?
- How does the system handle infinite recursion in the control flow graph?
- What happens when the backtracking depth limit is reached?
- How does the system handle malformed or incomplete ContractIR?

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: The system MUST provide an analysis interface that accepts configuration and supports single and batch contract analysis. For batch analysis, the system MUST preserve the order of results to match the input order (1:1 correspondence).
- **FR-002**: The system MUST construct a Control Flow Graph (CFG) from the intermediate representation, supporting standard control structures (Jump, Branch, Return, Revert).
- **FR-003**: The system MUST perform Reaching Definitions Analysis on the CFG to track variable definitions.
- **FR-004**: The system MUST identify mapping write operations and backtrack data flow to determine the origin of keys (Sender, Param, Constant, Storage). If the backtracking depth limit is reached, the system MUST return a `KeySource::Unknown` entry with a low confidence score.
- **FR-005**: The system MUST produce analysis results containing mapping and key information, compatible with core data models.
- **FR-006**: The system MUST support configuration for parallel execution, timeouts, and analysis depth.
- **FR-007**: The system MUST handle analysis errors (e.g., timeouts, depth exceeded) gracefully. If a specific function fails or times out, the system MUST return valid results for other functions in the contract and include an error entry for the failed function.
- **FR-008**: The system SHOULD support an optimized analysis mode (e.g., Sparse RDA) to restrict analysis to relevant variables.

### Key Entities

- **Analysis Engine**: The main component orchestrating the analysis pipeline.
- **Control Flow Graph (CFG)**: Directed graph representing function execution paths.
- **Data Flow State**: Contains data flow information (reaching definitions) for each basic block.
- **Key Approximation**: Structured result describing the origin and confidence of a mapping key.
- **Analysis Result**: The final output object aggregating findings for a contract.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: Analysis of a standard ERC20 contract completes in under 100ms (single thread).
- **SC-002**: CFG construction correctly handles 100% of standard Solidity control flow structures (if, for, while, do-while).
- **SC-003**: Key backtracking correctly identifies `msg.sender` as the key source in >95% of standard "allowance/balance" mapping patterns.
- **SC-004**: The system can process a batch of 1000 contracts without memory leaks or panics.
- **SC-005**: Analysis results utilize existing core data models without duplication.

## Assumptions

- `smartmuv-parser` provides valid `ContractIR`.
- `smartmuv-core` types are stable enough to be relied upon.
- Initial implementation targets Source/IR analysis; Bytecode/EVM analysis is a future enhancement (v0.2).
- Symbolic execution is out of scope for the initial v0.1 release.

## Clarifications

### Session 2025-12-10

- Q: How should the system handle analysis errors (e.g., timeouts) for a specific function within a contract?
  - A: **Function-Granularity**: Return valid results for successful functions; return an explicit error entry for the specific function that failed.
- Q: What should happen when the key backtracking depth limit is reached?
  - A: **Unknown Source**: Return a `KeySource::Unknown` entry with a specific "DepthExceeded" reason and low confidence score.
- Q: In batch analysis mode (`analyze_many`), what is the expected order of the results?
  - A: **Preserved Order**: The output vector indices correspond exactly to the input vector indices (1st result matches 1st input).

