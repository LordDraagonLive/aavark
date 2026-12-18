use std::{hint::black_box, time::Instant};

pub fn timed<T>(work: impl FnOnce() -> T) -> (T, u128) {
    let start = Instant::now();
    let value = black_box(work());
    (value, start.elapsed().as_nanos())
}

pub fn summarize(label: &str, samples: &[u128]) {
    assert!(!samples.is_empty());
    let mut ordered = samples.to_vec();
    ordered.sort_unstable();
    let percentile = |p: usize| ordered[(ordered.len() * p).div_ceil(100) - 1];
    println!(
        "{label} n={} median_ns={} p95_ns={} total_ns={}",
        ordered.len(),
        percentile(50),
        percentile(95),
        ordered.iter().sum::<u128>()
    );
}
