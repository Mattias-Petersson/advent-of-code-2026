use advent_of_code_2026::{day1, day3};
use criterion::{Criterion, criterion_group, criterion_main};

pub fn criterion_benchmark(c: &mut Criterion) {
    c.bench_function("day1", |b| b.iter(day1::exercise));
    c.bench_function("day3", |b| b.iter(day3::exercise));
}

criterion_group!(benches, criterion_benchmark);
criterion_main!(benches);
