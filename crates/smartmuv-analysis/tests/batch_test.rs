use smartmuv_analysis::{Analyzer, AnalyzerConfig};
use smartmuv_core::ir::{ContractIR, FunctionIR, InheritanceInfo, SolanaAnnotation};
use smartmuv_core::types::SourceLocation;

fn mock_loc() -> SourceLocation {
    SourceLocation {
        file_id: 0,
        start: 0,
        end: 0,
    }
}

fn create_mock_contract(name: &str) -> ContractIR {
    ContractIR {
        name: name.to_string(),
        inheritance: InheritanceInfo {
            base_contracts: vec![],
            linearization: vec![],
        },
        state_variables: vec![],
        functions: vec![FunctionIR {
            name: "test".to_string(),
            visibility: "public".to_string(),
            state_mutability: "pure".to_string(),
            inputs: vec![],
            outputs: vec![],
            body: None,
            annotations: SolanaAnnotation::default(),
            source_loc: mock_loc(),
        }],
        structs: vec![],
        enums: vec![],
        annotations: SolanaAnnotation::default(),
        source_loc: mock_loc(),
    }
}

#[test]
fn test_analyze_many_order_preservation() {
    let config = AnalyzerConfig {
        parallel: true,
        ..Default::default()
    };
    let analyzer = Analyzer::new(config);

    let contracts = vec![
        create_mock_contract("C1"),
        create_mock_contract("C2"),
        create_mock_contract("C3"),
        create_mock_contract("C4"),
        create_mock_contract("C5"),
    ];

    let results = analyzer.analyze_many(&contracts);

    assert_eq!(results.len(), 5);
    assert_eq!(
        results[0].as_ref().unwrap().contract_name.as_deref(),
        Some("C1")
    );
    assert_eq!(
        results[1].as_ref().unwrap().contract_name.as_deref(),
        Some("C2")
    );
    assert_eq!(
        results[2].as_ref().unwrap().contract_name.as_deref(),
        Some("C3")
    );
    assert_eq!(
        results[3].as_ref().unwrap().contract_name.as_deref(),
        Some("C4")
    );
    assert_eq!(
        results[4].as_ref().unwrap().contract_name.as_deref(),
        Some("C5")
    );
}

#[test]
fn test_timeout() {
    // Create a contract with a body that takes some time to analyze
    // Or just set timeout to 0
    let config = AnalyzerConfig {
        function_timeout_ms: 0, // Immediate timeout
        ..Default::default()
    };
    let analyzer = Analyzer::new(config);

    // We need a body to trigger analysis
    use smartmuv_core::ir::{Expression, Statement};

    let mut statements = Vec::new();
    for _ in 0..10000 {
        statements.push(Statement::Expression {
            expr: Expression::BoolLiteral(true, mock_loc()),
            loc: mock_loc(),
        });
    }

    let body = Statement::Block {
        statements,
        loc: mock_loc(),
    };

    let contract = ContractIR {
        name: "TimeoutContract".to_string(),
        inheritance: InheritanceInfo {
            base_contracts: vec![],
            linearization: vec![],
        },
        state_variables: vec![],
        functions: vec![FunctionIR {
            name: "slow_func".to_string(),
            visibility: "public".to_string(),
            state_mutability: "pure".to_string(),
            inputs: vec![],
            outputs: vec![],
            body: Some(body),
            annotations: SolanaAnnotation::default(),
            source_loc: mock_loc(),
        }],
        structs: vec![],
        enums: vec![],
        annotations: SolanaAnnotation::default(),
        source_loc: mock_loc(),
    };

    let result = analyzer.analyze_contract(&contract).unwrap();

    // Should have a function error due to timeout
    assert!(!result.function_errors.is_empty());
    assert!(result.function_errors[0].error.contains("timeout"));
}
