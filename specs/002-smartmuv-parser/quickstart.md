# Quickstart: Using smartmuv-parser

## Installation

Add `smartmuv-parser` to your `Cargo.toml`:

```toml
[dependencies]
smartmuv-parser = { path = "../crates/smartmuv-parser" }
```

## Basic Usage

```rust
use smartmuv_parser::SourceParser;

fn main() -> anyhow::Result<()> {
    let src = r#"
        contract MyContract {
            uint256 public myVar;
        }
    "#;

    let contracts = SourceParser::parse_str(src)?;

    for contract in contracts {
        println!("Contract Name: {}", contract.name);
        for var in contract.state_variables {
            println!("  Variable: {} ({:?})", var.name, var.ty);
        }
    }

    Ok(())
}
```

## Handling Errors

```rust
use smartmuv_parser::{SourceParser, ParserError};

let src = "invalid solidity code";
match SourceParser::parse_str(src) {
    Ok(_) => println!("Parsed successfully"),
    Err(ParserError::SyntaxError(diagnostics)) => {
        for diag in diagnostics {
            println!("Syntax Error: {:?}", diag);
        }
    }
    Err(e) => println!("Error: {}", e),
}
```
