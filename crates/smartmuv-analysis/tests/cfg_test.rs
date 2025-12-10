use smartmuv_analysis::cfg::*;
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
fn test_cfg_build_simple() {
    let stmt = Statement::Expression {
        expr: Expression::BoolLiteral(true, dummy_loc()),
        loc: dummy_loc(),
    };

    let builder = CfgBuilder::new();
    let cfg = builder.build(&[stmt]);

    assert_eq!(cfg.graph.node_count(), 1);
    assert_eq!(cfg.graph[cfg.entry_node].instructions.len(), 1);
}

#[test]
fn test_cfg_if() {
    // if (true) { x; }
    let stmt = Statement::If {
        cond: Expression::BoolLiteral(true, dummy_loc()),
        then_branch: Box::new(Statement::Expression {
            expr: Expression::Identifier("x".to_string(), dummy_loc()),
            loc: dummy_loc(),
        }),
        else_branch: None,
        loc: dummy_loc(),
    };

    let builder = CfgBuilder::new();
    let cfg = builder.build(&[stmt]);

    // Entry (terminator=Branch) -> Then -> Merge
    // Entry (terminator=Branch) -> Merge
    // So: Entry, Then, Merge. 3 nodes.
    assert!(cfg.graph.node_count() >= 3);
}
