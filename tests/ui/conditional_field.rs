// error: conditional fields, variants, and cfg_attr cannot be checked
use straight_to_json::infallible_to_json;

#[infallible_to_json]
struct Record {
    #[cfg_attr(all(), serde(serialize_with = "custom"))]
    value: u32,
}

fn main() {}
