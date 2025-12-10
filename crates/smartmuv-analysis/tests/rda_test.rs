use smartmuv_analysis::cfg::*;
use smartmuv_analysis::rda::*;
use smartmuv_core::ir::*;
use smartmuv_core::types::SourceLocation;

fn dummy_loc() -> SourceLocation {
    SourceLocation {
        file_id: 0,
        start: 0,
        end: 0,
    }
}

#[test]
fn test_rda_simple() {
    // Block 0:
    // x = 1;
    // y = 2;

    let mut cfg = ControlFlowGraph::new();
    // entry_node is 0.

    let x_decl = VariableDeclaration {
        ty: None,
        name: Some("x".to_string()),
        loc: dummy_loc(),
    };
    let y_decl = VariableDeclaration {
        ty: None,
        name: Some("y".to_string()),
        loc: dummy_loc(),
    };

    let stmt1 = Statement::VariableDefinition {
        decl: x_decl.clone(),
        value: Some(Expression::NumberLiteral("1".to_string(), dummy_loc())),
        loc: dummy_loc(),
    };

    let stmt2 = Statement::VariableDefinition {
        decl: y_decl.clone(),
        value: Some(Expression::NumberLiteral("2".to_string(), dummy_loc())),
        loc: dummy_loc(),
    };

    cfg.graph[cfg.entry_node].instructions.push(&stmt1);
    cfg.graph[cfg.entry_node].instructions.push(&stmt2);

    let mut analyzer = RdaAnalyzer::new();
    analyzer.analyze(&cfg, None).unwrap();

    let results = &analyzer.block_states;

    let block0_res = &results[cfg.entry_node.index()];
    // We expect 2 definitions to reach the end of the block.
    assert_eq!(block0_res.out_defs.count_ones(..), 2);
}

#[test]
fn test_rda_branching() {
    // Block 0:
    // x = 1;
    // if cond goto 1 else 2

    // Block 1:
    // x = 2;

    // Block 2:
    // y = 3;

    // Block 3:
    // merge

    let mut cfg = ControlFlowGraph::new();
    let block0 = cfg.entry_node;
    let block1 = cfg.add_block();
    let block2 = cfg.add_block();
    let block3 = cfg.add_block();

    // Edges
    cfg.graph.add_edge(block0, block1, EdgeType::True);
    cfg.graph.add_edge(block0, block2, EdgeType::False);
    cfg.graph.add_edge(block1, block3, EdgeType::Unconditional);
    cfg.graph.add_edge(block2, block3, EdgeType::Unconditional);

    let x_decl = VariableDeclaration {
        ty: None,
        name: Some("x".to_string()),
        loc: dummy_loc(),
    };
    let y_decl = VariableDeclaration {
        ty: None,
        name: Some("y".to_string()),
        loc: dummy_loc(),
    };

    // Block 0: x = 1
    let stmt_x1 = Statement::VariableDefinition {
        decl: x_decl.clone(),
        value: Some(Expression::NumberLiteral("1".to_string(), dummy_loc())),
        loc: dummy_loc(),
    };
    cfg.graph[block0].instructions.push(&stmt_x1);

    // Block 1: x = 2
    let stmt_x2 = Statement::Expression {
        expr: Expression::Binary {
            lhs: Box::new(Expression::Identifier("x".to_string(), dummy_loc())),
            op: BinOp::Assign,
            rhs: Box::new(Expression::NumberLiteral("2".to_string(), dummy_loc())),
            loc: dummy_loc(),
        },
        loc: dummy_loc(),
    };
    cfg.graph[block1].instructions.push(&stmt_x2);

    // Block 2: y = 3
    let stmt_y3 = Statement::VariableDefinition {
        decl: y_decl.clone(),
        value: Some(Expression::NumberLiteral("3".to_string(), dummy_loc())),
        loc: dummy_loc(),
    };
    cfg.graph[block2].instructions.push(&stmt_y3);

    let mut analyzer = RdaAnalyzer::new();
    analyzer.analyze(&cfg, None).unwrap();

    let results = &analyzer.block_states;

    // Check Block 3 IN set
    let block3_in = &results[block3.index()].in_defs;

    // We expect:
    // Def from Block 0 (x=1) -> Reaches via Block 2
    // Def from Block 1 (x=2) -> Reaches via Block 1
    // Def from Block 2 (y=3) -> Reaches via Block 2

    // Note: x=1 is KILLED in Block 1, so it does NOT reach via Block 1.
    // But it DOES reach via Block 2.

    assert_eq!(block3_in.count_ones(..), 3);
}

#[test]
fn test_rda_loop() {
    // Block 0: x = 0
    // Block 1 (Header): if x < 10 goto 2 else 3
    // Block 2 (Body): x = x + 1; goto 1
    // Block 3 (Exit)

    let mut cfg = ControlFlowGraph::new();
    let block0 = cfg.entry_node;
    let block1 = cfg.add_block();
    let block2 = cfg.add_block();
    let block3 = cfg.add_block();

    // Edges
    cfg.graph
        .add_edge(block0, block1, EdgeType::Unconditional);
    cfg.graph.add_edge(block1, block2, EdgeType::True);
    cfg.graph.add_edge(block1, block3, EdgeType::False);
    cfg.graph
        .add_edge(block2, block1, EdgeType::Unconditional);

    let x_decl = VariableDeclaration {
        ty: None,
        name: Some("x".to_string()),
        loc: dummy_loc(),
    };

    // Block 0: x = 0
    let stmt_x0 = Statement::VariableDefinition {
        decl: x_decl.clone(),
        value: Some(Expression::NumberLiteral("0".to_string(), dummy_loc())),
        loc: dummy_loc(),
    };
    cfg.graph[block0].instructions.push(&stmt_x0);

    // Block 2: x = x + 1
    let stmt_x_inc = Statement::Expression {
        expr: Expression::Binary {
            lhs: Box::new(Expression::Identifier("x".to_string(), dummy_loc())),
            op: BinOp::Assign,
            rhs: Box::new(Expression::Binary {
                lhs: Box::new(Expression::Identifier("x".to_string(), dummy_loc())),
                op: BinOp::Add,
                rhs: Box::new(Expression::NumberLiteral("1".to_string(), dummy_loc())),
                loc: dummy_loc(),
            }),
            loc: dummy_loc(),
        },
        loc: dummy_loc(),
    };
    cfg.graph[block2].instructions.push(&stmt_x_inc);

    let mut analyzer = RdaAnalyzer::new();
    analyzer.analyze(&cfg, None).unwrap();

    let results = &analyzer.block_states;

    // Check Block 1 IN set (Loop Header)
    // Should contain definitions from Block 0 (x=0) and Block 2 (x=x+1)
    let block1_in = &results[block1.index()].in_defs;
    assert_eq!(block1_in.count_ones(..), 2);
}
