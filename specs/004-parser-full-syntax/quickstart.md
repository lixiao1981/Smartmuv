# Quickstart: Advanced Parser

## Parsing a Contract with Bodies

```rust
use smartmuv_parser::Parser;
use smartmuv_core::ir::Statement;

fn main() {
    let src = r#"
        contract Counter {
            uint256 public count;
            
            /// @payer(user)
            function increment() public {
                count += 1;
            }
        }
    "#;

    let mut parser = Parser::new();
    let source_unit = parser.parse(src).expect("Failed to parse");

    let contract = &source_unit.contracts[0];
    let func = &contract.functions[0];

    if let Some(body) = &func.body {
        for stmt in &body.statements {
            match stmt {
                Statement::Expression { expr, .. } => println!("Found expression: {:?}", expr),
                _ => println!("Found statement"),
            }
        }
    }
    
    // Check annotations
    if let Some(payer) = &func.annotations.payer {
        println!("Payer: {}", payer);
    }
}
```

## Running Semantic Analysis

```rust
use smartmuv_parser::Analyzer;

fn main() {
    let src = "...";
    let mut parser = Parser::new();
    let mut source_unit = parser.parse(src).unwrap();

    let mut analyzer = Analyzer::new();
    let result = analyzer.analyze(&mut source_unit);

    if !result.errors.is_empty() {
        println!("Found {} errors:", result.errors.len());
        for err in result.errors {
            println!("- {}", err);
        }
    } else {
        // Access symbol table
        let symbol = result.symbol_table.get("Counter").unwrap();
        println!("Resolved symbol: {:?}", symbol);
    }
}
```
