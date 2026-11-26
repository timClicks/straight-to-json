// error: reserved serde_json names cannot guarantee ordinary JSON serialisation
use straight_to_json::infallible_to_json;

#[infallible_to_json]
#[serde(tag = "kind", content = "data")]
enum Event {
    #[serde(rename(serialize = "$serde_json::private::RawValue"))]
    Raw {
        #[serde(rename = "$serde_json::private::RawValue")]
        value: String,
    },
}

fn main() {}
