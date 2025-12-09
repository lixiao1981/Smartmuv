---
description: "Task list for Smartmuv Parser implementation"
---

# Tasks: Smartmuv Parser Implementation

**Input**: Design documents from `/specs/002-smartmuv-parser/`
**Prerequisites**: plan.md, spec.md, research.md, data-model.md, contracts/

**Tests**: Tests are included as requested in the spec (Independent Tests).

**Organization**: Tasks are grouped by user story to enable independent implementation and testing of each story.

## Format: `[ID] [P?] [Story] Description`

- **[P]**: Can run in parallel (different files, no dependencies)
- **[Story]**: Which user story this task belongs to (e.g., US1, US2, US3)
- Include exact file paths in descriptions

## Phase 1: Setup (Shared Infrastructure)

**Purpose**: Project initialization and basic structure

- [X] T001 Create crate directory and Cargo.toml in crates/smartmuv-parser/Cargo.toml
- [X] T002 [P] Create module structure (lib.rs, error.rs, context.rs, mapper.rs, converter.rs, utils.rs) in crates/smartmuv-parser/src/
- [X] T003 Add dependencies (smartmuv-core, solang-parser, thiserror, tracing, itertools, alloy-primitives) to crates/smartmuv-parser/Cargo.toml

---

## Phase 2: Foundational (Blocking Prerequisites)

**Purpose**: Core infrastructure that MUST be complete before ANY user story can be implemented

**⚠️ CRITICAL**: No user story work can begin until this phase is complete

- [X] T004 Define ParserError enum in crates/smartmuv-parser/src/error.rs
- [X] T005 [P] Define Symbol enum and ParsingContext struct in crates/smartmuv-parser/src/context.rs
- [X] T006 Implement ParsingContext::resolve_type method in crates/smartmuv-parser/src/context.rs
- [X] T007 [P] Implement basic TypeMapper struct in crates/smartmuv-parser/src/mapper.rs
- [X] T008 Define ParserConfig struct with recursion_limit and import_resolver in crates/smartmuv-parser/src/lib.rs
- [X] T009 Define ImportResolver trait in crates/smartmuv-parser/src/lib.rs

**Checkpoint**: Foundation ready - user story implementation can now begin in parallel

---

## Phase 3: User Story 1 - Parse Solidity Source to IR (Priority: P1) 🎯 MVP

**Goal**: Parse a Solidity source file so that I can get a structured ContractIR for further analysis.

**Independent Test**: Can be tested by feeding a valid Solidity file and checking the output ContractIR structure.

### Tests for User Story 1

- [X] T010 [P] [US1] Create test file tests/parser_test.rs with basic contract parsing test case

### Implementation for User Story 1

- [X] T011 [US1] Implement TypeMapper::convert for primitive types in crates/smartmuv-parser/src/mapper.rs
- [X] T012 [US1] Implement TypeMapper::convert for arrays and mappings in crates/smartmuv-parser/src/mapper.rs
- [X] T013 [US1] Implement SourceParser::collect_symbols (Pass 1) in crates/smartmuv-parser/src/converter.rs
- [X] T014 [US1] Implement SourceParser::convert_contract (Pass 2) in crates/smartmuv-parser/src/converter.rs
- [X] T015 [US1] Implement SourceParser::parse_str entry point in crates/smartmuv-parser/src/converter.rs
- [X] T016 [US1] Export SourceParser in crates/smartmuv-parser/src/lib.rs
- [X] T017 [US1] Implement default ImportResolver (NoOp or FileSystem) in crates/smartmuv-parser/src/utils.rs

**Checkpoint**: At this point, User Story 1 should be fully functional and testable independently

---

## Phase 4: User Story 2 - Handle Invalid Solidity Code (Priority: P2)

**Goal**: Receive clear error messages when Solidity code is invalid.

**Independent Test**: Feed invalid Solidity code and check error output.

### Tests for User Story 2

- [X] T018 [P] [US2] Add test case for syntax error in tests/parser_test.rs
- [X] T019 [P] [US2] Add test case for undefined type error in tests/parser_test.rs

### Implementation for User Story 2

- [X] T020 [US2] Map solang-parser diagnostics to ParserError::SyntaxError in crates/smartmuv-parser/src/converter.rs
- [X] T021 [US2] Return ParserError::UndefinedType in TypeMapper when symbol not found in crates/smartmuv-parser/src/mapper.rs
- [X] T022 [US2] Implement Display trait for ParserError to ensure readable error messages in crates/smartmuv-parser/src/error.rs
- [X] T023 [US2] Implement "Best Effort" fallback for unresolved types (log warning, return bytes) in crates/smartmuv-parser/src/mapper.rs

**Checkpoint**: At this point, User Stories 1 AND 2 should both work independently

---

## Phase 5: User Story 3 - Prevent Recursion Limits (Priority: P3)

**Goal**: Reject deeply nested types to prevent stack overflows.

**Independent Test**: Feed a Solidity file with deeply nested types (e.g., > 64 levels).

### Tests for User Story 3

- [X] T024 [P] [US3] Add test case for deep recursion in tests/parser_test.rs

### Implementation for User Story 3

- [X] T025 [US3] Add recursion depth check to TypeMapper::convert in crates/smartmuv-parser/src/mapper.rs
- [X] T026 [US3] Enforce recursion limit from ParserConfig in crates/smartmuv-parser/src/mapper.rs

**Checkpoint**: All user stories complete

---

## Phase 6: Polish & Cross-Cutting Concerns

**Purpose**: Final cleanup, documentation, and integration

- [X] T027 Add documentation comments to public API in crates/smartmuv-parser/src/lib.rs
- [X] T028 Run cargo clippy and fix warnings in crates/smartmuv-parser/
- [X] T029 Verify all tests pass with cargo test -p smartmuv-parser

## Dependencies

1. **Setup** (T001-T003) -> **Foundational** (T004-T009)
2. **Foundational** -> **US1** (T010-T017)
3. **US1** -> **US2** (T018-T023)
4. **US2** -> **US3** (T024-T026)
5. **US3** -> **Polish** (T027-T029)

## Implementation Strategy

1. **MVP First**: Focus on getting US1 working perfectly first. This provides the core value.
2. **Incremental Error Handling**: Add robust error handling (US2) once the happy path works.
3. **Safety Last**: Add recursion limits (US3) as a safety layer on top of working code.
