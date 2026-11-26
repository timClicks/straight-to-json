# straight_to_json

Avoid `.unwrap()` when producing JSON.

Use this for data models built from JSON-compatible types, where repeatedly
handling an impossible serialisation error obscures the application code. Use
`serde_json` directly for arbitrary custom serialisers or fallible I/O.

## Quick start

```rust
use straight_to_json::{infallible_to_json, ToJson};

#[infallible_to_json] // implements serde::Serialize
struct Record<T> {
    name: String,
    values: Vec<Option<T>>,
}

let record = Record {
    name: "tūī".into(),
    values: vec![Some('v'), None],
};

let json: String = record.to_json();
assert_eq!(json, r#"{"name":"tūī","values":[42,null]}"#);
```


## What the guarantee means

This crate adds an `InfallibleToJson` trait, a marker for types whose 
serialisers always produce a JSON value.

The extension delegates directly to `serde_json::to_string`: one serialisation
pass, no intermediate `Value`, no output validation, and no extra allocations
beyond those made by serde_json. It retains a defensive error check. Allocation
failure and stack exhaustion remain possible.

The guarantee concerns successful JSON encoding. It does not promise round-trip
equality, deterministic object ordering, or lossless numbers in other consumers.
An incorrect manual marker implementation can also violate it; see
[manual implementations](#manual-implementations).

## Output and allocation

| Method | Output | Allocation behaviour |
| --- | --- | --- |
| `to_json()` | Compact `String` | New output allocation |
| `to_json_pretty()` | Indented `String` | New output allocation |
| `to_json_vec()` | Compact UTF-8 `Vec<u8>` | New output allocation |
| `append_json(&mut buffer)` | Compact bytes appended to a `Vec<u8>` | Reuses spare capacity |

## Supported types

- Primitive values: `()`, `bool`, `char`, all integer types, `f32`, `f64`, `str`.
- Owned strings: `String`.
- Containers whose elements implement the marker: `Option`, `Vec`, slices,
  Serde-supported arrays, `Box`, and tuples with up to 16 elements.
- Maps: `BTreeMap<String, V>` and `HashMap<String, V, S>` with marked values.
- Derived structs, newtypes, tuple structs, and externally tagged, adjacently
  tagged, and untagged enums whose serialised fields implement the marker.

References (`&T` and `&mut T`) propagate the guarantee, including borrowed
strings and slices. See `cargo run --example borrowed` for a borrowed data model.

Additional standard types are supported:

- `VecDeque`, `LinkedList`, `BinaryHeap`, `BTreeSet`, and `HashSet` with marked elements.
- `Result<T, E>` when both variants are marked; JSON uses `{"Ok":...}` or `{"Err":...}`.
- `Cow<str>` and `Cow<[T]>` with marked elements, in either borrowed or owned form.
- `Wrapping`, `Saturating`, `Reverse`, `Range`, `RangeFrom`, `RangeTo`, and
  `RangeInclusive` with marked inner types.
- All signed and unsigned `NonZero` integer types, `Duration`, and `PhantomData<T>`.
- `serde_json::Value` and `serde_json::Number` for dynamic JSON data.
- `Rc<T>` and `Arc<T>` with marked contents when the `rc` feature is enabled.
  Shared contents are serialised on every occurrence; identity is not preserved.

Non-finite floats become `null`, following serde_json. All 128-bit integers can
be written as JSON text. This does not provide round-trip conversion to 
`serde_json::Value` or lossless interpretation by consumers with smaller 
numeric representations, but does enable the general checks.

## Manually implementating InfallibleToJson

The unsafe contract of `InfallibleToJson` requires every value to serialise 
successfully as exactly one valid JSON value, including nested fields and callbacks.

```rust
use serde::Serialize;
use straight_to_json::InfallibleToJson;

#[derive(Serialize)]
struct Record { value: u32 }

// SAFETY: The derived serialiser emits one JSON object, and its only field
// implements the marker. There are no custom serialisers or Serde attributes.
unsafe impl InfallibleToJson for Record {}
```

## Contributing

CI checks the supported Rust baseline and stable Rust on Linux, macOS, and
Windows, plus rustdoc, Clippy, formatting, and a renamed-dependency consumer.
See [CONTRIBUTING.md](CONTRIBUTING.md) for the architecture, validation commands,
contract review guidance, and release requirements.

## Licence

Licensed under either the [MIT licence](LICENSE-MIT) or the
[Apache Licence, Version 2.0](LICENSE-APACHE), at your option.
