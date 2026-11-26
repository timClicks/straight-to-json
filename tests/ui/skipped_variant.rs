// error: skipped enum variants cannot guarantee JSON serialisation
use straight_to_json::infallible_to_json;

#[infallible_to_json]
enum Event {
    #[serde(skip)]
    Hidden,
    Visible,
}

fn main() {}
