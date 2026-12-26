//! Shared styles and glyphs on the wire (`st` and `tws`, `gl` and `gls`; docs/protocol.md,
//! "Shared styles and glyphs").

use std::sync::Arc;

use kit_core::protocol::{Op, decode_batch, decode_batch_with, encode_batch};
use kit_core::style::Length;
use kit_core::styles::StyleTable;
use kit_core::tree::Tree;
use serde_json::{Value, json};

fn apply(t: &mut Tree, styles: &mut StyleTable, ops: Value) {
    for op in decode_batch_with(styles, &json!({ "ops": ops }).to_string()).unwrap().ops {
        t.apply(op).unwrap();
    }
}

fn tw(t: &Tree, id: u32) -> Value {
    t.nodes[&id].sent_classes().cloned().unwrap_or(Value::Null)
}

#[test]
fn an_element_gets_the_style_its_id_names_in_the_same_batch() {
    let mut styles = StyleTable::default();
    let b = decode_batch_with(&mut styles, &json!({"ops": [
        ["st", 1, {"h": 24, "fill": "#ff0000"}],
        ["c", 7, "view", {"tws": 1, "id": "a"}],
        ["c", 8, "view", {"tws": 1}],
    ]}).to_string())
    .unwrap();
    // The definition is not an op of its own: the elements point to the one list.
    assert_eq!(b.ops.len(), 2);
    for op in &b.ops {
        let Op::Create { props, classes: Some(list), .. } = op else { panic!() };
        assert_eq!(*list.sent, json!({"h": 24, "fill": "#ff0000"}));
        assert!(!props.contains_key("tws") && !props.contains_key("tw"));
    }
    // Later batches use it without sending it again; a null id removes the style.
    let mut t = Tree::default();
    for op in b.ops {
        t.apply(op).unwrap();
    }
    apply(&mut t, &mut styles, json!([["c", 9, "view", {"tws": 1}], ["u", 8, {"tws": null}]]));
    assert_eq!(tw(&t, 9), json!({"h": 24, "fill": "#ff0000"}));
    assert_eq!(tw(&t, 8), Value::Null);
}

#[test]
fn no_element_depends_on_the_table() {
    // An element keeps its style whatever happens to the table afterwards: it is dropped (the
    // interface's thread ended) or an id is defined again (an interface that started again
    // from id 1). Nothing drawn can refer to a released style.
    let mut t = Tree::default();
    let mut styles = StyleTable::default();
    apply(&mut t, &mut styles, json!([["st", 1, {"h": 24}], ["c", 1, "view", {"tws": 1}], ["a", 0, 1, 0]]));
    drop(styles);
    assert_eq!(tw(&t, 1), json!({"h": 24}));
    let mut styles = StyleTable::default();
    apply(&mut t, &mut styles, json!([["st", 1, {"h": 28}], ["c", 2, "view", {"tws": 1}], ["a", 0, 2, 0]]));
    assert_eq!(tw(&t, 1), json!({"h": 24}));
    assert_eq!(tw(&t, 2), json!({"h": 28}));
}

#[test]
fn a_changed_style_reaches_elements_already_mounted() {
    // A theme saved or a hot update: the style's content changes, so the interface defines it
    // under a new id and patches the elements to it. The old id keeps its old content (it is
    // never reused for other content by the same interface) and nothing shows it any more.
    let mut t = Tree::default();
    let mut styles = StyleTable::default();
    apply(&mut t, &mut styles, json!([["st", 1, {"fill": "#f0b100"}], ["c", 1, "view", {"tws": 1}], ["c", 2, "view", {"tws": 1}]]));
    apply(&mut t, &mut styles, json!([["st", 2, {"fill": "#00a0f0"}], ["u", 1, {"tws": 2}], ["u", 2, {"tws": 2}]]));
    assert_eq!(tw(&t, 1), json!({"fill": "#00a0f0"}));
    assert_eq!(tw(&t, 2), json!({"fill": "#00a0f0"}));
    assert_eq!(styles.len(), 2);
    // A definition replaces what its id held.
    apply(&mut t, &mut styles, json!([["st", 2, {"fill": "#000000"}], ["c", 3, "view", {"tws": 2}]]));
    assert_eq!(tw(&t, 3), json!({"fill": "#000000"}));
    assert_eq!(tw(&t, 1), json!({"fill": "#00a0f0"}));
}

/// The style of element `id`, and whether it is the very one of element `other`.
fn is_one(t: &Tree, id: u32, other: u32) -> bool {
    let read = [id, other].map(|id| t.nodes[&id].props.tw.clone().unwrap());
    let sent = [id, other].map(|id| t.nodes[&id].classes.clone().unwrap());
    Arc::ptr_eq(&read[0], &read[1]) && Arc::ptr_eq(&sent[0], &sent[1])
}

#[test]
fn elements_with_the_same_classes_share_them_and_a_change_of_one_never_shows_on_another() {
    let mut t = Tree::default();
    let mut styles = StyleTable::default();
    let first = json!({"h": 24, "w": 40, "hover": {"opacity": 0.5}});
    apply(&mut t, &mut styles, json!([["st", 1, first], ["st", 2, {"h": 30}], ["c", 1, "view", {"tws": 1}], ["c", 2, "view", {"tws": 1}]]));
    apply(&mut t, &mut styles, json!([["c", 3, "view", {"tws": 1}], ["c", 4, "text", {"tws": 1}]]));
    assert!(is_one(&t, 1, 2) && is_one(&t, 1, 3) && is_one(&t, 1, 4));
    let as_first = format!("{:?}", t.nodes[&2].props.tw);

    // Each way that an element's look changes, and one that leaves its classes alone.
    apply(&mut t, &mut styles, json!([["u", 1, {"tws": 2}], ["u", 3, {"tw": {"h": 9}}], ["u", 4, {"tws": null}]]));
    assert_eq!([1, 3, 4].map(|id| tw(&t, id)), [json!({"h": 30}), json!({"h": 9}), Value::Null]);
    assert!(t.nodes[&4].props.tw.is_none());
    apply(&mut t, &mut styles, json!([["u", 2, {"label": "a", "style": {"h": 99}}]]));
    assert_eq!(tw(&t, 2), first);
    assert_eq!(format!("{:?}", t.nodes[&2].props.tw), as_first);

    // And back: the same one again, also after classes written out for one element alone.
    apply(&mut t, &mut styles, json!([["u", 1, {"tws": 1}], ["u", 3, {"tws": 1}], ["u", 4, {"tws": 1, "label": "b"}]]));
    assert!(is_one(&t, 2, 1) && is_one(&t, 2, 3) && is_one(&t, 2, 4));
    assert!(!t.nodes[&3].raw.contains_key("tw"));
}

#[test]
fn the_table_keeps_a_style_as_read_only_while_an_element_has_it() {
    let mut t = Tree::default();
    let mut styles = StyleTable::default();
    apply(&mut t, &mut styles, json!([["st", 1, {"h": 24}], ["st", 2, {"h": 30}], ["st", 3, {"h": 31}], ["c", 1, "view", {"tws": 1}], ["c", 2, "view", {"tws": 2}]]));
    assert_eq!((styles.len(), styles.read_count()), (3, 2));
    apply(&mut t, &mut styles, json!([["u", 2, {"tws": 1}]]));
    assert_eq!(styles.read_count(), 1);
    apply(&mut t, &mut styles, json!([["u", 1, {"tws": null}], ["u", 2, {"tws": null}]]));
    assert_eq!((styles.len(), styles.read_count()), (3, 0));
    apply(&mut t, &mut styles, json!([["c", 3, "view", {"tws": 2}]]));
    assert_eq!((tw(&t, 3), t.nodes[&3].props.tw.as_ref().unwrap().h), (json!({"h": 30}), Some(Length::Points(30.0))));
}

#[test]
fn what_a_shared_style_has_that_cannot_be_read_is_named_once_for_each_kind() {
    let mut t = Tree::default();
    let mut styles = StyleTable::default();
    let named = |t: &mut Tree| t.take_warnings().iter().map(|w| w.split(" cannot be read").next().unwrap().to_string()).collect::<Vec<_>>();
    apply(&mut t, &mut styles, json!([["st", 1, {"h": 24, "curve": "square"}], ["c", 1, "view", {"tws": 1, "label": "a"}], ["c", 2, "view", {"tws": 1}]]));
    assert_eq!(tw(&t, 1), json!({"h": 24}));
    assert_eq!(t.nodes[&2].props.tw.as_ref().unwrap().h, Some(Length::Points(24.0)));
    assert_eq!(named(&mut t), ["view: the prop tw.curve"]);
    // One prop beside it that cannot be read leaves the classes as they are.
    apply(&mut t, &mut styles, json!([["u", 1, {"disabled": "yes"}], ["c", 3, "text", {"tws": 1}]]));
    assert_eq!(tw(&t, 1), json!({"h": 24}));
    assert!(is_one(&t, 1, 3));
    assert_eq!(named(&mut t), ["view: the prop disabled", "text: the prop tw.curve"]);
}

#[test]
fn a_batch_with_shared_styles_is_written_with_them_in_place() {
    let mut styles = StyleTable::default();
    let sent = json!({"ops": [["st", 1, {"h": 24}], ["c", 1, "view", {"tws": 1, "id": "a"}], ["u", 1, {"tws": 1}], ["u", 1, {"tws": null}], ["u", 1, {"label": "b"}]]});
    let batch = decode_batch_with(&mut styles, &sent.to_string()).unwrap();
    let written: Value = serde_json::from_str(&encode_batch(&batch)).unwrap();
    assert_eq!(written["ops"], json!([["c", 1, "view", {"id": "a", "tw": {"h": 24}}], ["u", 1, {"tw": {"h": 24}}], ["u", 1, {"tw": null}], ["u", 1, {"label": "b"}]]));
}

#[test]
fn an_undefined_id_refuses_the_batch() {
    let e = decode_batch(&json!({"ops": [["c", 1, "view", {"tws": 3}]]}).to_string()).unwrap_err();
    assert!(e.contains("style 3 is not defined"), "{e}");
    let e = decode_batch(&json!({"ops": [["u", 1, {"tws": "x"}]]}).to_string()).unwrap_err();
    assert!(e.contains("expected a style id"), "{e}");
    // Defined after its use in the batch: refused too (definitions travel ahead).
    assert!(decode_batch(&json!({"ops": [["c", 1, "view", {"tws": 1}], ["st", 1, {}]]}).to_string()).is_err());
}

#[test]
fn an_icon_gets_the_glyph_its_id_names() {
    // Glyphs are shared like styles: `gl` defines one, `gls` refers to it, and what reaches the
    // tree is the glyph itself.
    let mut t = Tree::default();
    let mut styles = StyleTable::default();
    let folder = json!({"v": 24, "o": "M3 7h18", "f": "M3 7h18v12H3z"});
    apply(&mut t, &mut styles, json!([
        ["gl", 1, folder],
        ["c", 1, "icon", {"gls": 1, "stroke": 1.75}], ["a", 0, 1, 0],
        ["c", 2, "icon", {"gls": 1, "filled": true}], ["a", 0, 2, 1],
    ]));
    assert_eq!(styles.glyph_count(), 1);
    for id in [1, 2] {
        assert_eq!(t.nodes[&id].props.glyph.as_ref().map(|g| g.o.as_str()), Some("M3 7h18"));
        assert!(!t.nodes[&id].raw.contains_key("gls"));
    }
    // An id defined again reaches only the elements that use it afterwards; a null id removes it.
    drop(styles);
    let mut styles = StyleTable::default();
    apply(&mut t, &mut styles, json!([["gl", 1, {"v": 24, "o": "M6 2h9"}], ["u", 2, {"gls": 1}], ["u", 1, {"gls": null}]]));
    assert_eq!(t.nodes[&2].props.glyph.as_ref().map(|g| g.o.as_str()), Some("M6 2h9"));
    assert!(t.nodes[&1].props.glyph.is_none());
    // An undefined glyph refuses the batch.
    let e = decode_batch(&json!({"ops": [["c", 3, "icon", {"gls": 9}]]}).to_string()).unwrap_err();
    assert!(e.contains("glyph 9 is not defined"), "{e}");
}

#[test]
fn a_glyph_without_an_outline_is_drawn_filled_by_itself() {
    let mut t = Tree::default();
    let mut styles = StyleTable::default();
    apply(&mut t, &mut styles, json!([
        ["gl", 1, {"v": 24, "o": "M3 7h18", "f": "M3 7h18v12H3z"}],
        ["gl", 2, {"v": 24, "o": "", "f": "M3 7h18v12H3z", "faint": "M3 2h18v3H3z"}],
        ["gl", 3, {"v": 24, "o": "M3 7h18"}],
        ["c", 1, "icon", {"gls": 1}], ["a", 0, 1, 0],
        ["c", 2, "icon", {"gls": 2}], ["a", 0, 2, 1],
        ["c", 3, "icon", {"gls": 3}], ["a", 0, 3, 2],
    ]));
    let glyph = |id: u32| t.nodes[&id].props.glyph.clone().unwrap();
    // With both forms, the element's `filled` chooses; with one, it is that one either way.
    assert_eq!([false, true].map(|asked| glyph(1).is_drawn_filled(asked)), [false, true]);
    assert_eq!([false, true].map(|asked| glyph(2).is_drawn_filled(asked)), [true, true]);
    assert_eq!([false, true].map(|asked| glyph(3).is_drawn_filled(asked)), [false, false]);
    assert_eq!(glyph(1).faint, None);
    assert_eq!(glyph(2).faint.as_deref(), Some("M3 2h18v3H3z"));
}

/// The outline drawn by the icon of row `i` of list 5, whose rows draw the icon in field `icon`.
fn row_icon(t: &Tree, i: usize) -> Option<String> {
    let list = &t.lists[&5];
    list.props_for(list.template.as_ref().unwrap(), &list.records[i], 0.0).unwrap().glyph.as_ref().map(|g| g.o.clone())
}

fn list_of_icons() -> Value {
    json!(["c", 5, "tlist", {"key": "id", "template": {"kind": "icon", "bind": {"glyph": {"f": "icon"}}}}])
}

#[test]
fn a_record_draws_the_glyph_its_id_names() {
    let (mut t, mut styles) = (Tree::default(), StyleTable::default());
    apply(&mut t, &mut styles, json!([
        list_of_icons(), ["a", 0, 5, 0],
        ["gl", 1, {"o": "M1 1"}], ["gl", 2, {"o": "M2 2"}],
        ["rd", 5, 0, 0, [
            {"id": 1, "icon": {"gls": 1}}, {"id": 2, "icon": {"gls": 2}}, {"id": 3, "icon": {"gls": 1}},
            {"id": 4, "icon": {"o": "M4 4"}}, {"id": 5, "icon": null},
        ]],
    ]));
    let drawn: Vec<_> = (0..5).map(|i| row_icon(&t, i)).collect();
    assert_eq!(drawn, [Some("M1 1"), Some("M2 2"), Some("M1 1"), Some("M4 4"), None].map(|o| o.map(String::from)));
    // A later batch names it without defining it again, and a row may take another.
    apply(&mut t, &mut styles, json!([["rd", 5, 0, 1, [{"id": 1, "icon": {"gls": 2}}]]]));
    assert_eq!(row_icon(&t, 0).as_deref(), Some("M2 2"));
    assert_eq!(row_icon(&t, 2).as_deref(), Some("M1 1"));
}

#[test]
fn a_list_keeps_its_drawings_when_the_interface_starts_again() {
    // The new interface counts from 1 again, for other drawings, while the list is still there.
    let mut t = Tree::default();
    let mut styles = StyleTable::default();
    apply(&mut t, &mut styles, json!([list_of_icons(), ["gl", 1, {"o": "M1 1"}], ["rd", 5, 0, 0, [{"id": 1, "icon": {"gls": 1}}]]]));
    let mut styles = StyleTable::default();
    apply(&mut t, &mut styles, json!([["gl", 1, {"o": "M9 9"}], ["rd", 5, 1, 0, [{"id": 2, "icon": {"gls": 1}}]]]));
    assert_eq!(row_icon(&t, 0).as_deref(), Some("M1 1"));
    assert_eq!(row_icon(&t, 1).as_deref(), Some("M9 9"));
    // An id defined again in the same table reaches the records sent after it.
    apply(&mut t, &mut styles, json!([["gl", 1, {"o": "M7 7"}], ["rd", 5, 2, 0, [{"id": 3, "icon": {"gls": 1}}]]]));
    assert_eq!(row_icon(&t, 1).as_deref(), Some("M9 9"));
    assert_eq!(row_icon(&t, 2).as_deref(), Some("M7 7"));
}

#[test]
fn a_record_with_an_undefined_glyph_draws_none_and_the_batch_goes_on() {
    let (mut t, mut styles) = (Tree::default(), StyleTable::default());
    apply(&mut t, &mut styles, json!([
        list_of_icons(), ["gl", 1, {"o": "M1 1"}],
        ["rd", 5, 0, 0, [{"id": 1, "icon": {"gls": 9}}, {"id": 2, "icon": {"gls": "x"}}, {"id": 3, "icon": {"gls": 1}}]],
    ]));
    assert_eq!((row_icon(&t, 0), row_icon(&t, 1)), (None, None));
    assert_eq!(row_icon(&t, 2).as_deref(), Some("M1 1"));
    // Defined later, it reaches the records sent from then on, not a row already there.
    apply(&mut t, &mut styles, json!([["gl", 9, {"o": "M9 9"}], ["rd", 5, 3, 0, [{"id": 4, "icon": {"gls": 9}}]]]));
    assert_eq!(row_icon(&t, 0), None);
    assert_eq!(row_icon(&t, 3).as_deref(), Some("M9 9"));
}

#[test]
fn a_list_holds_a_drawing_while_a_record_names_it() {
    let (mut t, mut styles) = (Tree::default(), StyleTable::default());
    let batch = decode_batch_with(&mut styles, &json!({"ops": [
        list_of_icons(), ["gl", 1, {"o": "M1 1"}],
        ["rd", 5, 0, 0, [{"id": 1, "icon": {"gls": 1}}, {"id": 2, "icon": {"gls": 1}}]],
    ]}).to_string())
    .unwrap();
    let Op::Records { drawings, .. } = &batch.ops[1] else { panic!() };
    assert_eq!(drawings.len(), 1, "once, however many rows name it");
    let held = Arc::downgrade(&drawings[0]);
    drop(styles);
    for op in batch.ops {
        t.apply(op).unwrap();
    }
    let mut styles = StyleTable::default();
    apply(&mut t, &mut styles, json!([["rd", 5, 0, 1, []]]));
    assert!(held.upgrade().is_some(), "the other row names it");
    apply(&mut t, &mut styles, json!([["rd", 5, 0, 1, []]]));
    assert!(held.upgrade().is_none(), "no row names it");
}
