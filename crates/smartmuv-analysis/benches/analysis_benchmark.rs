use criterion::{Criterion, black_box, criterion_group, criterion_main};
use smartmuv_analysis::{Analyzer, AnalyzerConfig};
use smartmuv_core::ir::{
    ContractIR, Expression, FunctionIR, InheritanceInfo, SolanaAnnotation, Statement,
};
use smartmuv_core::types::SourceLocation;

fn mock_loc() -> SourceLocation {
    SourceLocation {
        file_id: 0,
        start: 0,
        end: 0,
    }
}

fn create_benchmark_contract(size: usize) -> ContractIR {
    let mut statements = Vec::new();

    // Create a sequence of assignments: x = x + 1
    for _ in 0..size {
        statements.push(Statement::Expression {
            expr: Expression::Identifier("x".to_string(), mock_loc()),
            loc: mock_loc(),
        });
    }

    let body = Statement::Block {
        statements,
        loc: mock_loc(),
    };

    ContractIR {
        name: "BenchContract".to_string(),
        inheritance: InheritanceInfo {
            base_contracts: vec![],
            linearization: vec![],
        },
        state_variables: vec![],
        functions: vec![FunctionIR {
            name: "bench_func".to_string(),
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
    }
}

fn benchmark_analysis(c: &mut Criterion) {
    let config = AnalyzerConfig::default();
    let analyzer = Analyzer::new(config);
    let contract = create_benchmark_contract(100);

    c.bench_function("analyze_contract_100_stmts", |b| {
        b.iter(|| analyzer.analyze_contract(black_box(&contract)).unwrap())
    });
}

criterion_group!(benches, benchmark_analysis);
criterion_main!(benches);
