// error: conflicting implementations
use straight_to_json::{__serde as serde, infallible_to_json};

#[infallible_to_json]
struct Record;

impl serde::Serialize for Record {
    fn serialize<S: serde::Serializer>(&self, _: S) -> Result<S::Ok, S::Error> {
        Err(serde::ser::Error::custom("deliberate error"))
    }
}

fn main() {}
