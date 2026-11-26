//! Dependency-free smoke benchmark; run with `cargo bench --bench serialisation`.
use std::hint::black_box;
use std::time::{Duration, Instant};
use straight_to_json::{ToJson, infallible_to_json};

#[infallible_to_json]
struct Record<'a> {
    name: &'a str,
    samples: Vec<f64>,
}

fn measure(label: &str, mut run: impl FnMut()) {
    // Warm up before timing. Each sample runs long enough to reduce clock noise.
    for _ in 0..1_000 {
        run();
    }
    let mut samples = Vec::with_capacity(7);
    for _ in 0..7 {
        let start = Instant::now();
        let mut iterations = 0_u64;
        while start.elapsed() < Duration::from_millis(100) {
            for _ in 0..100 {
                run();
            }
            iterations += 100;
        }
        samples.push(start.elapsed().as_nanos() as f64 / iterations as f64);
    }
    samples.sort_by(f64::total_cmp);
    println!("{label:28} {:>10.1} ns/value (median)", samples[3]);
}

fn main() {
    for size in [8, 1024] {
        let value = Record {
            name: "tūī\n\"escaped\"",
            samples: (0..size).map(|i| f64::from(i) / 10.0).collect(),
        };
        println!("\n{size} floating-point samples");
        assert_eq!(value.to_json(), serde_json::to_string(&value).unwrap());
        measure("serde_json::to_string", || {
            black_box(serde_json::to_string(black_box(&value)).unwrap());
        });
        measure("to_json", || {
            black_box(black_box(&value).to_json());
        });
        let mut buffer = Vec::with_capacity(value.to_json_vec().len());
        measure("serde_json::to_writer reused", || {
            buffer.clear();
            serde_json::to_writer(&mut buffer, black_box(&value)).unwrap();
            black_box(&buffer);
        });
        measure("append_json reused", || {
            buffer.clear();
            black_box(&value).append_json(&mut buffer);
            black_box(&buffer);
        });
    }
}
