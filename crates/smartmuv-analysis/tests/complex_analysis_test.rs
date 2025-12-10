use smartmuv_analysis::{Analyzer, AnalyzerConfig};
use smartmuv_core::ir::{
    BinOp, ContractIR, Expression, FunctionIR, InheritanceInfo, Parameter, SolanaAnnotation,
    StateVariableIR, Statement, VariableDeclaration,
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
fn test_complex_analysis_output() {
    // 1. Define State Variable: mapping(uint256 => uint256) my_map;
    let mapping_type = Type::Mapping(Box::new(MappingType {
        key: Type::Elementary(ElementaryType {
            kind: PrimitiveKind::Uint,
            byte_size: 32,
        }),
        value: Type::Elementary(ElementaryType {
            kind: PrimitiveKind::Uint,
            byte_size: 32,
        }),
    }));

    let state_var = StateVariableIR {
        name: "my_map".to_string(),
        ty: mapping_type.clone(),
        defined_in: "ComplexContract".to_string(),
        is_immutable: false,
        is_constant: false,
        annotations: SolanaAnnotation::default(),
        source_loc: mock_loc(),
    };

    // 2. Construct Function Body
    // function test_func(uint256 p1, uint256 p2, bool cond) {
    //     uint256 v1;
    //     uint256 v2;
    //     uint256 key;
    //
    //     v1 = p1;
    //     v2 = p2;
    //
    //     if (cond) {
    //         key = v1;
    //     } else {
    //         key = v2;
    //     }
    //
    //     my_map[key] = 999;
    // }

    // Statements:
    
    // var decls
    let decl_v1 = Statement::VariableDefinition {
        decl: VariableDeclaration {
            ty: Some(Type::Elementary(ElementaryType { kind: PrimitiveKind::Uint, byte_size: 32 })),
            name: Some("v1".to_string()),
            loc: mock_loc(),
        },
        value: None,
        loc: mock_loc(),
    };
    let decl_v2 = Statement::VariableDefinition {
        decl: VariableDeclaration {
            ty: Some(Type::Elementary(ElementaryType { kind: PrimitiveKind::Uint, byte_size: 32 })),
            name: Some("v2".to_string()),
            loc: mock_loc(),
        },
        value: None,
        loc: mock_loc(),
    };
    let decl_key = Statement::VariableDefinition {
        decl: VariableDeclaration {
            ty: Some(Type::Elementary(ElementaryType { kind: PrimitiveKind::Uint, byte_size: 32 })),
            name: Some("key".to_string()),
            loc: mock_loc(),
        },
        value: None,
        loc: mock_loc(),
    };

    // assignments
    let assign_v1 = Statement::Expression {
        expr: Expression::Binary {
            lhs: Box::new(Expression::Identifier("v1".to_string(), mock_loc())),
            op: BinOp::Assign,
            rhs: Box::new(Expression::Identifier("p1".to_string(), mock_loc())),
            loc: mock_loc(),
        },
        loc: mock_loc(),
    };

    let assign_v2 = Statement::Expression {
        expr: Expression::Binary {
            lhs: Box::new(Expression::Identifier("v2".to_string(), mock_loc())),
            op: BinOp::Assign,
            rhs: Box::new(Expression::Identifier("p2".to_string(), mock_loc())),
            loc: mock_loc(),
        },
        loc: mock_loc(),
    };

    // If block
    let if_stmt = Statement::If {
        cond: Expression::Identifier("cond".to_string(), mock_loc()),
        then_branch: Box::new(Statement::Block {
            statements: vec![
                Statement::Expression {
                    expr: Expression::Binary {
                        lhs: Box::new(Expression::Identifier("key".to_string(), mock_loc())),
                        op: BinOp::Assign,
                        rhs: Box::new(Expression::Identifier("v1".to_string(), mock_loc())),
                        loc: mock_loc(),
                    },
                    loc: mock_loc(),
                }
            ],
            loc: mock_loc(),
        }),
        else_branch: Some(Box::new(Statement::Block {
            statements: vec![
                Statement::Expression {
                    expr: Expression::Binary {
                        lhs: Box::new(Expression::Identifier("key".to_string(), mock_loc())),
                        op: BinOp::Assign,
                        rhs: Box::new(Expression::Identifier("v2".to_string(), mock_loc())),
                        loc: mock_loc(),
                    },
                    loc: mock_loc(),
                }
            ],
            loc: mock_loc(),
        })),
        loc: mock_loc(),
    };

    // Final mapping write: my_map[key] = 999
    let map_write = Statement::Expression {
        expr: Expression::Binary {
            lhs: Box::new(Expression::IndexAccess {
                expr: Box::new(Expression::Identifier("my_map".to_string(), mock_loc())),
                index: Box::new(Expression::Identifier("key".to_string(), mock_loc())),
                loc: mock_loc(),
            }),
            op: BinOp::Assign,
            rhs: Box::new(Expression::NumberLiteral("999".to_string(), mock_loc())),
            loc: mock_loc(),
        },
        loc: mock_loc(),
    };

    let function = FunctionIR {
        name: "test_func".to_string(),
        visibility: "public".to_string(),
        state_mutability: "nonpayable".to_string(),
        inputs: vec![
            Parameter {
                ty: Type::Elementary(ElementaryType { kind: PrimitiveKind::Uint, byte_size: 32 }),
                name: Some("p1".to_string()),
                loc: mock_loc(),
            },
            Parameter {
                ty: Type::Elementary(ElementaryType { kind: PrimitiveKind::Uint, byte_size: 32 }),
                name: Some("p2".to_string()),
                loc: mock_loc(),
            },
            Parameter {
                ty: Type::Elementary(ElementaryType { kind: PrimitiveKind::Bool, byte_size: 1 }),
                name: Some("cond".to_string()),
                loc: mock_loc(),
            },
        ],
        outputs: vec![],
        body: Some(Statement::Block {
            statements: vec![
                decl_v1, decl_v2, decl_key,
                assign_v1, assign_v2,
                if_stmt,
                map_write
            ],
            loc: mock_loc(),
        }),
        annotations: SolanaAnnotation::default(),
        source_loc: mock_loc(),
    };

    let contract = ContractIR {
        name: "ComplexContract".to_string(),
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

    // 3. Run Analysis
    let config = AnalyzerConfig::default();
    let analyzer = Analyzer::new(config);
    let result = analyzer
        .analyze_contract(&contract)
        .expect("Analysis failed");

    // 4. Output Result
    println!("{:#?}", result);
}
