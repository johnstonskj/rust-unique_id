#[allow(unused_imports)]
#[macro_use]
extern crate criterion;

use criterion::{Criterion, criterion_group, criterion_main};
use unique_id::Generator;
use unique_id::random::RandomGenerator;
use unique_id::sequence::SequenceGenerator;
use unique_id::string::StringGenerator;

fn generator_benchmark(c: &mut Criterion) {
    let mut group = c.benchmark_group("Compare Implementations");
    let str_gen = StringGenerator;
    let seq_gen = SequenceGenerator;
    let rnd_gen = RandomGenerator;

    group.bench_function("random", |b| b.iter(|| rnd_gen.next_id()));
    group.bench_function("sequence", |b| b.iter(|| seq_gen.next_id()));
    group.bench_function("string", |b| b.iter(|| str_gen.next_id()));

    group.finish();
}

criterion_group!(benches, generator_benchmark);
criterion_main!(benches);
