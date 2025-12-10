use smartmuv_analysis::backtrace::KeySource;
use smartmuv_analysis::{AccessPattern, Analyzer, AnalyzerConfig};
use smartmuv_core::ir::{
    BinOp, ContractIR, Expression, FunctionIR, InheritanceInfo, SolanaAnnotation, StateVariableIR,
    Statement,
};
use smartmuv_core::types::{ElementaryType, MappingType, PrimitiveKind, SourceLocation, Type};

fn mock_loc() -> SourceLocation {
    SourceLocation {
        file_id: 0,
        start: 0,
        end: 0,
    }
}

#[test]
fn test_analyze_contract_mapping_write() {
    // mapping(address => uint256) balances;
    let mapping_type = Type::Mapping(Box::new(MappingType {
        key: Type::Elementary(ElementaryType {
            kind: PrimitiveKind::Address,
            byte_size: 20,
        }),
        value: Type::Elementary(ElementaryType {
            kind: PrimitiveKind::Uint,
            byte_size: 32,
        }),
    }));

    let state_var = StateVariableIR {
        name: "balances".to_string(),
        ty: mapping_type.clone(),
        defined_in: "Test".to_string(),
        is_immutable: false,
        is_constant: false,
        annotations: SolanaAnnotation::default(),
        source_loc: mock_loc(),
    };

    // balances[msg.sender] = 100;
    // LHS: IndexAccess(Identifier("balances"), MemberAccess(Identifier("msg"), "sender"))
    // RHS: NumberLiteral("100")

    let lhs = Expression::IndexAccess {
        expr: Box::new(Expression::Identifier("balances".to_string(), mock_loc())),
        index: Box::new(Expression::MemberAccess {
            expr: Box::new(Expression::Identifier("msg".to_string(), mock_loc())),
            member: "sender".to_string(),
            loc: mock_loc(),
        }),
        loc: mock_loc(),
    };

    let rhs = Expression::NumberLiteral("100".to_string(), mock_loc());

    let assignment = Statement::Expression {
        expr: Expression::Binary {
            lhs: Box::new(lhs),
            op: BinOp::Assign,
            rhs: Box::new(rhs),
            loc: mock_loc(),
        },
        loc: mock_loc(),
    };

    let function = FunctionIR {
        name: "update".to_string(),
        visibility: "public".to_string(),
        state_mutability: "nonpayable".to_string(),
        inputs: vec![],
        outputs: vec![],
        body: Some(Statement::Block {
            statements: vec![assignment],
            loc: mock_loc(),
        }),
        annotations: SolanaAnnotation::default(),
        source_loc: mock_loc(),
    };

    let contract = ContractIR {
        name: "Test".to_string(),
        inheritance: InheritanceInfo {
            base_contracts: vec![],
            linearization: vec![],
        },
        functions: vec![function],
        state_variables: vec![state_var],
        structs: vec![],
        enums: vec![],
        annotations: SolanaAnnotation::default(),
        source_loc: mock_loc(),
    };

    let config = AnalyzerConfig::default();
    let analyzer = Analyzer::new(config);
    let result = analyzer
        .analyze_contract(&contract)
        .expect("Analysis failed");

    assert_eq!(result.contract_name, Some("Test".to_string()));
    assert_eq!(result.mappings.len(), 1);

    let mapping_info = &result.mappings[0];
    assert_eq!(mapping_info.name, "balances");

    // Check if write was detected
    assert!(
        !mapping_info.keys.is_empty(),
        "Should have detected mapping write"
    );
    assert_eq!(mapping_info.keys[0].access_pattern, AccessPattern::Write);
    assert_eq!(
        mapping_info.keys[0].source.sources[0],
        KeySource::TransactionSender
    );
}
