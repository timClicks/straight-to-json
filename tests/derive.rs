//! Behaviour of checked Serde implementations across supported representations.
#![cfg(feature = "derive")]

use serde::Serialize;
use straight_to_json::{ToJson, infallible_to_json};

#[test]
fn nested_generic_records_and_renames() {
    #[infallible_to_json]
    #[serde(rename_all = "camelCase")]
    struct Record<T>
    where
        T: Clone,
    {
        bird_name: String,
        values: Vec<Option<T>>,
    }
    #[infallible_to_json]
    struct Envelope<T>(T);
    let value = Envelope(Record {
        bird_name: "tūī".into(),
        values: vec![Some(42_u32), None],
    });
    assert_eq!(value.to_json(), r#"{"birdName":"tūī","values":[42,null]}"#);
}

#[test]
fn skipped_fields_do_not_require_serialize_or_the_marker() {
    struct NotSerializable;
    #[infallible_to_json]
    struct Record<'a, T> {
        value: u32,
        #[serde(skip)]
        _ignored: &'a T,
    }
    let value = Record {
        value: 42,
        _ignored: &NotSerializable,
    };
    assert_eq!(value.to_json(), r#"{"value":42}"#);
}

#[test]
fn associated_types_and_existing_where_clauses() {
    trait Source {
        type Value;
    }
    struct NotSerializable;
    impl Source for NotSerializable {
        type Value = u32;
    }
    #[infallible_to_json]
    #[serde(bound(serialize = "T::Value: Serialize"))]
    struct Record<T: Source>
    where
        T::Value: Clone,
    {
        value: T::Value,
    }
    let value = Record::<NotSerializable> { value: 42 };
    assert_eq!(value.to_json(), r#"{"value":42}"#);
}

#[test]
fn structs_and_const_generics() {
    #[infallible_to_json]
    struct Unit;
    #[infallible_to_json]
    struct Tuple(u32, bool);
    #[infallible_to_json]
    #[serde(transparent)]
    struct Transparent(String);
    #[infallible_to_json]
    struct Array<const N: usize>
    where
        [u32; N]: Serialize,
    {
        values: [u32; N],
    }
    assert_eq!(Unit.to_json(), "null");
    assert_eq!(Tuple(42, true).to_json(), "[42,true]");
    assert_eq!(Transparent("tūī".into()).to_json(), "\"tūī\"");
    assert_eq!(
        Array { values: [1, 2, 3] }.to_json(),
        r#"{"values":[1,2,3]}"#
    );
}

#[test]
fn externally_tagged_enums() {
    #[infallible_to_json]
    #[serde(rename_all = "snake_case")]
    enum Event<T> {
        Unit,
        NewType(T),
        Tuple(T, bool),
        Struct { value: T },
    }
    assert_eq!(Event::<u32>::Unit.to_json(), "\"unit\"");
    assert_eq!(Event::NewType(42_u32).to_json(), r#"{"new_type":42}"#);
    assert_eq!(
        Event::Tuple(42_u32, true).to_json(),
        r#"{"tuple":[42,true]}"#
    );
    assert_eq!(
        Event::Struct { value: 42_u32 }.to_json(),
        r#"{"struct":{"value":42}}"#
    );
}

#[test]
fn adjacent_and_untagged_enums() {
    #[infallible_to_json]
    #[serde(tag = "kind", content = "data")]
    enum Adjacent {
        Number(u32),
        Unit,
    }
    #[infallible_to_json]
    #[serde(untagged)]
    enum Untagged {
        Number(u32),
        Record { value: bool },
    }
    assert_eq!(
        Adjacent::Number(42).to_json(),
        r#"{"kind":"Number","data":42}"#
    );
    assert_eq!(Adjacent::Unit.to_json(), r#"{"kind":"Unit"}"#);
    assert_eq!(Untagged::Number(42).to_json(), "42");
    assert_eq!(
        Untagged::Record { value: true }.to_json(),
        r#"{"value":true}"#
    );
}

#[test]
fn explicit_crate_path() {
    use straight_to_json as json;
    #[infallible_to_json(crate = "json")]
    struct Record(u32);
    assert_eq!(Record(42).to_json(), "42");
}

#[test]
fn works_with_other_derives_and_standard_serde_apis() {
    #[infallible_to_json]
    #[derive(Debug, Clone, serde::Deserialize, PartialEq)]
    #[serde(rename_all = "camelCase")]
    struct Reading {
        #[serde(alias = "old_sensor_id")]
        sensor_id: u32,
        samples: Vec<f64>,
    }
    let reading = Reading {
        sensor_id: 42,
        samples: vec![18.5, 19.0],
    };
    let cloned = reading.clone();
    let json = serde_json::to_string(&reading).unwrap();
    assert_eq!(json, cloned.to_json());
    assert_eq!(json, r#"{"sensorId":42,"samples":[18.5,19.0]}"#);
    assert_eq!(serde_json::from_str::<Reading>(&json).unwrap(), reading);
    assert_eq!(
        serde_json::from_str::<Reading>(r#"{"old_sensor_id":42,"samples":[18.5,19.0]}"#).unwrap(),
        reading
    );
}

#[test]
fn deserialisation_names_and_field_names_cannot_activate_json_protocols() {
    // Only serialised container/variant names select serde_json's private
    // protocols. Reserved-looking field names remain ordinary JSON keys.
    #[infallible_to_json]
    #[serde(rename(deserialize = "$serde_json::private::RawValue"))]
    struct Record {
        #[serde(rename = "$serde_json::private::RawValue")]
        text: String,
    }
    let value = Record {
        text: "not JSON".into(),
    };
    assert_eq!(
        value.to_json(),
        r#"{"$serde_json::private::RawValue":"not JSON"}"#
    );
}

// The generated marker must disappear along with the original type.
#[infallible_to_json]
#[cfg(any())]
struct Disabled;

#[test]
fn borrowed_fields_and_standard_wrappers() {
    #[infallible_to_json]
    struct Record<'a> {
        name: &'a str,
        samples: &'a [u32],
        label: std::borrow::Cow<'a, str>,
    }
    let record = Record {
        name: "tūī",
        samples: &[1, 2],
        label: std::borrow::Cow::Borrowed("bird"),
    };
    assert_eq!(
        record.to_json(),
        r#"{"name":"tūī","samples":[1,2],"label":"bird"}"#
    );
}
