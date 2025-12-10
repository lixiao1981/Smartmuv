use smartmuv_parser::analyzer::Analyzer;
use smartmuv_parser::utils::NoOpImportResolver;
use smartmuv_parser::{ParserConfig, SourceParser};

#[test]
fn test_valid_type_resolution() {
    let source = r#"
        contract C {
            struct MyStruct {
                uint256 a;
            }
            
            MyStruct s;
            
            function f(MyStruct memory p) public returns (MyStruct memory) {
                return p;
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
fn test_invalid_param_type() {
    let source = r#"
        contract C {
            function f(UnknownType p) public {}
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
    let err_msg = format!("{:?}", result.errors[0]);
    assert!(err_msg.contains("Undefined type: UnknownType"));
}

#[test]
fn test_invalid_state_var_type() {
    let source = r#"
        contract C {
            UnknownType x;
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
    let err_msg = format!("{:?}", result.errors[0]);
    assert!(err_msg.contains("Undefined type: UnknownType"));
}
