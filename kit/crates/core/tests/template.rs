//! Row templates (docs/lists.md): expressions, formats, a node's props per record, and the
//! records of a template list kept by the tree.

use std::sync::Arc;

use kit_core::image::{Source, pixels, put_pixels};
use kit_core::props::Props;
use kit_core::protocol::{Kind, Op, decode_batch};
use kit_core::record::Record;
use kit_core::style::Length;
use kit_core::template::{Expr, Format, ListData, TNode, format};
use kit_core::tree::Tree;
use serde_json::{Value, json};

fn eval(e: Value, rec: Value) -> Value {
    Expr::decode(&e).unwrap().eval(&rec.into(), 1_765_800_000_000.0).to_value()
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
    let n = |x: f64| Record::from(Value::from(x));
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
            {"kind": "text", "bind": {"text": {"f": "subject"}}, "on": {"longPress": 1, "context": 2}},
            {"kind": "view", "bind": {"shown": {"f": "unread"}}}
        ]
    }))
    .unwrap();
    assert_eq!(t.size(), 3);
    let read = json!({"id": 7, "subject": "Hello", "unread": false}).into();
    let p = t.props_for(&read, 0.0).unwrap();
    assert_eq!(p.id.as_deref(), Some("msg-7"));
    assert_eq!(p.label.as_deref(), Some("Hello"));
    use kit_core::protocol::listen::{CONTEXT, LONG_PRESS, PRESS};
    assert!(p.listens(PRESS) && !p.listens(LONG_PRESS) && !p.listens(CONTEXT));
    let part = t.children[0].props_for(&read, 0.0).unwrap();
    assert_eq!(part.text.as_deref(), Some("Hello"));
    assert!(part.listens(LONG_PRESS) && part.listens(CONTEXT) && !part.listens(PRESS), "a part of the row that a held or a secondary press acts on");
    assert!(t.children[1].props_for(&read, 0.0).is_none(), "the unread dot is hidden for a read message");
    assert!(t.children[1].props_for(&json!({"unread": true}).into(), 0.0).is_some());
    assert!(TNode::decode(&json!({"kind": "input"})).is_err(), "a template row holds views, texts, icons and images");
}

#[test]
fn a_row_described_by_a_field_it_may_not_have() {
    let t = TNode::decode(&json!({"kind": "view", "bind": {"description": {"f": "why"}}})).unwrap();
    let said = |rec: Value| t.props_for(&rec.into(), 0.0).unwrap().description.clone();
    assert_eq!(said(json!({"why": "This disk is not connected"})).as_deref(), Some("This disk is not connected"));
    assert_eq!(said(json!({})), None, "a record without the field has no description");
}

#[test]
fn a_row_with_named_actions_that_a_record_disables() {
    let t = TNode::decode(&json!({
        "kind": "view", "props": {"role": "row", "actions": ["Open", "Remove"], "press_selects": true},
        "bind": {"disabled": {"eq": [{"f": "sel"}, {"lit": "off"}]}, "selected": {"f": "isSelected"}},
        "on": {"press": 0, "actions": [1, 2]}
    }))
    .unwrap();
    assert_eq!(t.on_actions, [1, 2]);
    let of = |sel: &str| t.props_for(&json!({"sel": sel, "isSelected": false}).into(), 0.0).unwrap();
    assert!(of("off").disabled && !of("rest").disabled);
    assert_eq!(of("rest").actions, [Some("Open".to_string()), Some("Remove".to_string())]);
    assert!(of("rest").press_selects && !of("rest").selected);
}

#[test]
fn a_row_without_one_of_its_named_actions() {
    let t = TNode::decode(&json!({
        "kind": "view", "props": {"role": "row", "actions": ["Open", "Remove", null]},
        "bind": {"actionsDisabled": [{"f": "cannotOpen"}, null, null]}, "on": {"actions": [1, 2, 3]}
    }))
    .unwrap();
    let of = |rec: serde_json::Value| t.props_for(&rec.into(), 0.0).unwrap().actions.clone();
    let (open, remove) = (Some("Open".to_string()), Some("Remove".to_string()));
    assert_eq!(of(json!({"cannotOpen": true})), [None, remove.clone(), None], "the others keep their places");
    assert_eq!(of(json!({"cannotOpen": false})), [open.clone(), remove.clone(), None]);
    assert_eq!(of(json!({})), [open, remove, None], "a record that does not say has the action");
}

#[test]
fn an_image_draws_the_pixels_a_field_names() {
    let image = |fit: &str| {
        TNode::decode(&json!({"kind": "image", "props": {"tw": {"w": 16, "h": 16, "radius": 3}, "image": {"source": {"pixels": 0}, "fit": fit}},
            "bind": {"pixels": {"f": "picture"}}}))
        .unwrap()
    };
    let picture = put_pixels(8.0, 4.0, &[9; 128]).unwrap();
    let wide = picture.id;
    let sides = |t: &TNode, rec: serde_json::Value| {
        let p = t.props_for(&rec.into(), 0.0).unwrap();
        let tw = p.tw.as_ref().unwrap();
        (p.image.as_ref().map(|i| if let Source::Pixels(n) = &i.source { n.id } else { 0 }), tw.w, tw.h, tw.radius)
    };
    let points = |v: f32| Some(Length::Points(v));
    assert_eq!(sides(&image("contain"), json!({"picture": {"pixels": wide}})), (Some(wide), points(16.0), points(8.0), Some(3.0)), "the picture's shape in the box");
    assert_eq!(sides(&image("cover"), json!({"picture": {"pixels": wide}})), (Some(wide), points(16.0), points(16.0), Some(3.0)), "covering, the box");
    assert_eq!(sides(&image("contain"), json!({"picture": null})), (None, points(16.0), points(16.0), Some(3.0)), "no picture");
    drop(picture);
    assert_eq!(sides(&image("contain"), json!({"picture": {"pixels": wide}})).1, points(16.0), "pixels no longer held");
    let file = json!({"kind": "image", "props": {"image": {"source": {"path": "/a.png"}}}});
    assert!(TNode::decode(&file).is_err(), "nothing is decoded in a row");
}

#[test]
fn a_list_holds_the_pixels_its_records_name() {
    let mut list = ListData::default();
    let [a, b] = [1, 2].map(|n| put_pixels(1.0, 1.0, &[n; 4]).unwrap());
    let [ia, ib] = [a.id, b.id];
    let held = |id: u64| pixels(id).is_some();
    let rec = |id: u64| Record::from(json!({"k": 1, "picture": {"pixels": id}}));
    list.splice(0, 0, vec![rec(ia), rec(ia), json!({"k": 2, "picture": null}).into()], &[]);
    drop(a);
    assert!(held(ia), "two records name them");
    list.splice(0, 1, vec![rec(ib)], &[]);
    drop(b);
    assert!(held(ia) && held(ib), "one still does, and the new picture's record has its own");
    list.splice(0, 2, vec![rec(ib), rec(ib)], &[]);
    assert!(!held(ia) && held(ib), "the replaced picture's pixels are gone");
    list.splice(1, 2, vec![], &[]);
    assert!(held(ib));
    drop(list);
    assert!(!held(ib), "with the list");
}

#[test]
fn selected_and_expanded_bound_to_fields() {
    let t = TNode::decode(&json!({"kind": "view", "bind": {"selected": {"f": "sel"}, "expanded": {"f": "open"}}})).unwrap();
    let p = t.props_for(&json!({"sel": true, "open": false}).into(), 0.0).unwrap();
    assert!(p.selected && p.expanded == Some(false) && !p.states().open, "collapsed");
    let p = t.props_for(&json!({"sel": false, "open": true}).into(), 0.0).unwrap();
    assert!(!p.selected && p.expanded == Some(true) && p.states().open);
    assert_eq!(t.props_for(&json!({"open": null}).into(), 0.0).unwrap().expanded, None, "a null field: a leaf");
    assert_eq!(t.props_for(&json!({}).into(), 0.0).unwrap().expanded, None, "a missing field: a leaf");
}

#[test]
fn an_icon_chosen_by_a_field() {
    let folder = json!({"v": 24, "o": "M3 7h18"});
    let file = json!({"v": 24, "o": "M6 2h9l5 5v15H6z", "f": "M6 2h9l5 5v15H6z"});
    let t = TNode::decode(&json!({"kind": "icon", "props": {"stroke": 1.5},
        "bind": {"glyph": {"case": {"f": "kind"}, "cases": {"dir": {"lit": folder}, "file": {"lit": file}}, "else": {"lit": null}},
                 "filled": {"f": "starred"}}}))
    .unwrap();
    let p = t.props_for(&json!({"kind": "dir"}).into(), 0.0).unwrap();
    assert_eq!(p.glyph.as_ref().map(|g| g.o.as_str()), Some("M3 7h18"));
    assert!(!p.filled);
    assert_eq!(p.stroke, Some(1.5));
    let p = t.props_for(&json!({"kind": "file", "starred": true}).into(), 0.0).unwrap();
    assert!(p.glyph.as_ref().is_some_and(|g| g.f.is_some()) && p.filled);
    assert!(t.props_for(&json!({"kind": "other"}).into(), 0.0).unwrap().glyph.is_none(), "no glyph for an unknown kind");
}

#[test]
fn a_list_knows_the_rows_that_are_not_counted() {
    let list = |props: Value| {
        let records = json!([{"id": 1, "item": false}, {"id": 2, "item": true}, {"id": 3}, {"id": 4, "item": true}]);
        let b = decode_batch(&json!({"seq": 1, "ops": [["c", 5, "tlist", props], ["a", 0, 5, 0], ["rd", 5, 0, 0, records]]}).to_string()).unwrap();
        let mut tree = Tree::default();
        for op in b.ops {
            tree.apply(op).unwrap();
        }
        tree.lists[&5].uncounted()
    };
    assert_eq!(list(json!({"key": "id", "counted": "item", "template": {"kind": "view"}})), Some(vec![0, 2]));
    assert_eq!(list(json!({"key": "id", "template": {"kind": "view"}})), None, "every row counts");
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
    assert!(tree.apply(Op::Records { id: 1, start: 0, delete: 0, records: vec![], drawings: vec![] }).is_err());
}

#[test]
fn rows_share_the_templates_style_until_one_differs() {
    let t = TNode::decode(&json!({"kind": "view", "props": {"tw": {"h": 24, "opacity": 1.0}, "style": {"w": 80}, "actions": ["Open", "Remove"]},
        "bind": {"actionsDisabled": [{"f": "cannotOpen"}, null]},
        "styles": [{"by": {"f": "on"}, "cases": {"true": {"opacity": 0.5}}}]}))
    .unwrap();
    let row = |rec: serde_json::Value| t.props_for(&rec.into(), 0.0).unwrap();
    let is_shared = |p: &Props| [(&p.tw, &t.props.tw), (&p.style, &t.props.style)].map(|(a, b)| Arc::ptr_eq(a.as_ref().unwrap(), b.as_ref().unwrap()));
    let (plain, on) = (row(json!({})), row(json!({"on": true, "cannotOpen": true})));
    assert_eq!(is_shared(&plain), [true, true]);
    assert!(Arc::ptr_eq(plain.rare.as_ref().unwrap(), t.props.rare.as_ref().unwrap()));
    // The row that differs has a style of its own, and only what differs is copied.
    assert_eq!(is_shared(&on), [false, true]);
    assert_eq!((on.tw.as_ref().unwrap().opacity, on.actions[0].as_deref()), (Some(0.5), None));
    // Neither the template nor another row shows the change, one made before it or after.
    for other in [&plain, &row(json!({}))] {
        assert_eq!((other.tw.as_ref().unwrap().opacity, other.actions[0].as_deref()), (Some(1.0), Some("Open")));
    }
    // The same record without the difference is the template's again.
    assert_eq!(is_shared(&row(json!({"on": false}))), [true, true]);
}
