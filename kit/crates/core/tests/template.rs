//! Row templates (docs/lists.md): expressions, formats, a node's props per record, and the
//! records of a template list kept by the tree.

use kit_core::protocol::{Kind, Op, decode_batch};
use kit_core::template::{Expr, Format, TNode, format};
use kit_core::tree::Tree;
use serde_json::{Value, json};

fn eval(e: Value, rec: Value) -> Value {
    Expr::decode(&e).unwrap().eval(&rec, 1_765_800_000_000.0)
}

#[test]
fn expressions() {
    let rec = json!({"name": "notes.txt", "size": 1234567, "n": 1, "unread": 0, "kind": "dir", "author": {"name": "Ada"}});
    assert_eq!(eval(json!({"f": "name"}), rec.clone()), json!("notes.txt"));
    assert_eq!(eval(json!({"f": "author.name"}), rec.clone()), json!("Ada"));
    assert_eq!(eval(json!({"f": "missing.x"}), rec.clone()), Value::Null);
    assert_eq!(eval(json!({"cat": ["File ", {"f": "name"}, " (", {"fmt": "bytes", "of": {"f": "size"}}, ")"]}), rec.clone()), json!("File notes.txt (1.2 MB)"));
    assert_eq!(eval(json!({"plural": {"f": "n"}, "one": "# file", "other": "# files"}), rec.clone()), json!("1 file"));
    assert_eq!(eval(json!({"plural": {"lit": 12000}, "one": "# file", "other": "# files"}), rec.clone()), json!("12,000 files"));
    assert_eq!(eval(json!({"not": {"f": "unread"}}), rec.clone()), json!(true));
    assert_eq!(eval(json!({"eq": [{"f": "kind"}, {"lit": "dir"}]}), rec.clone()), json!(true));
    assert_eq!(eval(json!({"case": {"f": "kind"}, "cases": {"dir": {"lit": "folder"}}, "else": {"lit": "file"}}), rec.clone()), json!("folder"));
    assert!(Expr::decode(&json!({"fmt": "nope", "of": {"f": "x"}})).is_err());
}

#[test]
fn formats() {
    let n = |x: f64| Value::from(x);
    assert_eq!(format(Format::Bytes, &n(980.0), 0.0), "980 bytes");
    assert_eq!(format(Format::Bytes, &n(34_000_000.0), 0.0), "34 MB");
    assert_eq!(format(Format::Date, &n(0.0), 0.0), "1970-01-01");
    assert_eq!(format(Format::DateTime, &n(1_765_800_000_000.0), 0.0), "2025-12-15 12:00");
    assert_eq!(format(Format::Number, &n(1234567.0), 0.0), "1,234,567");
    assert_eq!(format(Format::Relative, &n(1000.0), 1000.0 + 5.0 * 60_000.0), "5 min");
}

#[test]
fn a_node_for_a_record() {
    let t = TNode::decode(&json!({
        "kind": "view", "props": {"tw": {"pl": 4}, "role": "listitem"},
        "bind": {"id": {"cat": ["msg-", {"f": "id"}]}, "label": {"f": "subject"}},
        "styles": [{"by": {"f": "unread"}, "cases": {"true": {"weight": 600}, "false": {"weight": 400}}}],
        "on": {"press": 0},
        "children": [
            {"kind": "text", "bind": {"text": {"f": "subject"}}},
            {"kind": "view", "bind": {"shown": {"f": "unread"}}}
        ]
    }))
    .unwrap();
    assert_eq!(t.size(), 3);
    let read = json!({"id": 7, "subject": "Hello", "unread": false});
    let p = t.props_for(&read, 0.0).unwrap();
    assert_eq!(p.id.as_deref(), Some("msg-7"));
    assert_eq!(p.label.as_deref(), Some("Hello"));
    assert!(p.listens(kit_core::protocol::listen::PRESS));
    assert_eq!(t.children[0].props_for(&read, 0.0).unwrap().text.as_deref(), Some("Hello"));
    assert!(t.children[1].props_for(&read, 0.0).is_none(), "the unread dot is hidden for a read message");
    assert!(t.children[1].props_for(&json!({"unread": true}), 0.0).is_some());
    assert!(TNode::decode(&json!({"kind": "input"})).is_err(), "a template row holds views, texts and icons");
}

#[test]
fn selected_and_expanded_bound_to_fields() {
    let t = TNode::decode(&json!({"kind": "view", "bind": {"selected": {"f": "sel"}, "expanded": {"f": "open"}}})).unwrap();
    let p = t.props_for(&json!({"sel": true, "open": false}), 0.0).unwrap();
    assert!(p.selected && p.expanded == Some(false) && !p.states().open, "collapsed");
    let p = t.props_for(&json!({"sel": false, "open": true}), 0.0).unwrap();
    assert!(!p.selected && p.expanded == Some(true) && p.states().open);
    assert_eq!(t.props_for(&json!({"open": null}), 0.0).unwrap().expanded, None, "a null field: a leaf");
    assert_eq!(t.props_for(&json!({}), 0.0).unwrap().expanded, None, "a missing field: a leaf");
}

#[test]
fn an_icon_chosen_by_a_field() {
    let folder = json!({"v": 24, "o": "M3 7h18"});
    let file = json!({"v": 24, "o": "M6 2h9l5 5v15H6z", "f": "M6 2h9l5 5v15H6z"});
    let t = TNode::decode(&json!({"kind": "icon", "props": {"stroke": 1.5},
        "bind": {"glyph": {"case": {"f": "kind"}, "cases": {"dir": {"lit": folder}, "file": {"lit": file}}, "else": {"lit": null}},
                 "filled": {"f": "starred"}}}))
    .unwrap();
    let p = t.props_for(&json!({"kind": "dir"}), 0.0).unwrap();
    assert_eq!(p.glyph.as_ref().map(|g| g.o.as_str()), Some("M3 7h18"));
    assert!(!p.filled);
    assert_eq!(p.stroke, Some(1.5));
    let p = t.props_for(&json!({"kind": "file", "starred": true}), 0.0).unwrap();
    assert!(p.glyph.as_ref().is_some_and(|g| g.f.is_some()) && p.filled);
    assert!(t.props_for(&json!({"kind": "other"}), 0.0).unwrap().glyph.is_none(), "no glyph for an unknown kind");
}

#[test]
fn the_tree_keeps_records_by_splice() {
    let b = decode_batch(&json!({"seq": 1, "ops": [
        ["c", 5, "tlist", {"key": "id", "template": {"kind": "text", "bind": {"text": {"f": "name"}}}}],
        ["a", 0, 5, 0],
        ["rd", 5, 0, 0, [{"id": 1, "name": "a"}, {"id": 2, "name": "b"}, {"id": 3, "name": "c"}]],
        ["rd", 5, 1, 1, [{"id": 9, "name": "z"}]]
    ]}).to_string())
    .unwrap();
    let mut tree = Tree::default();
    for op in b.ops {
        tree.apply(op).unwrap();
    }
    assert_eq!(tree.nodes[&5].kind, Kind::TList);
    let l = &tree.lists[&5];
    assert_eq!(l.records.len(), 3);
    assert_eq!((l.key(0), l.key(1), l.key(2)), ("1".into(), "9".into(), "3".into()));
    assert!(l.changed[1] > l.changed[0], "only the replaced record is newer");
    assert!(l.template.is_some());
    assert!(tree.apply(Op::Records { id: 1, start: 0, delete: 0, records: vec![] }).is_err());
}
