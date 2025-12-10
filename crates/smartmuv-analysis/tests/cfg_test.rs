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
    let stmts = [stmt];
    let cfg = builder.build(&stmts);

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
    let stmts = [stmt];
    let cfg = builder.build(&stmts);

    // Entry (terminator=Branch) -> Then -> Merge
    // Entry (terminator=Branch) -> Merge
    // So: Entry, Then, Merge. 3 nodes.
    assert!(cfg.graph.node_count() >= 3);
}

#[test]
fn test_cfg_nested_loop_if() {
    // while (true) {
    //     if (true) {
    //         continue;
    //     } else {
    //         break;
    //     }
    // }

    let stmt = Statement::While {
        cond: Expression::BoolLiteral(true, dummy_loc()),
        body: Box::new(Statement::Block {
            statements: vec![Statement::If {
                cond: Expression::BoolLiteral(true, dummy_loc()),
                then_branch: Box::new(Statement::Continue { loc: dummy_loc() }),
                else_branch: Some(Box::new(Statement::Break { loc: dummy_loc() })),
                loc: dummy_loc(),
            }],
            loc: dummy_loc(),
        }),
        loc: dummy_loc(),
    };

    let builder = CfgBuilder::new();
    let stmts = [stmt];
    let cfg = builder.build(&stmts);

    // Expected Nodes:
    // 1. Entry (jumps to Loop Header)
    // 2. Loop Header (Branch: Body or Exit)
    // 3. Body/If Header (Branch: Then or Else)
    // 4. Then (Continue -> jumps to Loop Header)
    // 5. Else (Break -> jumps to Exit)
    // 6. Exit

    // Note: The implementation of CfgBuilder might create extra blocks for jumps or merges.
    // But we expect at least these logical blocks.

    assert!(cfg.graph.node_count() >= 5);

    // Find Loop Header (target of Entry)
    let entry = cfg.entry_node;
    let mut neighbors = cfg.graph.neighbors(entry);
    let loop_header = neighbors.next().expect("Entry should have a successor");

    // Loop Header should have 2 successors (Body and Exit)
    let header_succs: Vec<_> = cfg.graph.neighbors(loop_header).collect();
    assert_eq!(header_succs.len(), 2, "Loop header should have 2 successors");
}
