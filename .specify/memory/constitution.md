# Smartmuv Constitution
<- **KeySource**: Represents the origin of a mapping Based on docs/smartmuv_coder_guide.md -->

## Core Principles

### I. Safety First (安全第一)
处理区块链数据，必须避免溢出、越界等安全漏洞，防止资产损失。所有算术运算必须使用 checked 算术或 saturating 算术。

### II. Correctness Priority (正确优先)
静态分析结果必须准确，宁可保守也不可遗漏。

### III. Clarity & Readability (清晰易读)
代码必须易于阅读和维护，复杂逻辑需有充分注释。注释应解释“为什么”而非“做什么”。

### IV. Performance (性能兼顾)
在不牺牲前三者的前提下追求性能优化。热路径代码需通过基准测试验证。

## Development Standards

### Toolchain & Quality Gates
- **Rust Version**: 1.91.1+
- **Formatting**: `cargo fmt --all -- --check`
- **Linting**: `cargo clippy --all-targets --all-features -- -D warnings`
- **Testing**: `cargo test --all-features`
- **Documentation**: `cargo doc --no-deps --document-private-items`

### Architecture & Dependencies
- **Structure**: Cargo Workspace (`crates/`, `tests/`, `benches/`).
- **Core Constraints**: `smartmuv-core` limited to `alloy-primitives`, `serde`, `thiserror`.
- **Async**: `tokio` runtime, `async_trait` macro.
- **No Circular Dependencies**.

### Error Handling
- **Definition**: Use `thiserror` for `SmartmuvError`.
- **Prohibition**: **NO `unwrap` or `expect`** in library code.
- **Logging**: Use `tracing` with structured context.

### Security
- **Arithmetic**: Checked/Saturating arithmetic mandatory.
- **Validation**: All external inputs must be validated for length and content.
- **Dependencies**: Use `cargo deny` to check for vulnerabilities.

## Governance

### Git Workflow
- **Commits**: Conventional Commits format (`<type>(<scope>): <subject>`).
- **Branches**: `main`, `develop`, `feature/*`, `fix/*`.

### Review Standards
- PRs must pass all CI checks.
- Reviews must verify numerical safety, input validation, and test coverage.
