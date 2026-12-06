use advent_of_code_2026::{day1, day3, day4, day5, day6};
use criterion::{Criterion, criterion_group, criterion_main};

pub fn criterion_benchmark(c: &mut Criterion) {
    c.bench_function("day1", |b| b.iter(day1::exercise));
    c.bench_function("day3", |b| b.iter(day3::exercise));
    c.bench_function("day4", |b| b.iter(day4::exercise));
    c.bench_function("day5", |b| b.iter(day5::exercise));
    c.bench_function("day6", |b| b.iter(day6::exercise));
}

criterion_group!(benches, criterion_benchmark);
criterion_main!(benches);
