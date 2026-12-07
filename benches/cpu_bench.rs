use rand::prelude::*;
use std::sync::Arc;
use std::thread;
use criterion::{criterion_group, criterion_main, Criterion};

const NUM_ELEMENTS: usize = 100_000_000;
const NUM_WORKERS: usize = 8;

// Generate random u64 data
fn generate_random_numbers() -> Vec<u64> {
    let mut rng = rand::thread_rng();
    let mut data = Vec::with_capacity(NUM_ELEMENTS);
    for _ in 0..NUM_ELEMENTS {
        data.push(rng.gen::<u64>());
    }
    data
}

// Fisher–Yates shuffle
fn shuffle(data: &mut [u64]) {
    let mut rng = rand::thread_rng();
    for i in (1..data.len()).rev() {
        let j = rng.gen_range(0..=i);
        data.swap(i, j);
    }
}

// Criterion benchmark
fn bench_cpu(c: &mut Criterion) {
    // 1️⃣ Prepare data once
    let mut data = generate_random_numbers();
    shuffle(&mut data);
    let data = Arc::new(data);

    // 2️⃣ How many 100‑step ops each worker handles
    let ops_per_worker = NUM_ELEMENTS / (NUM_WORKERS * 100);

    c.bench_function("rust_cpu", |b| {
        b.iter(|| {
            let mut handles = Vec::with_capacity(NUM_WORKERS);
            let mut sum = 0u64;

            for w in 0..NUM_WORKERS {
                let data = Arc::clone(&data);
                let start = w * ops_per_worker * 100;
                let end = start + ops_per_worker * 100;

                handles.push(thread::spawn(move || {
                    let mut local_sum = 0u64;
                    for idx in (start..end).step_by(100) {
                        local_sum += data[idx];
                    }
                    local_sum
                }));
            }

            for h in handles {
                sum += h.join().unwrap();
            }

            // Prevent compiler optimisations
            criterion::black_box(sum);
        });
    });
}

criterion_group!(benches, bench_cpu);
criterion_main!(benches);
