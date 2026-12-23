//! Shared styles and glyphs on the wire (`st` and `tws`, `gl` and `gls`; docs/protocol.md,
//! "Shared styles and glyphs").

use kit_core::protocol::{Op, decode_batch, decode_batch_with};
use kit_core::styles::StyleTable;
use kit_core::tree::Tree;
use serde_json::{Value, json};

fn apply(t: &mut Tree, styles: &mut StyleTable, ops: Value) {
    for op in decode_batch_with(styles, &json!({ "ops": ops }).to_string()).unwrap().ops {
        t.apply(op).unwrap();
    }
}

fn tw(t: &Tree, id: u32) -> Value {
    t.nodes[&id].raw.get("tw").cloned().unwrap_or(Value::Null)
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
    // The definition is not an op of its own: the elements carry the style inline.
    assert_eq!(b.ops.len(), 2);
    for op in &b.ops {
        let Op::Create { props, .. } = op else { panic!() };
        assert_eq!(props["tw"], json!({"h": 24, "fill": "#ff0000"}));
        assert!(!props.contains_key("tws"));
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
