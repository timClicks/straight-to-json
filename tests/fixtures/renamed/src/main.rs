use r#type::{ToJson, infallible_to_json};

#[infallible_to_json]
struct Record {
    value: u32,
}

fn main() {
    assert_eq!(Record { value: 42 }.to_json(), r#"{"value":42}"#);
}
