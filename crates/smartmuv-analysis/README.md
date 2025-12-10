# SmartMuv Analysis Module

`smartmuv-analysis` is the static analysis engine for SmartMuv. It performs Control Flow Graph (CFG) construction, Reaching Definitions Analysis (RDA), and data flow backtracking to identify storage access patterns and mapping keys.

## Features

- **Control Flow Graph (CFG)**: Converts Contract IR into a graph representation using `petgraph`.
- **Reaching Definitions Analysis (RDA)**: Computes data flow information to track variable definitions.
- **Key Backtracking**: Traces the source of mapping keys (e.g., `msg.sender`, function parameters, constants).
- **Batch Analysis**: Supports parallel analysis of multiple contracts using `rayon`.

## Installation

Add this crate to your `Cargo.toml`:

```toml
[dependencies]
smartmuv-analysis = { path = "../crates/smartmuv-analysis" }
smartmuv-core = { path = "../crates/smartmuv-core" }
```

## Usage

### 1. Single Contract Analysis

To analyze a single contract, create an `Analyzer` instance and call `analyze_contract`.

```rust
use smartmuv_analysis::{Analyzer, AnalyzerConfig};
use smartmuv_core::ir::ContractIR;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // 1. Configure the analyzer
    let config = AnalyzerConfig::default();
    let analyzer = Analyzer::new(config);

    // 2. Load or create your ContractIR (usually from smartmuv-parser)
    let contract: ContractIR = load_contract_ir(); 

    // 3. Run analysis
    let result = analyzer.analyze_contract(&contract)?;

    // 4. Inspect results
    println!("Analyzed contract: {}", result.contract_name);
    for mapping in result.mappings {
        println!("Found mapping write at {:?}", mapping.loc);
        println!("  - State Variable: {}", mapping.state_var_name);
        println!("  - Keys: {:?}", mapping.keys);
    }

    Ok(())
}

fn load_contract_ir() -> ContractIR {
    // ... implementation to load IR ...
    unimplemented!()
}
```

### 2. Batch Analysis

To analyze multiple contracts in parallel:

```rust
use smartmuv_analysis::{Analyzer, AnalyzerConfig};
use smartmuv_core::ir::ContractIR;

fn main() {
    let config = AnalyzerConfig {
        function_timeout_ms: Some(500), // Set timeout per function
        ..Default::default()
    };
    let analyzer = Analyzer::new(config);

    let contracts: Vec<ContractIR> = load_contracts();

    // Returns a Vec<Result<AnalysisResult, AnalysisError>>
    let results = analyzer.analyze_many(&contracts);

    for res in results {
        match res {
            Ok(analysis) => println!("Success: {}", analysis.contract_name),
            Err(e) => eprintln!("Analysis failed: {}", e),
        }
    }
}
```

### 3. Configuration

You can customize the analysis process using `AnalyzerConfig`:

```rust
pub struct AnalyzerConfig {
    /// Maximum depth for key backtracking (default: 5).
    pub max_backtrack_depth: usize,
    /// Timeout for analyzing a single function in milliseconds (default: None).
    pub function_timeout_ms: Option<u64>,
}
```

## Development

### Running Tests

```bash
cargo test -p smartmuv-analysis
```

### Running Benchmarks

```bash
cargo bench -p smartmuv-analysis
```

## Architecture

- **`engine`**: Main entry point (`Analyzer`). Orchestrates the analysis pipeline.
- **`cfg`**: Handles Control Flow Graph construction.
- **`rda`**: Implements Reaching Definitions Analysis.
- **`backtrace`**: Performs backward data flow analysis to approximate mapping keys.
