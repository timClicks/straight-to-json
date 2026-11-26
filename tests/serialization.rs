//! Runtime contract checks across every supported JSON output path.

use serde::Serialize;
use std::collections::{BTreeMap, HashMap};
use straight_to_json::{InfallibleToJson, ToJson};

fn assert_json<T: InfallibleToJson + ?Sized>(value: &T, expected: &str) {
    assert_eq!(value.to_json(), expected);
    assert_eq!(value.to_json_vec(), expected.as_bytes());
    let mut buffer = b"existing bytes:".to_vec();
    let prefix_len = buffer.len();
    value.append_json(&mut buffer);
    assert_eq!(&buffer[..prefix_len], b"existing bytes:");
    assert_eq!(&buffer[prefix_len..], expected.as_bytes());
    // Check the output independently, rather than only comparing with Serde.
    let parsed = serde_json::from_str::<serde_json::Value>(expected).unwrap();
    let pretty = serde_json::from_str::<serde_json::Value>(&value.to_json_pretty()).unwrap();
    assert_eq!(pretty, parsed);
}

#[test]
fn primitive_values() {
    assert_json(&(), "null");
    assert_json(&true, "true");
    assert_json(&false, "false");
    assert_json(&'🦀', "\"🦀\"");
    assert_json(&'\n', r#""\n""#);
    assert_json("tūī\n\"\\\0", r#""tūī\n\"\\\u0000""#);
    assert_json(&String::new(), "\"\"");

    macro_rules! check_integers {
        ($($ty:ty),*) => {$(
            assert_json(&<$ty>::MIN, &<$ty>::MIN.to_string());
            assert_json(&<$ty>::MAX, &<$ty>::MAX.to_string());
        )*};
    }
    check_integers!(
        i8, i16, i32, i64, i128, isize, u8, u16, u32, u64, u128, usize
    );
}

#[test]
fn floats_including_non_finite_values() {
    assert_json(&1.5_f32, "1.5");
    assert_json(&1.5_f64, "1.5");
    assert_json(&-0.0_f64, "-0.0");
    for value in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
        assert_json(&value, "null");
    }
    for value in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        assert_json(&value, "null");
    }
}

#[test]
fn strings_round_trip_controls_and_unicode_boundaries() {
    // Include every ASCII control character and each UTF-8 width boundary,
    // including both sides of the surrogate range (which Rust strings exclude).
    let mut text: String = ('\0'..='\u{1f}').collect();
    text.push_str("\"\\/\u{7f}\u{80}\u{7ff}\u{800}\u{d7ff}\u{e000}\u{ffff}\u{10000}\u{10ffff}");
    text.push_str("tūī e\u{301} 🦀");
    for json in [text.to_json(), text.to_json_pretty()] {
        assert_eq!(serde_json::from_str::<String>(&json).unwrap(), text);
        assert!(json.bytes().all(|byte| byte >= b' '));
    }
    assert_eq!(
        serde_json::from_slice::<String>(&text.to_json_vec()).unwrap(),
        text
    );
}

#[test]
fn containers_propagate_the_guarantee() {
    assert_json(&None::<u32>, "null");
    assert_json(&Some(42_u32), "42");
    assert_json(&vec![Some(1_u32), None], "[1,null]");
    assert_json(&[1_u32, 2, 3], "[1,2,3]");
    assert_json([1_u32, 2, 3].as_slice(), "[1,2,3]");
    assert_json(&Vec::<u32>::new(), "[]");
    assert_json(&[0_u32; 0], "[]");
    assert_json(&Box::<str>::from("tūī"), "\"tūī\"");
    assert_json(&(true,), "[true]");
    assert_json(&(true, String::from("tūī"), 42_u32), "[true,\"tūī\",42]");
    assert_json(
        &(
            0_u8, 1_u8, 2_u8, 3_u8, 4_u8, 5_u8, 6_u8, 7_u8, 8_u8, 9_u8, 10_u8, 11_u8, 12_u8, 13_u8,
            14_u8, 15_u8,
        ),
        "[0,1,2,3,4,5,6,7,8,9,10,11,12,13,14,15]",
    );
    assert_json(
        &BTreeMap::from([(String::from("value"), 42_u32)]),
        r#"{"value":42}"#,
    );
    assert_json(
        &HashMap::from([(String::from("value"), 42_u32)]),
        r#"{"value":42}"#,
    );
}

#[test]
fn manual_marker_implementation() {
    #[derive(Serialize)]
    struct Record {
        value: u32,
    }
    // SAFETY: Derived struct serialiser, no Serde attributes, guaranteed field.
    unsafe impl InfallibleToJson for Record {}
    assert_json(&Record { value: 42 }, r#"{"value":42}"#);
}

#[test]
#[should_panic(expected = "InfallibleToJson contract violated")]
fn a_broken_unsafe_implementation_panics_defensively() {
    struct Broken;
    impl Serialize for Broken {
        fn serialize<S: serde::Serializer>(&self, _: S) -> Result<S::Ok, S::Error> {
            Err(serde::ser::Error::custom("deliberate test error"))
        }
    }
    // Intentionally violates the contract to exercise the defensive error path.
    // No unsafe operations depend on the contract.
    unsafe impl InfallibleToJson for Broken {}
    let _ = Broken.to_json();
}

#[test]
fn every_output_path_serialises_once() {
    use std::cell::Cell;

    struct Counted(Cell<usize>);
    impl Serialize for Counted {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
            self.0.set(self.0.get().saturating_add(1));
            serializer.serialize_u32(42)
        }
    }
    // SAFETY: Every call emits one supported scalar. The counter cannot overflow
    // and neither introduces failure nor changes the JSON representation.
    unsafe impl InfallibleToJson for Counted {}

    let value = Counted(Cell::new(0));
    assert_eq!(value.to_json(), "42");
    assert_eq!(value.0.get(), 1);
    assert_eq!(value.to_json_pretty(), "42");
    assert_eq!(value.0.get(), 2);
    assert_eq!(value.to_json_vec(), b"42");
    assert_eq!(value.0.get(), 3);
    let mut buffer = Vec::new();
    value.append_json(&mut buffer);
    assert_eq!(buffer, b"42");
    assert_eq!(value.0.get(), 4);
}

#[test]
fn every_output_path_checks_errors_and_append_preserves_the_prefix() {
    use serde::ser::SerializeSeq;
    use std::panic::{AssertUnwindSafe, catch_unwind};

    struct Broken;
    impl Serialize for Broken {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
            let mut sequence = serializer.serialize_seq(Some(2))?;
            sequence.serialize_element(&42)?;
            Err(serde::ser::Error::custom("deliberate test error"))
        }
    }
    // Intentionally violates the contract to test defensive error handling.
    // No unsafe operations depend on the contract.
    unsafe impl InfallibleToJson for Broken {}

    assert!(catch_unwind(|| Broken.to_json()).is_err());
    assert!(catch_unwind(|| Broken.to_json_pretty()).is_err());
    assert!(catch_unwind(|| Broken.to_json_vec()).is_err());
    let mut buffer = b"prefix:".to_vec();
    assert!(catch_unwind(AssertUnwindSafe(|| Broken.append_json(&mut buffer))).is_err());
    // Appending is deliberately not transactional: completed bytes remain on
    // a contract violation, but the caller's preceding data is still intact.
    assert_eq!(buffer, b"prefix:[42");
}

#[test]
fn borrowed_values_propagate_the_guarantee() {
    assert_json(&Some("tūī"), r#""tūī""#);
    assert_json(&vec!["one", "two"], r#"["one","two"]"#);
    let mut value = 42_u32;
    assert_json(&Some(&mut value), "42");
    assert_json(&Some(&[1_u8, 2][..]), "[1,2]");
}

#[test]
fn output_formats_and_buffer_reuse() {
    let value = BTreeMap::from([("bird".to_owned(), "tūī\n")]);
    let compact = r#"{"bird":"tūī\n"}"#;
    assert_eq!(value.to_json_vec(), compact.as_bytes());
    assert_eq!(value.to_json_pretty(), "{\n  \"bird\": \"tūī\\n\"\n}");
    let mut buffer = Vec::with_capacity(1024);
    let allocation = buffer.as_ptr();
    buffer.extend_from_slice(b"prefix:");
    value.append_json(&mut buffer);
    assert_eq!(&buffer[..7], b"prefix:");
    assert_eq!(&buffer[7..], compact.as_bytes());
    buffer.clear();
    "replacement".append_json(&mut buffer);
    assert_eq!(buffer, b"\"replacement\"");
    assert_eq!(buffer.as_ptr(), allocation);
}

#[test]
fn standard_collections_and_wrappers() {
    use std::borrow::Cow;
    use std::collections::{BTreeSet, BinaryHeap, HashSet, LinkedList, VecDeque};
    assert_json(&VecDeque::from([1_u8, 2]), "[1,2]");
    assert_json(&LinkedList::from([1_u8, 2]), "[1,2]");
    assert_json(&BTreeSet::from([2_u8, 1]), "[1,2]");
    // Heap and hash iteration order is deliberately unspecified.
    assert_json(&BinaryHeap::from([42_u8]), "[42]");
    assert_json(&HashSet::from([42_u8]), "[42]");
    assert_json(&Cow::Borrowed("tūī"), r#""tūī""#);
    assert_json(&Cow::<'_, str>::Owned("tūī".into()), r#""tūī""#);
    assert_json(&Cow::Borrowed(&[1_u8, 2][..]), "[1,2]");
    assert_json(&Cow::<'_, [u8]>::Owned(vec![1, 2]), "[1,2]");
    assert_json(&Ok::<_, String>(42_u8), r#"{"Ok":42}"#);
    assert_json(&Err::<u8, _>("failed"), r#"{"Err":"failed"}"#);
    assert_json(&std::num::Wrapping(42_u8), "42");
    assert_json(&std::num::Saturating(42_u8), "42");
    assert_json(&std::cmp::Reverse(42_u8), "42");
    struct NotSerialisable;
    assert_json(&std::marker::PhantomData::<NotSerialisable>, "null");
    assert_json(&(1_u8..2), r#"{"start":1,"end":2}"#);
    assert_json(&(1_u8..=2), r#"{"start":1,"end":2}"#);
    assert_json(&(1_u8..), r#"{"start":1}"#);
    assert_json(&(..2_u8), r#"{"end":2}"#);
    assert_json(&std::time::Duration::new(2, 3), r#"{"secs":2,"nanos":3}"#);
    macro_rules! check_nonzero {
        ($($name:ident),*) => {$(
            assert_json(&std::num::$name::MIN, &std::num::$name::MIN.to_string());
            assert_json(&std::num::$name::MAX, &std::num::$name::MAX.to_string());
        )*};
    }
    check_nonzero!(
        NonZeroU8,
        NonZeroU16,
        NonZeroU32,
        NonZeroU64,
        NonZeroU128,
        NonZeroUsize,
        NonZeroI8,
        NonZeroI16,
        NonZeroI32,
        NonZeroI64,
        NonZeroI128,
        NonZeroIsize
    );
}

#[cfg(feature = "rc")]
#[test]
fn shared_pointers_including_unsized_values() {
    assert_json(&std::rc::Rc::<str>::from("tūī"), r#""tūī""#);
    assert_json(&std::sync::Arc::<[u8]>::from([1, 2]), "[1,2]");
}

#[test]
fn dynamic_json_values_and_numbers() {
    let value = serde_json::json!({"bird": "tūī", "samples": [1, null, true]});
    assert_json(&value, r#"{"bird":"tūī","samples":[1,null,true]}"#);
    assert_json(&serde_json::Number::from(u64::MAX), "18446744073709551615");
    assert_json(&serde_json::Number::from_f64(1.5).unwrap(), "1.5");
}
