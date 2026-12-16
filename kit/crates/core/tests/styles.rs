//! Shared styles on the wire (`st` and `tws`, docs/protocol.md "Shared styles").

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
