use gungraun::{
    library_benchmark, library_benchmark_group, main, Callgrind, EventKind, LibraryBenchmarkConfig,
};
use std::hint::black_box;

#[library_benchmark]
#[bench::n100k(100_000)]
fn bench_work(n: u64) -> u64 {
    black_box(perf_spike::work(black_box(n)))
}

library_benchmark_group!(name = hot_path; benchmarks = bench_work);

main!(
    config = LibraryBenchmarkConfig::default()
        .tool(Callgrind::default().soft_limits([(EventKind::Ir, 5.0)]));
    library_benchmark_groups = hot_path
);
