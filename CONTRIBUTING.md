# Contributing

Keep changes focused on dependable JSON serialisation with little runtime
overhead. Use New Zealand spelling in prose and preserve established Rust and
Serde names in code.

## Project layout

| Path | Responsibility |
| --- | --- |
| `src/lib.rs` | Marker contract, extension methods, and standard implementations |
| `derive/src/lib.rs` | Attribute validation and generated implementations |
| `tests/serialization.rs` | Runtime behaviour and standard types |
| `tests/derive.rs` | Generated code exercised by Rust and Serde |
| `tests/ui.rs`, `tests/ui/` | Compiler rejection of unsupported serialisers and attributes |
| `tests/fixtures/renamed/` | Independent consumer with a renamed dependency |
| `examples/borrowed.rs` | Borrowed data and buffer reuse |
| `benches/serialisation.rs` | Comparison with equivalent Serde JSON calls |

The runtime crate delegates encoding to Serde JSON. The procedural macro
generates both `Serialize` and `InfallibleToJson`: it must control the
serialiser whose behaviour it promises. The generated marker requires every
serialised field to carry the marker; skipped fields do not need it.

## Review the contract first

A new marker implementation promises successful encoding for **every value** of
its type, including nested serialisation and callbacks. Document that argument
beside the implementation. Check all output methods, including pretty output
and appending to an existing buffer.

Consider behaviours that can fail even when field types look harmless:

- Custom serialisers and conversion or predicate callbacks.
- Unsupported map keys or enum representations.
- Borrowing, poisoning, platform encodings, and user-defined trait methods.
- Serde JSON features enabled elsewhere in a dependency graph.

The marker is a correctness contract, not permission to introduce undefined
behaviour. Preserve the defensive error check. Never use `unwrap_unchecked` or
assume a manually implemented marker makes an unchecked operation safe.

When changing attribute support, test both the accepted form and the rejected
form that motivates the restriction. Parser tests establish diagnostics;
compiler tests establish that the generated Rust and its bounds actually work.
Keep unknown Serde attributes rejected until their effect has been reviewed.

## Validate changes

Use Rust 1.89 or later. From the repository root:

```sh
cargo test --workspace --all-features --locked
cargo check --lib --no-default-features --locked
cargo test --no-default-features --locked
cargo test --no-default-features --features rc --locked
cargo test --workspace --locked --features serde_json/raw_value,serde_json/arbitrary_precision,serde_json/preserve_order
cargo clippy --workspace --all-targets --all-features --locked -- -D warnings
cargo fmt --all --check
cargo doc --workspace --no-deps --all-features --locked
cargo run --manifest-path tests/fixtures/renamed/Cargo.toml
cargo run --example borrowed --locked
```

CI also denies rustdoc warnings and checks the minimum supported Rust version.
Test the library with default features disabled independently: workspace feature
unification can otherwise hide an accidental dependence on the derive feature.
CI tests Serde JSON's `raw_value`, `arbitrary_precision`, and `preserve_order`
features individually as well as together. Downstream dependencies can enable
these features without this crate opting in itself. Dependency lower bounds
reflect the versions used to audit the marker implementations; lowering them
requires checking that those versions honour the same contract.

For performance changes, run `cargo bench --bench serialisation`. Compare
equivalent output and allocation strategies under the same toolchain and
machine conditions. Report the toolchain, hardware, and workload with any
results. The benchmark is a smoke check; small timing differences do not
establish a performance improvement. Preserve the direct serialisation path
and buffer reuse without adding an intermediate JSON value or validation pass.

## Preparing a release

Before publishing, set the source repository URL in both manifests and confirm
that both licence files are included in each package. Do not substitute guessed
repository information.

Keep the package versions and the main crate's derive dependency aligned.
Inspect and verify the derive package first:

```sh
cargo package -p straight_to_json_derive --locked
cargo package -p straight_to_json --list
```

Publish the derive crate before the main crate. Full verification with
`cargo package -p straight_to_json --locked` needs the matching derive
version to be available from the registry. Check the packaged files and rendered
documentation before publishing either crate.
