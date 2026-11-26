// error: infallible_to_json selects the Serde implementation
use straight_to_json::infallible_to_json;

#[infallible_to_json]
#[serde(crate = "other")]
struct Record;

fn main() {}
