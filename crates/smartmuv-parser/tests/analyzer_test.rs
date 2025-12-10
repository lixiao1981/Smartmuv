use smartmuv_parser::analyzer::Analyzer;
use smartmuv_parser::utils::NoOpImportResolver;
use smartmuv_parser::{ParserConfig, SourceParser};

#[test]
fn test_symbol_resolution() {
    let source = r#"
        contract C {
            uint256 x;
            
            function f(uint256 y) public {
                // x = y; // Assignment not fully implemented in analyzer yet (Expression::Binary/Assignment?)
                // But Identifier resolution is checked in expressions.
                // x + y is an expression.
                uint256 z = x + y;
            }
        }
    "#;

    let config = ParserConfig {
        recursion_limit: 64,
        import_resolver: Box::new(NoOpImportResolver),
    };

    let mut parser = SourceParser::new(config);
    let mut unit = parser.parse_str(source).expect("Parsing failed");

    let analyzer = Analyzer::new();
    let result = analyzer.analyze(&mut unit);

    assert!(
        result.errors.is_empty(),
        "Expected no errors, found: {:?}",
        result.errors
    );
}

#[test]
fn test_undefined_symbol() {
    let source = r#"
        contract C {
            function f() public {
                uint256 z = x + 1;
            }
        }
    "#;

    let config = ParserConfig {
        recursion_limit: 64,
        import_resolver: Box::new(NoOpImportResolver),
    };

    let mut parser = SourceParser::new(config);
    let mut unit = parser.parse_str(source).expect("Parsing failed");

    let analyzer = Analyzer::new();
    let result = analyzer.analyze(&mut unit);

    assert!(!result.errors.is_empty());
    // Check error message
    let err_msg = format!("{:?}", result.errors[0]);
    assert!(err_msg.contains("Undefined symbol: x"));
}
