# straight_to_json_derive

Implementation of `#[infallible_to_json]` for `straight_to_json`.
Use the attribute re-exported by the main crate; a direct dependency on this
procedural macro crate is unnecessary.

The attribute generates Serde's `Serialize` implementation and an audited marker
together, rejects potentially fallible Serde attributes, and requires each
serialised field to implement `InfallibleToJson`.

```rust
use straight_to_json::{ToJson, infallible_to_json};

#[infallible_to_json]
#[serde(rename_all = "camelCase")]
struct Reading<'a> {
    sensor_name: &'a str,
    value: u32,
}

let reading = Reading { sensor_name: "tūī", value: 42 };
assert_eq!(reading.to_json(), r#"{"sensorName":"tūī","value":42}"#);
```

Do not add a separate `Serialize` derive. Other derives can accompany the
attribute. Dependency renaming is detected automatically; an explicit library
path can be supplied with
`#[infallible_to_json(crate = "path::to::straight_to_json")]`.

The main crate documents the supported types, rejected attributes, and manual
marker contract. This crate requires Rust 1.89 or later.

Licensed under either the MIT licence or the Apache Licence, Version 2.0, at
your option. Both licence texts are included in the package.
