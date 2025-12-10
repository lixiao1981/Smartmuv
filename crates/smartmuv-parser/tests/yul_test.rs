use smartmuv_parser::{ParserConfig, SourceParser};
use smartmuv_parser::utils::NoOpImportResolver;
use smartmuv_core::ir::{Statement, YulStatement};

#[test]
fn test_yul_parsing() {
    let source = r#"
        contract C {
            function f() public {
                assembly {
                    let x := 1
                    let y := add(x, 2)
                }
            }
        }
    "#;

    let config = ParserConfig {
        recursion_limit: 64,
        import_resolver: Box::new(NoOpImportResolver),
    };

    let mut parser = SourceParser::new(config);
    let unit = parser.parse_str(source).expect("Parsing failed");
    let contract = &unit.contracts[0];
    let func = &contract.functions[0];
    
    if let Some(Statement::Block { statements, .. }) = &func.body {
        if let Statement::Assembly { block, .. } = &statements[0] {
            assert_eq!(block.statements.len(), 2);
            
            // Check let x := 1
            match &block.statements[0] {
                YulStatement::VariableDeclaration { names, .. } => {
                    assert_eq!(names[0], "x");
                },
                _ => panic!("Expected VariableDeclaration"),
            }
            
            // Check let y := add(x, 2)
            match &block.statements[1] {
                YulStatement::VariableDeclaration { names, .. } => {
                    assert_eq!(names[0], "y");
                },
                _ => panic!("Expected VariableDeclaration"),
            }
        } else {
            panic!("Expected Assembly statement");
        }
    } else {
        panic!("Expected Block body");
    }
}
