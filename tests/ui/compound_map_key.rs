// error: InfallibleToJson
use straight_to_json::{ToJson, infallible_to_json};
use std::collections::BTreeMap;

#[infallible_to_json]
struct Record<T> {
    value: T,
}

fn main() {
    Record {
        value: BTreeMap::from([((1_u8, 2_u8), 3_u8)]),
    }
    .to_json();
}
