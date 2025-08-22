use criterion::{criterion_group, criterion_main, Criterion, black_box};
use computation_acceleration::mandelbrot::*;

const WIDTH: usize = 1200;
const HEIGHT: usize = 800;
const X_MIN: f64 = -2.0;
const X_MAX: f64 = 1.0;
const Y_MIN: f64 = -1.0;
const Y_MAX: f64 = 1.0;

fn mandelbrot_benchmark(c: &mut Criterion) {
    let mut group = c.benchmark_group("Mandelbrot Implementations");
    group.sample_size(10);

    group.bench_function("1. Scalar Sequential", |b| {
        b.iter(|| scalar_sequential(black_box(WIDTH), black_box(HEIGHT), black_box(X_MIN), black_box(X_MAX), black_box(Y_MIN), black_box(Y_MAX)))
    });

    group.bench_function("2. Scalar Parallel (Rayon)", |b| {
        b.iter(|| scalar_parallel(black_box(WIDTH), black_box(HEIGHT), black_box(X_MIN), black_box(X_MAX), black_box(Y_MIN), black_box(Y_MAX)))
    });

    group.bench_function("3. SIMD Sequential (wide)", |b| {
        b.iter(|| simd_sequential(black_box(WIDTH), black_box(HEIGHT), black_box(X_MIN), black_box(X_MAX), black_box(Y_MIN), black_box(Y_MAX)))
    });

    group.bench_function("4. SIMD Parallel (Rayon + wide)", |b| {
        b.iter(|| simd_parallel(black_box(WIDTH), black_box(HEIGHT), black_box(X_MIN), black_box(X_MAX), black_box(Y_MIN), black_box(Y_MAX)))
    });

    group.finish();
}

criterion_group!(benches, mandelbrot_benchmark);
criterion_main!(benches);
