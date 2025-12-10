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

    cfg.graph[cfg.entry_node].instructions.push(stmt1);
    cfg.graph[cfg.entry_node].instructions.push(stmt2);

    let mut analyzer = RdaAnalyzer::new();
    analyzer.analyze(&cfg, None).unwrap();

    let results = &analyzer.block_states;

    let block0_res = &results[&cfg.entry_node];
    // We expect 2 definitions to reach the end of the block.
    assert_eq!(block0_res.out_defs.count_ones(..), 2);
}
