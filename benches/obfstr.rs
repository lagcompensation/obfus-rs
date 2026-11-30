use std::hint::black_box;

use criterion::{Criterion, criterion_group, criterion_main};

use obfus::obfstr;

fn bench_obfstr(c: &mut Criterion) {
    let mut group = c.benchmark_group("obfstr");

    group.bench_function("length_7", |b| {
        b.iter(|| {
            let value = obfstr!("1234567");
            black_box(value.as_str());
        });
    });

    group.bench_function("length_8", |b| {
        b.iter(|| {
            let value = obfstr!("12345678");
            black_box(value.as_str());
        });
    });

    group.bench_function("length_9", |b| {
        b.iter(|| {
            let value = obfstr!("123456789");
            black_box(value.as_str());
        });
    });

    group.bench_function("length_16", |b| {
        b.iter(|| {
            let value = obfstr!("1234567890123456");
            black_box(value.as_str());
        });
    });

    group.bench_function("length_32", |b| {
        b.iter(|| {
            let value = obfstr!("12345678901234567890123456789012");
            black_box(value.as_str());
        });
    });

    group.bench_function("length_64", |b| {
        b.iter(|| {
            let value = obfstr!("1234567890123456789012345678901234567890123456789012345678901234");
            black_box(value.as_str());
        });
    });

    group.finish();
}

criterion_group!(benches, bench_obfstr);
criterion_main!(benches);
