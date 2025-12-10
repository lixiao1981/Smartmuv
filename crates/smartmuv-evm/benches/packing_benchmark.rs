use criterion::{black_box, criterion_group, criterion_main, Criterion};
use smartmuv_evm::packer::StaticSlotPacker;
use smartmuv_evm::types::OptimizationTarget;

fn criterion_benchmark(c: &mut Criterion) {
    let mut targets = Vec::new();
    for i in 0..1000 {
        targets.push(OptimizationTarget {
            id: format!("var{}", i),
            bit_size: 128,
            alignment: 16,
            read_freq: 10,
            write_freq: 10,
            affinity_group: 0,
            is_pinned: false,
            pinned_slot: None,
            pinned_offset: None,
        });
    }

    c.bench_function("pack 1000 vars", |b| {
        b.iter(|| {
            let packer = StaticSlotPacker::new(black_box(targets.clone()));
            black_box(packer.optimize().unwrap());
        })
    });
}

criterion_group!(benches, criterion_benchmark);
criterion_main!(benches);
