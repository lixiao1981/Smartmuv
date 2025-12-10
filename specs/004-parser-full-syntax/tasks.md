# Tasks: Advanced Parser & Semantic Analysis

**Feature**: `004-parser-full-syntax`
**Status**: Completed
**Spec**: `specs/004-parser-full-syntax/spec.md`

## Phase 1: Setup
*Goal: Initialize the parser crate and dependencies.*

- [x] T001 Setup `smartmuv-parser` crate dependencies (add `solang-parser`, `smartmuv-core`) in `crates/smartmuv-parser/Cargo.toml`

## Phase 2: Foundational
*Goal: Define Core IR structures and Type System extensions required for full syntax support. These are blocking prerequisites.*

- [x] T002 [P] Define `Statement` enum (Block, If, While, Return, etc.) in `crates/smartmuv-core/src/ir.rs`
- [x] T003 [P] Define `Expression` enum (Binary, Unary, Call, etc.) in `crates/smartmuv-core/src/ir.rs`
- [x] T004 [P] Define `SymbolTable`, `Scope`, and `Symbol` structs in `crates/smartmuv-core/src/analysis.rs`
- [x] T005 [P] Define `Type` enum extensions (Struct, Enum, UserDefined) in `crates/smartmuv-core/src/types.rs`
- [x] T006 [P] Define `SolanaAnnotation` struct in `crates/smartmuv-core/src/ir.rs`

## Phase 3: Parse Full Function Bodies (User Story 1)
*Goal: Implement the conversion from Solang Parse Tree (PT) to Smartmuv IR for all statements and expressions.*

- [x] T007 [US1] Implement `Statement` conversion (PT -> IR) in `crates/smartmuv-parser/src/converter.rs`
- [x] T008 [US1] Implement `Expression` conversion (PT -> IR) in `crates/smartmuv-parser/src/converter.rs`
- [x] T009 [US1] Update `Parser::parse` to process function bodies in `crates/smartmuv-parser/src/lib.rs`
- [x] T010 [US1] Add unit tests for control structures parsing in `crates/smartmuv-parser/tests/parser_test.rs`

## Phase 4: Semantic Analysis & Symbol Resolution (User Story 2)
*Goal: Implement multi-pass analysis to resolve symbols and types, collecting all errors.*

- [x] T011 [US2] Create `Analyzer` struct and `AnalysisResult` in `crates/smartmuv-parser/src/analyzer.rs`
- [x] T012 [US2] Implement Pass 1: Discovery (collect types into Symbol Table) in `crates/smartmuv-parser/src/analyzer.rs`
- [x] T013 [US2] Implement Pass 2: Resolution (resolve function signatures and type definitions) in `crates/smartmuv-parser/src/analyzer.rs`
- [x] T014 [US2] Implement Pass 3: Body Analysis (resolve variable references) in `crates/smartmuv-parser/src/analyzer.rs`
- [x] T015 [US2] Implement "Collect All Errors" logic (accumulate instead of fail-fast) in `crates/smartmuv-parser/src/analyzer.rs`
- [x] T016 [US2] Add unit tests for symbol resolution and scoping in `crates/smartmuv-parser/tests/analyzer_test.rs`

## Phase 5: Solana Specific Annotations (User Story 3)
*Goal: Extract and attach Solana-specific metadata from doc comments.*

- [x] T017 [US3] Implement `DocCommentParser` for `@payer`, `@space`, and `@seed` in `crates/smartmuv-parser/src/comments.rs`
- [x] T018 [US3] Integrate annotation extraction into `converter.rs` in `crates/smartmuv-parser/src/converter.rs`
- [x] T019 [US3] Add tests for annotation extraction in `crates/smartmuv-parser/tests/annotations_test.rs`

## Phase 6: Yul Assembly Support (User Story 4)
*Goal: Parse inline assembly blocks as opaque AST nodes.*

- [x] T020 [US4] Ensure `Statement::Assembly` variant exists in `crates/smartmuv-core/src/ir.rs`
- [x] T021 [US4] Implement `YulBlock` conversion (opaque copy) in `crates/smartmuv-parser/src/converter.rs`
- [x] T022 [US4] Add tests for assembly block parsing in `crates/smartmuv-parser/tests/yul_test.rs`

## Phase 7: Polish & Cross-Cutting
*Goal: Final review and cleanup.*

- [x] T023 Review and refine error messages for clarity in `crates/smartmuv-parser/src/analyzer.rs`
- [x] T024 Ensure all `TODO`s and temporary code are handled across crates

## Dependencies

- **Phase 2** blocks **Phase 3, 4, 5, 6** (Core types needed for everything)
- **Phase 3** blocks **Phase 4** (Need IR to analyze)
- **Phase 5** and **Phase 6** can be done in parallel with **Phase 4**

## Implementation Strategy

1.  **MVP (Phase 1-3)**: Get the parser working for full function bodies. This allows basic syntax validation.
2.  **Intelligence (Phase 4)**: Add the "brain" (analyzer) to understand what the code means.
3.  **Specialization (Phase 5-6)**: Add Solana specifics and advanced features (Yul).
