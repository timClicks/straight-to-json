//! Serialise borrowed data and reuse a buffer for newline-delimited JSON.

use straight_to_json::{ToJson, infallible_to_json};

#[infallible_to_json]
#[serde(rename_all = "camelCase")]
struct Reading<'a> {
    sensor_name: &'a str,
    samples: &'a [f64],
}

fn main() {
    let reading = Reading {
        sensor_name: "kākāpō",
        samples: &[18.5, 19.0],
    };
    println!("{}", reading.to_json_pretty());

    // Reuse one allocation when producing newline-delimited JSON.
    let mut buffer = Vec::with_capacity(1024);
    for _ in 0..2 {
        reading.append_json(&mut buffer);
        buffer.push(b'\n');
    }
    assert_eq!(buffer.iter().filter(|&&byte| byte == b'\n').count(), 2);
}
