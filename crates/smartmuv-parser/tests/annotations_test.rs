use smartmuv_parser::utils::NoOpImportResolver;
use smartmuv_parser::{ParserConfig, SourceParser};

#[test]
fn test_annotations() {
    let source = r#"
        contract C {
            /// @payer(user)
            /// @space(100)
            /// @seed("my_seed")
            uint256 x;
            
            /// @program_id("MyProgramId")
            function f() public {}
        }
    "#;

    let config = ParserConfig {
        recursion_limit: 64,
        import_resolver: Box::new(NoOpImportResolver),
    };

    let mut parser = SourceParser::new(config);
    let unit = parser.parse_str(source).expect("Parsing failed");
    let contract = &unit.contracts[0];

    let var = &contract.state_variables[0];
    assert_eq!(var.annotations.payer.as_deref(), Some("user"));
    assert_eq!(var.annotations.space, Some(100));
    // Regex captures content inside parens.
    assert_eq!(var.annotations.seeds, vec!["\"my_seed\""]);

    let func = &contract.functions[0];
    assert_eq!(
        func.annotations.program_id.as_deref(),
        Some("\"MyProgramId\"")
    );
}
