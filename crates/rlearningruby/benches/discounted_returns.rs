use rlearningruby::discounted_returns;
use std::{hint::black_box, time::Instant};

fn main() {
    let smoke = std::env::var("RLEARNING_BENCH_MODE").as_deref() == Ok("smoke");
    let batches = if smoke { 3 } else { 21 };

    for length in [1_024, 65_536] {
        let rewards = vec![1.0; length];
        let repetitions = if smoke { 1 } else { (1 << 20) / length };
        let calculate = || discounted_returns(black_box(&rewards), black_box(0.99)).unwrap();

        for _ in 0..3 {
            black_box(calculate());
        }
        let mut samples = Vec::with_capacity(batches);
        for _ in 0..batches {
            let start = Instant::now();
            for _ in 0..repetitions {
                black_box(calculate());
            }
            samples.push(start.elapsed().as_nanos() / repetitions as u128);
        }

        let mut sorted = samples.clone();
        sorted.sort_unstable();
        let median = sorted[batches / 2];
        println!(
            "{{\"benchmark\":\"discounted_returns\",\"backend\":\"cpu\",\"dtype\":\"f64\",\"length\":{length},\"iterations_per_sample\":{repetitions},\"median_ns\":{median},\"samples_ns\":{samples:?}}}"
        );
    }
}
