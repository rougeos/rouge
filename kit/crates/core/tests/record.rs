//! A template list's records as they are kept (src/record.rs): the same values under the same names
//! as the JSON they came from, the names held once.

use std::ptr;

use kit_core::protocol::{Op, decode_batch_with};
use kit_core::record::{Record, Shape};
use kit_core::styles::StyleTable;
use serde_json::{Value, json};

/// Records as a batch brings them; `json` is their text, so that names keep the order written.
fn records(table: &mut StyleTable, json: &str) -> Vec<Record> {
    match decode_batch_with(table, &format!(r#"{{"ops": [["rd", 1, 0, 0, {json}]]}}"#)).unwrap().ops.remove(0) {
        Op::Records { records, .. } => records,
        _ => panic!(),
    }
}

fn shape(r: &Record) -> &Shape {
    match r {
        Record::Object(o) => o.shape(),
        _ => panic!("not an object: {r:?}"),
    }
}

/// Every name of `v`, at any depth, reads the same value in `r`.
fn assert_same(v: &Value, r: &Record) {
    assert_eq!(&r.to_value(), v);
    assert_eq!(serde_json::to_value(r).unwrap(), *v);
    if let Value::Object(o) = v {
        assert_eq!(r.values().len(), o.len());
        for (name, v) in o {
            assert_same(v, r.get(name).unwrap_or_else(|| panic!("no field {name}")));
        }
    }
}

#[test]
fn every_field_is_read_by_its_name_whatever_the_others_are() {
    let text = r#"[
        {"b": 1, "a": "x\n\"é", "c10": null, "c1": true, "C": -2.5, "": "empty", "é": [1, {"a": 2}, []], "d": {"a": {"b": 3}}},
        {"b": 10, "a": "y", "c10": 1, "C": 0, "": "", "é": [], "d": {}},
        {"a": "y", "b": 10, "C": 0, "c10": 1, "d": {}, "é": [], "": ""},
        {"a": 1}, {"b": 2}, {"b": {"b": {"a": 1, "b": 2}}, "a": [{"b": 1}, {"b": 2}]}, {},
        "text", null, 18446744073709551615, [[1, 2], [3]]
    ]"#;
    let sent: Vec<Value> = serde_json::from_str(text).unwrap();
    let mut table = StyleTable::default();
    // Twice: once with names that are new, once with names seen before.
    for _ in 0..2 {
        let read = records(&mut table, text);
        assert_eq!(read.len(), sent.len());
        for (v, r) in sent.iter().zip(&read) {
            assert_same(v, r);
            assert_same(v, &Record::from(v.clone()));
            assert!(r.get("missing").is_none());
        }
    }
}

#[test]
fn records_with_the_same_names_hold_them_once_also_across_batches() {
    let mut table = StyleTable::default();
    let first = records(&mut table, r#"[{"key": 1, "name": "a"}, {"key": 2, "name": "b"}]"#);
    let later = records(&mut table, r#"[{"key": 3, "name": "c"}, {"key": 4, "title": "d"}]"#);
    let is_one = |a: &Record, b: &Record| ptr::eq(shape(a).as_ptr(), shape(b).as_ptr());
    assert!(is_one(&first[0], &first[1]) && is_one(&first[0], &later[0]));
    assert!(!is_one(&later[0], &later[1]));
}

#[test]
fn a_name_written_twice_has_the_last_value() {
    let read = records(&mut StyleTable::default(), r#"[{"a": 1, "b": 2, "a": 3}]"#);
    assert_same(&json!({"a": 3, "b": 2}), &read[0]);
}

#[test]
fn a_batch_that_cannot_be_read_leaves_nothing_in_the_next() {
    let mut table = StyleTable::default();
    for broken in [r#"{"ops": [["rd", 1, 0, 0, [{"a": 1, "b": [1, {"c": 2"#, r#"{"ops": [["rd", 1, 0, 0, {"a": 1}]]}"#, r#"{"ops": [["rd", 1, 0, 0]]}"#, r#"{"ops": [["rd", 1, 0, 0, []]]} x"#] {
        assert!(decode_batch_with(&mut table, broken).is_err(), "{broken}");
    }
    assert_same(&json!({"a": 5, "b": [6]}), &records(&mut table, r#"[{"a": 5, "b": [6]}]"#)[0]);
}

#[test]
fn a_value_of_a_record_stays_small() {
    let size = size_of::<Record>();
    println!("a value of a record is {size} bytes");
    assert!(size <= 24, "a value of a record is {size} bytes: every row has one for each of its fields");
}

#[test]
fn names_that_only_one_record_has_do_not_gather() {
    let mut table = StyleTable::default();
    let kept = records(&mut table, r#"[{"kept": 1}]"#);
    let each: Vec<String> = (0..10_000).map(|i| format!(r#"{{"name {i}": {i}, "in": {{"kept": {i}}}}}"#)).collect();
    let read = records(&mut table, &format!("[{}]", each.join(",")));
    for (i, r) in read.iter().enumerate() {
        assert_same(&json!({format!("name {i}"): i, "in": {"kept": i}}), r);
    }
    assert!(table.records.len() <= 1100, "{} names are remembered", table.records.len());
    assert_same(&json!({"kept": 1}), &kept[0]);
}

#[test]
fn a_named_picture_is_an_object_of_that_one_number() {
    let of = |v: Value| Record::from(v).number_named("pixels");
    assert_eq!(of(json!({"pixels": 7})), Some(7));
    for other in [json!({"pixels": "no"}), json!({"pixels": 7, "x": 1}), json!({"gls": 7}), json!({}), json!(7), json!(null), json!({"pixels": -1})] {
        assert_eq!(of(other), None);
    }
}
