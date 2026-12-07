use rand::prelude::*;
use std::sync::{
    atomic::{AtomicU64, Ordering},
    Arc,
};
use std::time::Instant;
use threadpool::ThreadPool;

// -----------------------------------------------------------------------------
// 1️⃣  Data‑generation helpers
// -----------------------------------------------------------------------------
const NUM_ELEMENTS: usize = 100_000_000; // 100 M numbers
const NUM_WORKERS: usize = 8;            // 8 parallel workers
const ITERATIONS: usize = 10_000;        // number of times we run the loop

fn generate_random_numbers() -> Vec<u64> {
    let mut rng = rand::thread_rng();
    let mut data = Vec::with_capacity(NUM_ELEMENTS);
    for _ in 0..NUM_ELEMENTS {
        data.push(rng.gen::<u64>());
    }
    data
}

fn shuffle(data: &mut [u64]) {
    let mut rng = rand::thread_rng();
    for i in (1..data.len()).rev() {
        let j = rng.gen_range(0..=i);
        data.swap(i, j);
    }
}

// -----------------------------------------------------------------------------
// 2️⃣  Main benchmark
// -----------------------------------------------------------------------------
fn main() {
    // 2.1  Prepare the data once (outside the timed loop)
    let mut data = generate_random_numbers();
    shuffle(&mut data);
    let data = Arc::new(data); // share among workers

    let ops_per_worker = NUM_ELEMENTS / (NUM_WORKERS * 100);

    // 2.2  Create the thread‑pool *once* – 8 OS threads
    let pool = ThreadPool::new(NUM_WORKERS);

    let start = Instant::now();

    // -------------------------------------------------------------------------
    // 3️⃣  Run the same workload many times
    // -------------------------------------------------------------------------
    for _ in 0..ITERATIONS {
        // Atomic accumulator – lock‑free
        let total_sum = Arc::new(AtomicU64::new(0));

        // Submit one job per worker
        for w in 0..NUM_WORKERS {
            let data = Arc::clone(&data);
            let sum_ref = Arc::clone(&total_sum); // <‑ clone the *pointer*
            let start_idx = w * ops_per_worker * 100;
            let end_idx = start_idx + ops_per_worker * 100;

            pool.execute(move || {
                // Sum every 100‑th element in this slice
                let mut local = 0u64;
                for i in (start_idx..end_idx).step_by(100) {
                    local += data[i];
                }
                // Add the local result to the global accumulator
                sum_ref.fetch_add(local, Ordering::Relaxed);
            });
        }

        // Wait until all jobs for this iteration are finished
        pool.join();

        // Keep the compiler from optimizing the whole loop away
        let _ = total_sum.load(Ordering::Relaxed);
    }

    // -------------------------------------------------------------------------
    // 4️⃣  Report
    // -------------------------------------------------------------------------
    println!("Rust total time: {:.3} s", start.elapsed().as_secs_f64());
}
