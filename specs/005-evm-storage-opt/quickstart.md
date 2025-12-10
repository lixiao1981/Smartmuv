# Quickstart: SmartMuv-EVM Storage Optimization

## Installation

Add the crate to your project (once published) or use the CLI.

```bash
cargo install --path crates/smartmuv-evm
```

## Usage

### 1. Analyze Storage Access

Run the sniffer against a set of transactions (e.g., from a JSON-RPC trace or a local test run).

```bash
# Assuming you have a transaction trace file or a script to drive execution
smartmuv-evm analyze --rpc http://localhost:8545 --tx-hash 0x... --output analysis.json
```

*Note: The CLI integration for running transactions is TBD. For now, the library is intended to be used within a Rust test harness using `revm`.*

**Library Usage:**

```rust
use smartmuv_evm::sniffer::StorageSniffer;
use revm::Evm;

let mut evm = Evm::builder()
    .with_external_context(StorageSniffer::new())
    .build();

// Run transactions...
evm.transact().unwrap();

// Get report
let report = evm.context.external.generate_report();
```

### 2. Optimize Layout

Feed the analysis report and your variable definitions into the optimizer.

```bash
smartmuv-evm optimize --analysis analysis.json --variables variables.json --output layout.json
```

### 3. Apply Changes

Manually update your Solidity code to match the new layout order in `layout.json`.
(Automated refactoring is a future feature).
