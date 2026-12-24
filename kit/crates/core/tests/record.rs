//! A template list's records as they are kept (src/record.rs): the same values under the same names
//! as the JSON they came from, the names held once.

use kit_core::protocol::{Op, decode_batch_with};
use kit_core::record::{Record, Shapes};
use kit_core::styles::StyleTable;
use serde_json::{Value, json};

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
    let mut shapes = Shapes::default();
    let all = [
        json!({"b": 1, "a": "x", "c10": null, "c1": true, "C": -2.5, "": "empty", "é": [1, {"a": 2}], "d": {"a": {"b": 3}}}),
        // The names of the first but one, before and after where that one stood.
        json!({"b": 10, "a": "y", "c10": 1, "C": 0, "": "", "é": [], "d": {}}),
        json!({"a": 1}),
        json!({"b": 2}),
        json!({}),
        json!("text"),
        json!(null),
        json!([{"a": 1}, {"a": 2}]),
        json!(18446744073709551615u64),
    ];
    let read: Vec<Record> = all.iter().map(|v| Record::read(v.clone(), &mut shapes)).collect();
    for (v, r) in all.iter().zip(&read) {
        assert_same(v, r);
        assert!(r.get("missing").is_none());
    }
    assert!(read[2].get("b").is_none() && read[3].get("a").is_none());
}

#[test]
fn records_with_the_same_names_hold_them_once_also_across_batches() {
    let mut table = StyleTable::default();
    let mut records = |list: Value| {
        let batch = json!({"ops": [["rd", 1, 0, 0, list]]}).to_string();
        match decode_batch_with(&mut table, &batch).unwrap().ops.remove(0) {
            Op::Records { records, .. } => records,
            _ => panic!(),
        }
    };
    let first = records(json!([{"key": 1, "name": "a"}, {"name": "b", "key": 2}]));
    let later = records(json!([{"key": 3, "name": "c"}, {"key": 4, "title": "d"}]));
    let names = |r: &Record| match r {
        Record::Object(o) => o.shape().as_ptr(),
        _ => panic!(),
    };
    assert_eq!(names(&first[0]), names(&first[1]));
    assert_eq!(names(&first[0]), names(&later[0]));
    assert_ne!(names(&later[0]), names(&later[1]));
}

#[test]
fn a_value_of_a_record_stays_small() {
    let size = std::mem::size_of::<Record>();
    println!("a value of a record is {size} bytes");
    assert!(size <= 24, "a value of a record is {size} bytes: every row has one for each of its fields");
}

#[test]
fn names_that_no_record_has_any_more_are_let_go() {
    let mut shapes = Shapes::default();
    let kept = Record::read(json!({"kept": 1}), &mut shapes);
    for i in 0..10_000 {
        let mut o = serde_json::Map::new();
        o.insert(format!("name {i}"), json!(i));
        Record::read(Value::Object(o), &mut shapes);
    }
    assert!(shapes.len() <= 128, "{} shapes are known", shapes.len());
    let again = Record::read(json!({"kept": 2}), &mut shapes);
    assert_eq!(kept.get("kept").map(Record::to_value), Some(json!(1)));
    assert_eq!(again.get("kept").map(Record::to_value), Some(json!(2)));
}

#[test]
fn a_named_picture_is_an_object_of_that_one_number() {
    let of = |v: Value| Record::from(v).number_named("pixels");
    assert_eq!(of(json!({"pixels": 7})), Some(7));
    for other in [json!({"pixels": "no"}), json!({"pixels": 7, "x": 1}), json!({"gls": 7}), json!({}), json!(7), json!(null), json!({"pixels": -1})] {
        assert_eq!(of(other), None);
    }
}
