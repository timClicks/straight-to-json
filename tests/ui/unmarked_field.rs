// error: InfallibleToJson
use straight_to_json::infallible_to_json;

#[infallible_to_json]
struct Record {
    value: std::time::SystemTime,
}

fn main() {}
