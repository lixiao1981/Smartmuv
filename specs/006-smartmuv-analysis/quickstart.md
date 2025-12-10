# Quickstart: Using SmartMuv Analysis

**Feature**: `006-smartmuv-analysis`

## Installation

Add the crate to your `Cargo.toml`:

```toml
[dependencies]
smartmuv-analysis = { path = "crates/smartmuv-analysis" }
smartmuv-core = { path = "crates/smartmuv-core" }
```

## Basic Usage

```rust
use smartmuv_analysis::{Analyzer, AnalyzerConfig};
use smartmuv_core::ir::ContractIR;
use smartmuv_core::layout::StorageLayout;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // 1. Prepare input (usually from smartmuv-parser)
    let contract_ir = ContractIR::default(); // Load your IR
    let layout = StorageLayout::default();   // Load your layout

    // 2. Configure analyzer
    let config = AnalyzerConfig {
        parallel: true,
        function_timeout_ms: 1000,
        ..Default::default()
    };

    // 3. Run analysis
    let analyzer = Analyzer::new(config);
    let result = analyzer.analyze_contract(&contract_ir, &layout)?;

    // 4. Inspect results
    println!("Analyzed contract: {:?}", result.contract_name);
    
    // Check for partial failures
    for error in result.function_errors {
        eprintln!("Warning: Function {} failed: {}", error.function_name, error.error);
    }

    for mapping in result.mappings {
        println!("Mapping: {} (Slot: {})", mapping.name, mapping.slot);
        for key in mapping.keys {
            println!("  - Key Source: {:?}", key.source);
        }
    }

    Ok(())
}
```

## Batch Analysis

```rust
let inputs = vec![
    (contract1, layout1),
    (contract2, layout2),
    // ...
];

let results = analyzer.analyze_many(inputs);

for res in results {
    match res {
        Ok(analysis) => println!("Success: {:?}", analysis.contract_name),
        Err(e) => eprintln!("Analysis failed: {}", e),
    }
}
```
