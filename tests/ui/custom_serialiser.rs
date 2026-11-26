// error: this Serde attribute cannot be checked
use straight_to_json::infallible_to_json;

#[infallible_to_json]
struct Record {
    #[serde(serialize_with = "custom")]
    value: u32,
}

fn main() {}
