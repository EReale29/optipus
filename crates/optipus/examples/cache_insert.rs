//! Measure replacement insertion with an unchanged population of pinned entries.
//! Run with `cargo run --release -p optipus --example cache_insert`.
use optipus::cache::MemoryCache;
use std::hint::black_box;
use std::time::Instant;

fn main() {
    const INSERTIONS: usize = 20_000;
    const TRIALS: usize = 3;
    println!("pinned_entries,insertions,median_ns_per_insert");
    for count in [128, 1024, 8192] {
        let mut timings = Vec::new();
        for _ in 0..TRIALS {
            let mut cache = MemoryCache::new(count + 1);
            for key in 1..=count {
                cache.insert(key, key, 1).unwrap();
                cache.pin(&key);
            }
            // Reserve the unpinned replacement slot before starting the clock.
            cache.insert(0, 0, 1).unwrap();
            let start = Instant::now();
            for value in 0..INSERTIONS {
                black_box(cache.insert(black_box(0), black_box(value), 1).unwrap());
            }
            timings.push(start.elapsed().as_nanos() / INSERTIONS as u128);
            assert_eq!(cache.len(), count + 1);
            assert_eq!(cache.used(), count + 1);
            black_box(cache);
        }
        timings.sort_unstable();
        println!("{count},{INSERTIONS},{}", timings[TRIALS / 2]);
    }
}
