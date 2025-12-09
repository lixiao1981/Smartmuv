# Smartmuv

Smartmuv is a high-performance, secure blockchain infrastructure project written in Rust.

## 🚀 Project Structure

This project is organized as a Cargo Workspace:

- **`crates/smartmuv-core`**: The core library containing the business logic, adhering to strict security and correctness standards.
- **`crates/smartmuv-cli`**: The command-line interface application.
- **`tests/`**: Integration tests.
- **`benches/`**: Performance benchmarks.
- **`docs/`**: Project documentation and coding guides.

## 🛠️ Prerequisites

- **Rust**: Version **1.75** or higher is required.
- **Toolchain**: The project uses a `rust-toolchain.toml` to ensure the correct version is used.

## 📦 Build & Run

### Build
```bash
cargo build --release
```

### Run CLI
```bash
cargo run -p smartmuv-cli --release
```

### Test
Run all tests across the workspace:
```bash
cargo test --all-features
```

### Check Code Quality
Ensure your code meets the project standards:
```bash
cargo fmt --all -- --check
cargo clippy --all-targets --all-features -- -D warnings
```

## 📖 Coding Guidelines

We follow strict coding guidelines to ensure safety and maintainability. Please refer to [Smartmuv Coder Guide](docs/smartmuv_coder_guide.md) for detailed instructions.

### Core Principles
1.  **Safety First**: Prevent overflows and security vulnerabilities.
2.  **Correctness**: Accurate static analysis is paramount.
3.  **Clarity**: Code must be readable and maintainable.
4.  **Performance**: Optimize without sacrificing safety or clarity.

## 🤝 Contributing

Please ensure all PRs pass the formatting, clippy, and test checks before submitting.
