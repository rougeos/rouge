//! The retained tree: ops, versions, keys, text inputs and their fence, virtual-list rows.

use std::sync::Arc;

use kit_core::props::{Password, Spelling};
use kit_core::protocol::{FieldEdit, Kind, Op, decode_batch};
use kit_core::tree::{Change, Effect, PasswordTold, Place, Tree};
use serde_json::{Map, Value, json};

fn props(v: Value) -> Map<String, Value> {
    v.as_object().unwrap().clone()
}

fn apply(t: &mut Tree, ops: &str) {
    for op in decode_batch(&format!(r#"{{"ops": {ops}}}"#)).unwrap().ops {
        t.apply(op).unwrap();
    }
}

#[test]
fn what_is_inside_an_element_that_refuses_assistive_technology_is_known() {
    let mut t = Tree::default();
    apply(&mut t, r#"[["c",1,"view",{"id":"card","assistive_refusal":{"with_keyboard":"Go to it with Tab.","without":"Click it."}}],["c",2,"view",{}],["c",3,"view",{"id":"button"}],["c",4,"view",{"id":"beside"}],["a",0,1,0],["a",1,2,0],["a",2,3,0],["a",0,4,1]]"#);
    let said = |t: &Tree| [1, 2, 3, 4].map(|id| t.refusal_around(id).map(|r| r.without.clone()));
    let click = Some("Click it.".to_string());
    assert_eq!(said(&t), [None, click.clone(), click.clone(), None]);
    // The nearest one's.
    apply(&mut t, r#"[["c",5,"view",{"assistive_refusal":{"with_keyboard":"Tab.","without":"Wait."}}],["a",1,5,1],["a",5,3,0]]"#);
    assert_eq!(said(&t), [None, click, Some("Wait.".to_string()), None]);
}

#[test]
fn builds_and_reorders_children() {
    let mut t = Tree::default();
    apply(&mut t, r#"[["c",1,"view",{}],["c",2,"view",{"id":"b"}],["c",3,"view",{}],["a",0,1,0],["a",1,2,0],["a",1,3,2]]"#);
    assert_eq!(t.root, vec![1]);
    assert_eq!(t.nodes[&1].children, vec![3, 2]);
    assert_eq!(t.nodes[&2].parent, 1);
    // Keys: the id prop, or n<id>.
    assert_eq!(t.nodes[&2].key, "b");
    assert_eq!(t.nodes[&3].key, "n3");
    // Moving an attached child detaches it first.
    apply(&mut t, r#"[["a",1,3,0]]"#);
    assert_eq!(t.nodes[&1].children, vec![2, 3]);
    // Removing deletes the subtree.
    apply(&mut t, r#"[["c",4,"raw",{"text":"x"}],["a",3,4,0],["d",1,3]]"#);
    assert_eq!(t.nodes[&1].children, vec![2]);
    assert!(!t.nodes.contains_key(&3) && !t.nodes.contains_key(&4));
}

#[test]
fn versions_move_up_to_the_root_and_nowhere_else() {
    let mut t = Tree::default();
    apply(&mut t, r#"[["c",1,"view",{}],["c",2,"view",{}],["c",3,"text",{}],["a",0,1,0],["a",1,2,0],["a",1,3,0]]"#);
    let (v1, v2, v3) = (t.nodes[&1].ver, t.nodes[&2].ver, t.nodes[&3].ver);
    t.apply(Op::Text { id: 3, text: "new".into() }).unwrap();
    assert!(t.nodes[&3].ver > v3);
    assert!(t.nodes[&1].ver > v1);
    assert_eq!(t.nodes[&2].ver, v2, "a sibling keeps its version");
    assert_eq!(t.root_ver, t.rev);
}

#[test]
fn patches_merge_and_remove_props() {
    let mut t = Tree::default();
    t.apply(Op::Create { id: 1, kind: Kind::View, props: props(json!({"label": "a", "role": "button", "id": "x"})), classes: None }).unwrap();
    t.apply(Op::Patch { id: 1, changes: props(json!({"label": "b", "role": null})), classes: None }).unwrap();
    let p = &t.nodes[&1].props;
    assert_eq!(p.label.as_deref(), Some("b"));
    assert!(p.role.is_none());
    assert_eq!(t.nodes[&1].key, "x");
    t.apply(Op::Patch { id: 1, changes: props(json!({"id": null})), classes: None }).unwrap();
    assert_eq!(t.nodes[&1].key, "n1");
    assert!(t.apply(Op::Patch { id: 99, changes: Map::new(), classes: None }).is_err());
}

#[test]
fn a_dialog_stands_on_a_modal_overlay_that_says_nothing_of_itself() {
    let ground = |ground: Value, inside: &str| {
        let mut t = Tree::default();
        t.apply(Op::Create { id: 1, kind: Kind::View, props: props(ground), classes: None }).unwrap();
        t.apply(Op::Create { id: 2, kind: Kind::View, props: props(json!({"role": inside, "label": "Erase?"})), classes: None }).unwrap();
        apply(&mut t, r#"[["a",0,1,0],["a",1,2,0]]"#);
        assert!(!t.is_dialog_ground(2));
        t.is_dialog_ground(1)
    };
    let modal = json!({"modal": true, "outside": false});
    assert!(ground(json!({"overlay": modal}), "dialog"));
    assert!(ground(json!({"overlay": modal, "role": "none"}), "dialog"));
    // One that is a dialog itself (a popover), one with a name, one that holds no input, no overlay,
    // and one with something else in it.
    assert!(!ground(json!({"overlay": modal, "role": "dialog"}), "dialog"));
    assert!(!ground(json!({"overlay": modal, "label": "Erase"}), "dialog"));
    assert!(!ground(json!({"overlay": {"modal": false}}), "dialog"));
    assert!(!ground(json!({}), "dialog"));
    assert!(!ground(json!({"overlay": modal}), "group"));
}

#[test]
fn what_takes_the_focus_inside_a_hidden_part_is_named_once() {
    let mut t = Tree::default();
    apply(&mut t, r#"[["c",1,"view",{"id":"row","assistive_hidden":true}],["c",2,"view",{}],["a",0,1,0],["a",1,2,0]]"#);
    assert!(t.take_warnings().is_empty());
    apply(&mut t, r#"[["c",3,"view",{"id":"go","focusable":true}],["a",2,3,0]]"#);
    let said = t.take_warnings();
    assert_eq!(said.len(), 1);
    assert!(said[0].starts_with("row: hidden from assistive technology") && said[0].contains(" go "), "{said:?}");
    assert!(t.take_warnings().is_empty());
}

/// The props the log names as left out of elements of `kind`, sorted.
fn named(t: &mut Tree, kind: &str) -> Vec<String> {
    let start = format!("{kind}: the prop ");
    let mut at: Vec<String> = t
        .take_warnings()
        .iter()
        .map(|w| w.strip_prefix(&start).and_then(|w| w.split_once(" cannot be read and is left out: ")).unwrap_or_else(|| panic!("{w}")).0.to_string())
        .collect();
    at.sort();
    at
}

#[test]
fn a_prop_that_cannot_be_read_costs_only_itself() {
    let mut t = Tree::default();
    // A wrong type; in the style, a word of a later framework, and under it a value that lacks what it
    // needs.
    let some = json!({"id": "a", "label": "Save", "role": "button", "disabled": "yes",
        "tw": {"w": 40, "curve": "square", "hover": {"opacity": 0.5, "presence": {}}}});
    t.apply(Op::Create { id: 1, kind: Kind::View, props: props(some.clone()), classes: None }).unwrap();
    let p = &t.nodes[&1].props;
    assert_eq!((p.id.as_deref(), p.label.as_deref(), p.disabled), (Some("a"), Some("Save"), false));
    assert!(p.role.is_some());
    let kept = kit_core::props::Props::decode(&props(json!({"tw": {"w": 40, "hover": {"opacity": 0.5}}}))).unwrap();
    assert_eq!(format!("{:?}", p.tw), format!("{:?}", kept.tw));
    assert_eq!(named(&mut t, "view"), ["disabled", "tw.curve", "tw.hover.presence"]);
    // Named once for each kind, whatever is created or patched after.
    t.apply(Op::Create { id: 2, kind: Kind::View, props: props(some.clone()), classes: None }).unwrap();
    t.apply(Op::Patch { id: 1, changes: props(json!({"label": "Open", "disabled": 3})), classes: None }).unwrap();
    assert_eq!(t.nodes[&1].props.label.as_deref(), Some("Open"));
    assert!(t.take_warnings().is_empty());
    t.apply(Op::Create { id: 3, kind: Kind::Text, props: props(some), classes: None }).unwrap();
    assert_eq!(t.take_warnings().len(), 3);
    // One that can be read again is read.
    t.apply(Op::Patch { id: 1, changes: props(json!({"disabled": true})), classes: None }).unwrap();
    assert!(t.nodes[&1].props.disabled);
}

#[test]
fn an_unreadable_value_in_a_template_costs_only_itself() {
    let mut t = Tree::default();
    let template = json!({"kind": "view", "props": {"role": "option", "tw": {"h": 24, "curve": "square"}},
        "bind": {"label": {"f": "name"}},
        "styles": [{"by": {"f": "on"}, "cases": {"true": {"opacity": 0.5, "curve": "square"}}}, {"by": {"shout": 1}, "cases": {}}],
        "children": [
            {"kind": "text", "bind": {"text": {"f": "name"}, "label": {"shout": {"f": "name"}}}},
            {"kind": "text", "props": {"text": "new"}, "bind": {"shown": {"shout": {"f": "name"}}}}]});
    t.apply(Op::Create { id: 1, kind: Kind::TList, props: props(json!({"template": template, "key": "name"})), classes: None }).unwrap();
    let row = t.lists[&1].template.clone().expect("the template is kept");
    let rec = json!({"name": "Bread", "on": "true"}).into();
    let p = row.props_for(&rec, 0.0).unwrap();
    assert_eq!(p.label.as_deref(), Some("Bread"));
    let kept = kit_core::props::Props::decode(&props(json!({"tw": {"h": 24, "opacity": 0.5}}))).unwrap();
    assert_eq!(format!("{:?}", p.tw), format!("{:?}", kept.tw));
    assert_eq!(row.children[0].props_for(&rec, 0.0).unwrap().text.as_deref(), Some("Bread"));
    assert!(row.children[1].props_for(&rec, 0.0).is_none(), "shown in no row, where it cannot be told which");
    let at = ["text.bind.label", "text.bind.shown", "view.styles.by", "view.styles.curve", "view.tw.curve"];
    assert_eq!(named(&mut t, "tlist"), at.map(|a| format!("template.{a}")));
}

#[test]
fn an_element_that_asks_for_the_focus_at_start_says_so() {
    // A focusable element with `autofocus` (a list, the panel a window starts in; T094) raises
    // its own effect, which the backend treats as a field's; an input keeps InputCreated, and an
    // element that does not ask raises nothing.
    let mut t = Tree::default();
    t.apply(Op::Create { id: 1, kind: Kind::View, props: props(json!({"focusable": true, "autofocus": true})), classes: None }).unwrap();
    t.apply(Op::Create { id: 2, kind: Kind::View, props: props(json!({"focusable": true})), classes: None }).unwrap();
    t.apply(Op::Create { id: 3, kind: Kind::Input, props: props(json!({"autofocus": true})), classes: None }).unwrap();
    assert_eq!(t.take_effects(), vec![Effect::AutoFocusCreated(1), Effect::InputCreated(3)]);
    assert!(t.nodes[&1].props.autofocus);
}

#[test]
fn inputs_fence_stale_values() {
    let mut t = Tree::default();
    t.apply(Op::Create { id: 5, kind: Kind::Input, props: Map::new(), classes: None }).unwrap();
    assert_eq!(t.take_effects(), vec![Effect::InputCreated(5)]);
    // The interface sets a value before any edit.
    assert!(t.apply(Op::Value { id: 5, value: "a".into(), ack: 0 }).unwrap());
    assert_eq!(t.take_effects(), vec![Effect::InputReplaced(5)]);
    // The user types twice; the interface answers the first edit late.
    assert_eq!(t.input_edited(5, "ab"), Some(1));
    assert_eq!(t.input_edited(5, "abc"), Some(2));
    assert!(!t.apply(Op::Value { id: 5, value: "ab".into(), ack: 1 }).unwrap(), "a value older than the latest edit is dropped");
    assert_eq!(t.inputs[&5].value, "abc");
    // An answer to the latest edit that equals the field changes nothing.
    assert!(!t.apply(Op::Value { id: 5, value: "abc".into(), ack: 2 }).unwrap());
    assert!(t.take_effects().is_empty());
    // An answer to the latest edit that differs (the app rejected the edit) replaces it.
    assert!(t.apply(Op::Value { id: 5, value: "ABC".into(), ack: 2 }).unwrap());
    assert_eq!(t.inputs[&5].value, "ABC");
    // Inputs are counted up the tree, and removal is reported.
    apply(&mut t, r#"[["c",1,"view",{}],["a",0,1,0],["a",1,5,0]]"#);
    assert_eq!(t.nodes[&1].inputs_below, 1);
    t.take_effects();
    apply(&mut t, r#"[["d",1,5]]"#);
    assert_eq!(t.nodes[&1].inputs_below, 0);
    assert_eq!(t.take_effects(), vec![Effect::InputRemoved(5), Effect::Deleted(vec![5])]);
}

#[test]
fn input_configuration_changes_are_reported() {
    let mut t = Tree::default();
    t.apply(Op::Create { id: 1, kind: Kind::Input, props: props(json!({"secure": true})), classes: None }).unwrap();
    assert!(t.inputs[&1].secure);
    t.take_effects();
    t.apply(Op::Patch { id: 1, changes: props(json!({"placeholder": "p"})), classes: None }).unwrap();
    assert!(t.take_effects().is_empty());
    t.apply(Op::Patch { id: 1, changes: props(json!({"multiline": true})), classes: None }).unwrap();
    assert_eq!(t.take_effects(), vec![Effect::InputConfigured(1)]);
}

// Only a field that asks for a password shows its letters (`revealed`, T1897).
#[test]
fn only_a_password_field_is_revealed() {
    let mut t = Tree::default();
    apply(&mut t, r#"[["c",1,"input",{"password":{"key":7},"revealed":true}],["c",2,"input",{"secure":true,"revealed":true}]]"#);
    assert!(t.inputs[&1].secure && t.inputs[&1].revealed);
    assert!(!t.nodes[&2].props.revealed && !t.inputs[&2].revealed);
    assert_eq!(t.take_warnings().len(), 1);
    t.take_effects();
    t.apply(Op::Patch { id: 1, changes: props(json!({"revealed": null})), classes: None }).unwrap();
    assert!(!t.inputs[&1].revealed && t.inputs[&1].secure);
    assert_eq!(t.take_effects(), vec![Effect::InputConfigured(1)]);
}

// A `revealed` that was refused is gone: it does not come true by a later patch, and a refused change
// of password leaves dots.
#[test]
fn a_refused_revealed_does_not_come_back() {
    let mut t = Tree::default();
    apply(&mut t, r#"[["c",1,"input",{"revealed":true}]]"#);
    t.apply(Op::Patch { id: 1, changes: props(json!({"password": {"key": 7}})), classes: None }).unwrap();
    assert!(t.inputs[&1].secure && !t.inputs[&1].revealed && !t.nodes[&1].props.revealed);

    // Another password, refused, with letters asked for: the first one's field is dots.
    t.apply(Op::Patch { id: 1, changes: props(json!({"revealed": true, "password": {"key": 8}})), classes: None }).unwrap();
    assert_eq!(t.inputs[&1].password.map(|p| p.key), Some(7));
    assert!(!t.inputs[&1].revealed && !t.nodes[&1].props.revealed);
    t.apply(Op::Patch { id: 1, changes: props(json!({"placeholder": "Password"})), classes: None }).unwrap();
    assert!(!t.inputs[&1].revealed);

    // Shown, then patched to no password: refused, and dots.
    t.apply(Op::Patch { id: 1, changes: props(json!({"revealed": true})), classes: None }).unwrap();
    assert!(t.inputs[&1].revealed);
    t.apply(Op::Patch { id: 1, changes: props(json!({"password": null})), classes: None }).unwrap();
    assert!(t.inputs[&1].password.is_some() && t.inputs[&1].secure && !t.inputs[&1].revealed);
}

// A password field (`password`, D248): secure and of one line whatever else it says, its text never in
// the tree, and what the interface knows of it told once.
#[test]
fn a_password_is_never_in_the_tree() {
    let mut t = Tree::default();
    apply(&mut t, r#"[["c",1,"input",{"password":{"key":7},"multiline":true}],["c",2,"input",{"password":{"key":8,"repeats":7}}],["c",3,"input",{}],["c",4,"input",{}]]"#);
    assert!(t.nodes[&1].props.secure && t.inputs[&1].secure && !t.inputs[&1].multiline);
    assert_eq!((t.repeated_by(2), t.repeated_by(1), t.repeated_by(3)), (Some(1), None, None));
    t.take_effects();
    // No value goes in, and none is told.
    assert_eq!(t.apply(Op::Value { id: 1, value: "a".into(), ack: 0 }), Ok(false));
    assert_eq!(t.apply(Op::ClearPassword { id: 1 }), Ok(true));
    assert_eq!(t.apply(Op::ClearPassword { id: 3 }), Ok(false));
    assert_eq!(t.take_effects(), vec![Effect::ClearPassword(1)]);
    let typed = PasswordTold { empty: false, same: false };
    assert!(t.password_is(1, typed) && !t.password_is(1, typed) && !t.password_is(3, typed));
    // It keeps its first password, with what was typed: neither another one's from here on nor ordinary.
    for changes in [json!({"password": {"key": 9, "repeats": 8}}), json!({"password": null, "secure": null, "multiline": true})] {
        t.apply(Op::Patch { id: 1, changes: props(changes), classes: None }).unwrap();
        assert_eq!((t.take_effects(), t.take_warnings().len()), (vec![], 1));
        assert!(t.nodes[&1].props.secure && t.inputs[&1].secure && !t.inputs[&1].multiline);
        assert_eq!((t.inputs[&1].password, t.inputs[&1].told), (Some(Password { key: 7, repeats: None }), typed));
    }
    t.apply(Op::Patch { id: 1, changes: props(json!({"placeholder": "p"})), classes: None }).unwrap();
    assert!(t.take_effects().is_empty() && t.take_warnings().is_empty());
    // An ordinary one that is given one later has it from then on, and nothing of what was in it.
    t.input_edited(3, "a");
    t.apply(Op::Patch { id: 3, changes: props(json!({"password": {"key": 7}})), classes: None }).unwrap();
    assert_eq!((t.take_effects(), t.inputs[&3].value.as_str()), (vec![Effect::ClearPassword(3), Effect::InputConfigured(3)], ""));
    let alike = |t: &Tree, id: u32| {
        let mut all: Vec<_> = t.alike(id).iter().map(|f| (f.id, f.key)).collect();
        all.sort();
        all
    };
    // Two with the same password are the app's mistake: the newer one is repeated, and both have to be alike.
    assert_eq!(t.repeated_by(2), Some(3));
    assert_eq!([1, 2, 3, 4, 9].map(|id| alike(&t, id)), [vec![(1, 7), (2, 8), (3, 7)], vec![(1, 7), (2, 8), (3, 7)], vec![(1, 7), (2, 8), (3, 7)], vec![], vec![]]);
    // Two that repeat one: whichever is asked about, it is about all three, and about those left when that one has gone.
    let mut t = Tree::default();
    let asked = r#"[["c",1,"input",{"password":{"key":7}}],["c",2,"input",{"password":{"key":8,"repeats":7}}],["c",3,"input",{"password":{"key":9,"repeats":7}}],["c",4,"input",{"password":{"key":10}}]]"#;
    apply(&mut t, asked);
    let three = vec![(1, 7), (2, 8), (3, 9)];
    assert_eq!([1, 2, 3, 4].map(|id| alike(&t, id)), [three.clone(), three.clone(), three, vec![(4, 10)]]);
    apply(&mut t, r#"[["a",0,1,0],["d",0,1]]"#);
    assert_eq!([1, 2, 3].map(|id| alike(&t, id)), [vec![], vec![(2, 8), (3, 9)], vec![(2, 8), (3, 9)]]);
}

// What a field does with spelling (`spelling`: absent is off, `check`, `correct`), and a secure
// field never anything, whatever it is given: its text is never handed to a spell checker (T317,
// D216).
#[test]
fn spelling_is_asked_for_and_never_for_a_secure_field() {
    let mut t = Tree::default();
    apply(&mut t, r#"[["c",1,"input",{}],["c",2,"input",{"spelling":"check"}],["c",3,"input",{"spelling":"correct","secure":true}],["c",4,"input",{"spelling":"correct","multiline":true}],["c",5,"input",{"spelling":"off"}]]"#);
    let spelling = |t: &Tree, id: u32| t.nodes[&id].props.effective_spelling();
    assert_eq!(spelling(&t, 1), Spelling::Off, "off unless asked");
    assert_eq!(spelling(&t, 2), Spelling::Check);
    assert_eq!(spelling(&t, 3), Spelling::Off, "a secure field is never checked");
    assert_eq!(spelling(&t, 4), Spelling::Correct);
    assert_eq!(spelling(&t, 5), Spelling::Off);
    // Taken away, and a checked field made secure.
    t.apply(Op::Patch { id: 2, changes: props(json!({"spelling": null})), classes: None }).unwrap();
    assert_eq!(spelling(&t, 2), Spelling::Off);
    t.apply(Op::Patch { id: 4, changes: props(json!({"secure": true})), classes: None }).unwrap();
    assert_eq!(spelling(&t, 4), Spelling::Off);
}

#[test]
fn focus_blur_and_scroll_become_effects_by_key() {
    let mut t = Tree::default();
    apply(&mut t, r#"[["c",1,"scroll",{"id":"feed"}],["f",1],["s",1,0,40],["b"],["f",99]]"#);
    assert_eq!(t.take_effects(), vec![Effect::Focus("feed".into()), Effect::ScrollTo("feed".into(), 1, 0.0, 40.0), Effect::Blur]);
}

#[test]
fn virtual_list_rows_by_index() {
    let mut t = Tree::default();
    apply(&mut t, r#"[["c",1,"vlist",{"count":100,"estimate":28}],["c",2,"view",{"index":10}],["c",3,"view",{"index":11}],["a",1,2,0],["a",1,3,0]]"#);
    assert_eq!(t.row(1, 10), Some(2));
    assert_eq!(t.row(1, 11), Some(3));
    assert_eq!(t.row(1, 12), None);
    apply(&mut t, r#"[["d",1,2],["c",4,"view",{"index":12}],["a",1,4,0]]"#);
    assert_eq!(t.row(1, 10), None, "the cache follows the list's version");
    assert_eq!(t.row(1, 12), Some(4));
}

#[test]
fn errors_name_the_problem() {
    let mut t = Tree::default();
    assert!(t.apply(Op::Insert { parent: 0, child: 9, before: 0 }).unwrap_err().contains("unknown child"));
    t.apply(Op::Create { id: 1, kind: Kind::View, props: Map::new(), classes: None }).unwrap();
    assert!(t.apply(Op::Insert { parent: 42, child: 1, before: 0 }).unwrap_err().contains("unknown parent"));
    assert!(t.apply(Op::Value { id: 1, value: "x".into(), ack: 0 }).unwrap_err().contains("not an input"));
}

#[test]
fn a_text_is_inserted_in_an_input_that_takes_typing() {
    let mut t = Tree::default();
    apply(&mut t, r#"[["c",1,"input",{"id":"a"}],["c",2,"input",{"id":"b","disabled":true}],["c",3,"view"],["c",4,"input",{"id":"d","secure":true}]]"#);
    t.take_effects();
    // Said to change the picture: an app that answers the edit with nothing still shows it.
    assert_eq!(t.apply(Op::InsertText { id: 1, text: "x".into() }), Ok(true));
    assert_eq!(t.take_effects(), vec![Effect::InsertText(1, "x".into())]);
    for id in [2, 3, 4, 9] {
        assert_eq!(t.apply(Op::InsertText { id, text: "x".into() }), Ok(false));
    }
    assert_eq!(t.take_effects(), vec![]);
}

#[test]
fn an_edit_goes_to_an_input_that_takes_the_persons_own() {
    let mut t = Tree::default();
    apply(&mut t, r#"[["c",1,"input",{"id":"a"}],["c",2,"input",{"id":"b","disabled":true}],["c",3,"view"],["c",4,"input",{"id":"d","secure":true}]]"#);
    t.take_effects();
    // A secure one too: Paste and Select All are the person's there.
    for id in [1, 4] {
        assert_eq!(t.apply(Op::Edit { id, edit: FieldEdit::Paste }), Ok(true));
        assert_eq!(t.take_effects(), vec![Effect::Edit(id, FieldEdit::Paste)]);
    }
    for id in [2, 3, 9] {
        assert_eq!(t.apply(Op::Edit { id, edit: FieldEdit::Paste }), Ok(false));
    }
    assert_eq!(t.take_effects(), vec![]);
}

#[test]
fn a_menu_holds_its_rows_and_its_submenus() {
    let mut t = Tree::default();
    apply(&mut t, r#"[["c",1,"view",{"role":"menu"}],["c",2,"view",{"role":"menuitem"}],["c",3,"text",{"text":"Copy"}],["c",4,"input",{}],
        ["a",0,1,0],["a",1,2,0],["a",2,3,0],["a",0,4,0]]"#);
    assert_eq!([1, 2, 3, 4, 9].map(|id| t.is_in_menu(id)), [true, true, true, false, false]);
}

#[test]
fn a_list_is_built_at_its_place_and_shown_by_op() {
    use kit_core::props::{ScrollOffset, ScrollPlace};
    let mut t = Tree::default();
    // `scroll_start` is read at creation: the backend shows the place before the first frame.
    apply(&mut t, r#"[["c",1,"scroll",{"id":"thread","scroll_start":"end"}],["c",2,"scroll",{"scroll_start":{"row":"k7"}}],["c",3,"scroll",{}]]"#);
    assert_eq!(t.nodes[&1].props.scroll_start, Some(ScrollPlace::End));
    let k2 = t.nodes[&2].key.clone();
    assert_eq!(t.take_effects(), vec![Effect::Show("thread".into(), 1, ScrollPlace::End, false), Effect::Show(k2, 2, ScrollPlace::Row("k7".into()), false)]);
    // A multi-line input opens where the person left it, so many points from its start.
    apply(&mut t, r#"[["c",4,"input",{"id":"body","multiline":true,"scroll_start":{"offset":240.5}}]]"#);
    assert!(t.take_effects().contains(&Effect::Show("body".into(), 4, ScrollPlace::Offset(ScrollOffset::Along(240.5)), false)));
    // An area that scrolls both ways takes back what its `scroll` event told.
    apply(&mut t, r#"[["c",5,"scroll",{"id":"map","horizontal":true,"vertical":true,"scroll_start":{"offset":{"x":12,"y":240.5}}}]]"#);
    assert_eq!(t.take_effects(), vec![Effect::Show("map".into(), 5, ScrollPlace::Offset(ScrollOffset::Both { x: 12.0, y: 240.5 }), false)]);
    // The `sh` op moves it later, in the batch that carries it; a missing node is ignored.
    apply(&mut t, r#"[["sh",1,"start"],["sh",9,"end"]]"#);
    assert_eq!(t.take_effects(), vec![Effect::Show("thread".into(), 1, ScrollPlace::Start, false)]);
    // A row as the first in view, with and without a distance of its own from the edge.
    apply(&mut t, r#"[["sh",1,{"top":{"key":"k7","inset":8}}],["sh",1,{"top":{"key":"k7"}}]]"#);
    let top = |inset| Effect::Show("thread".into(), 1, ScrollPlace::Top { key: "k7".into(), inset }, false);
    assert_eq!(t.take_effects(), vec![top(Some(8.0)), top(None)]);
    assert!(decode_batch(r#"{"ops": [["sh",1,"middle"]]}"#).is_err());
}

#[test]
fn a_node_is_brought_into_view_by_op() {
    let mut t = Tree::default();
    // With the change that adds it: the op names a node of the same batch.
    apply(&mut t, r#"[["c",1,"scroll",{"horizontal":true}],["c",2,"view",{"id":"column"}],["a",1,2,0],["rv",2],["rv",9]]"#);
    assert_eq!(t.take_effects(), vec![Effect::Reveal("column".into(), false)]);
}

#[test]
fn what_is_brought_into_view_moves_there_only_where_the_area_stood() {
    let mut t = Tree::default();
    let moves = |t: &mut Tree| t.take_effects().into_iter().filter_map(|e| match e {
        Effect::Show(.., moves) | Effect::Reveal(_, moves) => Some(moves),
        _ => None,
    }).collect::<Vec<_>>();
    // A new area, and its first rows: at once.
    t.animate(true);
    t.note_standing();
    apply(&mut t, r#"[["c",1,"scroll",{}],["c",2,"view",{}],["a",0,1,0],["a",1,2,0],["rv",2],["sh",1,{"visible":"b"}]]"#);
    assert_eq!(moves(&mut t), vec![false, false]);
    // It had something in it: a row moves unless the app says not, an end only where it asks.
    t.note_standing();
    apply(&mut t, r#"[["rv",2],["sh",1,{"visible":"b"}],["sh",1,{"visible":"b"},false],["sh",1,"end"],["sh",1,"end",true]]"#);
    assert_eq!(moves(&mut t), vec![true, true, false, false, true]);
    // A change that lands at once.
    t.note_standing();
    apply(&mut t, r#"[["an",false],["rv",2]]"#);
    assert_eq!(moves(&mut t), vec![false]);
}

#[test]
fn the_focus_is_asked_for_inside_a_node() {
    let mut t = Tree::default();
    apply(&mut t, r#"[["c",1,"view",{}],["c",2,"view",{}],["c",3,"view",{}],["a",0,1,0],["a",1,2,0],["a",0,3,0],["fp",1,7],["fp",9,8]]"#);
    // Answered whatever the node, also one that is gone.
    assert_eq!(t.take_effects(), vec![Effect::FocusPlace(1, 7), Effect::FocusPlace(9, 8)]);
    assert_eq!([t.is_inside(1, 1), t.is_inside(2, 1), t.is_inside(1, 2), t.is_inside(3, 1), t.is_inside(2, 9)], [true, true, false, false, false]);
}

#[test]
fn a_selects_list_is_a_menu_on_macos() {
    use kit_core::role::Role;
    let mut t = Tree::default();
    // A select's list, an overlay, its option in a column; and a list box of the page's own.
    apply(&mut t, r#"[["c",1,"view",{"role":"listbox","overlay":{"anchor":"size"}}],["c",2,"view",{"role":"none"}],["c",3,"view",{"role":"option"}],
        ["c",4,"view",{"role":"listbox"}],["c",5,"view",{"role":"option"}],["c",6,"view",{"role":"option"}],["c",7,"view",{"role":"button"}],["c",8,"view",{}],
        ["a",0,1,0],["a",1,2,0],["a",2,3,0],["a",0,4,1],["a",4,5,0],["a",0,6,2],["a",2,7,1],["a",2,8,2]]"#);
    let told: Vec<_> = (1..=9).map(|id| t.mac_role(id)).collect();
    let (menu, item, list, option) = (Some(Role::Menu), Some(Role::MenuItem), Some(Role::ListBox), Some(Role::Option));
    assert_eq!(told, [menu, Some(Role::None), item, list, option, option, Some(Role::Button), None, None]);
}

#[test]
fn a_list_of_the_page_is_an_outline_on_macos() {
    use kit_core::role::Role;
    let mut t = Tree::default();
    // Over a template list each: a list box of the page's own, a select's (an overlay), and a list,
    // where nothing can be chosen. And a list box with an option of its own.
    apply(&mut t, r#"[["c",1,"view",{"role":"listbox"}],["c",2,"view",{}],["c",3,"tlist",{"template":{"kind":"view"},"key":"id"}],
        ["c",4,"view",{"role":"listbox","overlay":{"anchor":"size"}}],["c",5,"tlist",{"template":{"kind":"view"},"key":"id"}],
        ["c",6,"view",{"role":"list"}],["c",7,"tlist",{"template":{"kind":"view"},"key":"id"}],
        ["c",8,"view",{"role":"listbox"}],["c",9,"view",{"role":"option"}],
        ["a",0,1,0],["a",1,2,0],["a",2,3,0],["a",0,4,1],["a",4,5,0],["a",0,6,2],["a",6,7,0],["a",0,8,3],["a",8,9,0]]"#);
    let told: Vec<_> = [1, 4, 6, 8, 9].map(|id| t.mac_role(id).unwrap()).into();
    assert_eq!(told, [Role::Tree, Role::Menu, Role::List, Role::ListBox, Role::Option]);
    let around = [3, 5, 7].map(|list| t.mac_list_around(list));
    assert_eq!(around, [Some(Role::Tree), Some(Role::Menu), None]);

    // The rows are in a tree of their own, which knows the list box by that. An outline's row says
    // its label, so nothing inside it is told; one with no label is read by what it holds.
    let mut rows = Tree::default();
    apply(&mut rows, r#"[["c",1,"view",{"role":"option","label":"Ada, 2 unread"}],["c",2,"text",{}],["c",3,"view",{"role":"option"}],["c",4,"text",{}],
        ["a",0,1,0],["a",1,2,0],["a",0,3,1],["a",3,4,0]]"#);
    for (of, row) in around.into_iter().zip([Role::TreeItem, Role::MenuItem, Role::Option]) {
        rows.rows_of = of;
        assert_eq!(rows.mac_role(1), Some(row));
        assert_eq!([1, 2, 4].map(|id| rows.is_in_mac_row(id)), [false, row == Role::TreeItem, false]);
    }
}

#[test]
fn a_grid_of_items_side_by_side_is_an_outline_on_macos() {
    use kit_core::role::Role;
    let mut t = Tree::default();
    // A grid of items, and one of rows, a table's.
    apply(&mut t, r#"[["c",1,"view",{"role":"grid"}],["c",2,"view",{}],["c",3,"tlist",{"template":{"kind":"view"},"key":"id","item_width":128}],
        ["c",4,"view",{"role":"grid"}],["c",5,"tlist",{"template":{"kind":"view"},"key":"id"}],
        ["a",0,1,0],["a",1,2,0],["a",2,3,0],["a",0,4,1],["a",4,5,0]]"#);
    assert_eq!([1, 4].map(|id| t.mac_role(id)), [Some(Role::Tree), Some(Role::Grid)]);
    let around = [3, 5].map(|list| t.mac_list_around(list));
    assert_eq!(around, [Some(Role::Tree), None]);

    // One the interface draws itself, while its name is edited, is told as the others are.
    apply(&mut t, r#"[["c",6,"view",{"index":0}],["c",7,"view",{"role":"gridcell"}],["a",3,6,0],["a",6,7,0],
        ["c",8,"view",{"index":0}],["c",9,"view",{"role":"gridcell"}],["a",5,8,0],["a",8,9,0]]"#);
    assert_eq!([7, 9].map(|id| t.mac_role(id)), [Some(Role::TreeItem), Some(Role::Cell)]);

    // An item says its label, and nothing inside it is told. A table's cell stays one.
    let mut rows = Tree::default();
    apply(&mut rows, r#"[["c",1,"view",{"role":"gridcell","label":"Meadow"}],["c",2,"text",{}],["a",0,1,0],["a",1,2,0]]"#);
    for (of, told) in around.into_iter().zip([Role::TreeItem, Role::Cell]) {
        rows.rows_of = of;
        assert_eq!(rows.mac_role(1), Some(told));
        assert_eq!([1, 2].map(|id| rows.is_in_mac_row(id)), [false, told == Role::TreeItem]);
    }
}

#[test]
fn the_first_focusable_in_a_node() {
    let none_hidden = |_| false;
    let mut t = Tree::default();
    // The op is answered whatever the node, also one that is gone.
    apply(&mut t, r#"[["ff",9,4]]"#);
    assert_eq!(t.take_effects(), vec![Effect::FocusFirst(9, 4)]);
    assert_eq!(t.first_focusable(9, &none_hidden), None);
    // A title, then a button that says it takes none, a disabled one, and a focusable list
    // holding a button: the list, in document order (`ev` 1 is a press).
    apply(&mut t, r#"[["c",1,"view",{}],["c",2,"text",{}],["c",3,"view",{"ev":1,"focusable":false}],["c",4,"view",{"disabled":true}],
        ["c",5,"view",{"ev":1}],["c",6,"view",{"focusable":true}],["c",7,"view",{"ev":1}],
        ["a",0,1,0],["a",1,2,0],["a",1,3,0],["a",1,4,0],["a",4,5,0],["a",1,6,0],["a",6,7,0]]"#);
    assert_eq!(t.first_focusable(1, &none_hidden), Some(6));
    assert_eq!(t.first_focusable(7, &none_hidden), Some(7));
    assert_eq!(t.first_focusable(2, &none_hidden), None);
    // Nothing inside an element that is disabled or hidden, asked of it or from within it.
    assert_eq!(t.first_focusable(5, &none_hidden), None);
    assert_eq!(t.first_focusable(1, &|id| id == 6), None);
    assert_eq!(t.first_focusable(7, &|id| id == 6), None);
    // A field and a range control (`ev` 4096) take it with nothing said.
    apply(&mut t, r#"[["c",8,"input",{}],["c",10,"view",{"ev":4096}],["a",0,8,0],["a",0,10,0]]"#);
    assert_eq!((t.first_focusable(8, &none_hidden), t.first_focusable(10, &none_hidden)), (Some(8), Some(10)));
}

#[test]
fn a_list_that_follows_its_end_opens_there_and_reports_new_records() {
    use kit_core::props::ScrollPlace;
    let mut t = Tree::default();
    apply(&mut t, r#"[["c",1,"tlist",{"id":"thread","follow_end":true,"template":{"kind":"view"},"key":"id"}]]"#);
    t.take_warnings();
    assert_eq!(t.take_effects(), vec![Effect::Show("thread".into(), 1, ScrollPlace::End, false)]);
    apply(&mut t, r#"[["rd",1,0,0,[{"id":"a"}]]]"#);
    assert_eq!(t.take_effects(), vec![Effect::Follow("thread".into(), 1)]);
}

#[test]
fn shell_surfaces_are_at_the_top_of_the_tree_with_their_place() {
    use kit_core::shell::{Keyboard, Level};
    let mut t = Tree::default();
    apply(
        &mut t,
        r#"[["c",1,"shell_surface",{"shell":{"name":"menu-bar","level":"aboveWindows","edge":"top","reserves":true,"thickness":28}}],
            ["c",2,"view",{}],["a",1,2,0],["a",0,1,0],
            ["c",3,"shell_surface",{"shell":{"name":"launcher","level":"aboveAll","keyboard":"whileShown"}}],["a",0,3,0]]"#,
    );
    let s = t.shell_surfaces();
    assert_eq!(s.iter().map(|(id, s)| (*id, s.name.as_str(), s.level)).collect::<Vec<_>>(), vec![(1, "menu-bar", Level::AboveWindows), (3, "launcher", Level::AboveAll)]);
    assert_eq!(s[1].1.keyboard, Keyboard::WhileShown);
    assert!(t.take_warnings().is_empty());
    // A patch changes its place; removing it takes it away.
    apply(&mut t, r#"[["u",3,{"shell":{"name":"launcher","level":"aboveAll"}}],["d",0,1]]"#);
    let s = t.shell_surfaces();
    assert_eq!(s.len(), 1);
    assert_eq!(s[0].1.keyboard, Keyboard::Never);
    // Not inside another element.
    apply(&mut t, r#"[["c",4,"view",{}],["a",0,4,0],["c",5,"shell_surface",{"shell":{"name":"x","level":"background"}}]]"#);
    assert!(t.apply(Op::Insert { parent: 4, child: 5, before: 0 }).unwrap_err().contains("only at the top"));
    // Without its place: warned of, and not a surface.
    apply(&mut t, r#"[["c",6,"shell_surface",{}],["a",0,6,0]]"#);
    assert!(t.take_warnings().iter().any(|w| w.contains("no `shell` prop")));
    assert_eq!(t.shell_surfaces().len(), 1);
    // A bad level is a bad prop.
    apply(&mut t, r#"[["c",7,"shell_surface",{"shell":{"name":"x","level":"top"}}]]"#);
    assert!(!t.take_warnings().is_empty());
    // Reserving space with no declared thickness: said, and not a surface (T390), until a patch
    // declares it.
    apply(&mut t, r#"[["c",8,"shell_surface",{"shell":{"name":"strip","level":"aboveWindows","edge":"bottom","reserves":true}}],["a",0,8,0]]"#);
    assert!(t.take_warnings().iter().any(|w| w.contains("strip") && w.contains("thickness")));
    assert_eq!(t.shell_surfaces().len(), 1);
    apply(&mut t, r#"[["u",8,{"shell":{"name":"strip","level":"aboveWindows","edge":"bottom","reserves":true,"thickness":33}}]]"#);
    assert!(t.take_warnings().is_empty());
    assert_eq!(t.shell_surfaces().iter().map(|(id, s)| (*id, s.reserved())).collect::<Vec<_>>(), vec![(3, None), (8, Some(33))]);
}

#[test]
fn what_is_at_the_top_in_no_root_is_drawn_with_the_first() {
    let roots = |t: &Tree| t.roots().map(|(id, _)| id).collect::<Vec<_>>();
    let drawn = |t: &Tree, root| t.drawn_in(root).collect::<Vec<_>>();
    // An app whose window has no node: no root, and the window draws all of the top.
    let mut t = Tree::default();
    apply(&mut t, r#"[["c",1,"view",{}],["a",0,1,0],["c",2,"view",{}],["a",0,2,0]]"#);
    assert!(roots(&t).is_empty());
    assert_eq!(drawn(&t, kit_core::ROOT), vec![1, 2]);
    // Two windows with a node each: one tree, and neither draws the other's.
    apply(&mut t, r#"[["c",3,"window",{}],["c",4,"text",{}],["a",3,4,0],["a",0,3,2],["c",5,"window",{}],["a",0,5,0]]"#);
    assert_eq!(roots(&t), vec![3, 5]);
    assert_eq!(drawn(&t, 3), vec![1, 3, 2]);
    assert_eq!(drawn(&t, 5), vec![5]);
    assert!(drawn(&t, kit_core::NOWHERE).is_empty());
    assert_eq!([1, 3, 4, 5].map(|id| t.root_of(id)), [Some(3), Some(3), Some(3), Some(5)]);
    // A surface is a root as a window is.
    apply(&mut t, r#"[["c",6,"shell_surface",{"shell":{"name":"bar","level":"aboveWindows"}}],["a",0,6,0],["d",0,1],["d",0,2]]"#);
    assert_eq!(roots(&t), vec![3, 5, 6]);
    assert_eq!(drawn(&t, 6), vec![6]);
    // Only at the top.
    apply(&mut t, r#"[["c",7,"window",{}]]"#);
    assert!(t.apply(Op::Insert { parent: 3, child: 7, before: 0 }).unwrap_err().contains("a window is only at the top"));
    // A removed one is a root no more, and what it held goes with it.
    apply(&mut t, r#"[["d",0,3]]"#);
    assert_eq!(roots(&t), vec![5, 6]);
    t.let_go(3);
    assert!(!t.nodes.contains_key(&4));
}

#[test]
fn a_window_that_is_taken_out_is_whole_until_it_is_let_go() {
    let mut t = Tree::default();
    apply(&mut t, r#"[["c",1,"window",{}],["c",2,"input",{}],["a",1,2,0],["a",0,1,0],["c",3,"window",{}],["c",4,"text",{}],["a",3,4,0],["a",0,3,0]]"#);
    t.take_effects_by_root();
    t.take_touched();
    apply(&mut t, r#"[["d",0,1]]"#);
    // Out of the tree, but drawn as it was, and nothing in it is forgotten.
    assert_eq!((t.root.clone(), t.windows().map(|(id, _)| id).collect::<Vec<_>>(), t.left().to_vec()), (vec![3], vec![3], vec![1]));
    assert_eq!((t.drawn_in(1).collect::<Vec<_>>(), t.root_of(2), t.has_content(1)), (vec![1], Some(1), true));
    assert_eq!((t.take_touched(), t.take_effects_by_root()), (vec![1], vec![]));
    // It cannot be put back.
    assert!(t.apply(Op::Insert { parent: 0, child: 1, before: 0 }).is_err());
    t.let_go(1);
    assert_eq!((t.nodes.contains_key(&1), t.nodes.contains_key(&2), t.left().len(), t.drawn_in(1).count()), (false, false, 0, 0));
    assert_eq!(t.take_effects_by_root(), vec![(Place::Root(1), Effect::InputRemoved(2)), (Place::Program, Effect::Deleted(vec![1, 2]))]);
    // Any other node is deleted as it is removed.
    apply(&mut t, r#"[["d",3,4]]"#);
    assert_eq!((t.nodes.contains_key(&4), t.left().len()), (false, 0));
    t.let_go(3);
    assert!(t.nodes.contains_key(&3));
}

#[test]
fn two_windows_may_each_have_an_element_of_the_same_id() {
    let mut t = Tree::default();
    apply(
        &mut t,
        r#"[["c",1,"window",{}],["c",2,"view",{"id":"search"}],["a",1,2,0],["a",0,1,0],["c",3,"window",{}],["c",4,"view",{"id":"search"}],["a",3,4,0],["a",0,3,0]]"#,
    );
    assert_eq!((t.find_key_in(1, "search"), t.find_key_in(3, "search"), t.find_key_in(3, "sort")), (Some(2), Some(4), None));
    // The one window of an app that has no node for it.
    let mut t = Tree::default();
    apply(&mut t, r#"[["c",2,"view",{"id":"search"}],["a",0,2,0]]"#);
    assert_eq!(t.find_key_in(kit_core::ROOT, "search"), Some(2));
}

#[test]
fn a_window_says_what_it_is_called() {
    let mut t = Tree::default();
    apply(&mut t, r#"[["c",1,"window",{"window":{"id":"browser","title":"Documents"}}],["a",0,1,0],["c",2,"window",{}],["a",0,2,0]]"#);
    let title = |t: &Tree| t.window_props(1).and_then(|n| n.title.clone());
    assert_eq!(t.window_props(1).and_then(|n| n.id.as_deref()), Some("browser"));
    assert_eq!(title(&t).as_deref(), Some("Documents"));
    // Nothing said, and a window with no node: the app's own name.
    assert!(t.window_props(2).is_none() && t.window_props(kit_core::ROOT).is_none());
    // A title that changes is a change of that window only.
    t.take_touched();
    apply(&mut t, r#"[["u",1,{"window":{"id":"browser","title":"Pictures"}}]]"#);
    assert_eq!(title(&t).as_deref(), Some("Pictures"));
    assert_eq!(t.take_touched(), vec![1]);
}

#[test]
fn a_window_says_what_it_belongs_to_and_no_log_has_the_handle() {
    let mut t = Tree::default();
    apply(&mut t, r#"[["c",1,"window",{"window":{"id":"dialog","parent":"wayland:Secret1","modal":true}}],["a",0,1,0],["c",2,"window",{"window":{"title":"Documents"}}],["a",0,2,0]]"#);
    let dialog = t.window_props(1).unwrap();
    assert_eq!((dialog.parent.as_deref(), dialog.modal), (Some("wayland:Secret1"), true));
    let other = t.window_props(2).unwrap();
    assert_eq!((other.parent.as_deref(), other.modal), (None, false));
    let written = format!("{dialog:?} {:?}", t.nodes[&1].props);
    assert!(written.contains("has_parent: true") && !written.contains("Secret1"), "{written}");
}

#[test]
fn a_window_says_how_it_opens_and_what_a_person_may_do_with_it() {
    let mut t = Tree::default();
    apply(
        &mut t,
        r#"[["c",1,"window",{"window":{"loading":true,"closable":false,"minimizable":false,"restorable":false,"first_size":[640,480],
            "content_size":{"width":300,"height":200,"is_proportional":true},"min_size":[200,100]}}],["a",0,1,0],
            ["c",2,"window",{"window":{"title":"Documents","content_size":{"width":300,"height":200},"min_size":null}}],["a",0,2,0]]"#,
    );
    let first = t.window_props(1).unwrap();
    assert!(first.loading && !first.closable && !first.minimizable && !first.restorable);
    assert_eq!((first.first_size, first.min_size), (Some((640.0, 480.0)), Some((200.0, 100.0))));
    assert_eq!(first.content_size.map(|c| (c.width, c.height, c.is_proportional)), Some((300.0, 200.0, true)));
    // Left out: the person may close and minimize it, the desktop knows it again, and it has no size of its own.
    let second = t.window_props(2).unwrap();
    assert!(!second.loading && second.closable && second.minimizable && second.restorable);
    assert_eq!((second.first_size, second.min_size, second.content_size.map(|c| c.is_proportional)), (None, None, Some(false)));
    assert_eq!(second.title.as_deref(), Some("Documents"));
    assert!(t.take_warnings().is_empty());
}

#[test]
fn a_window_alone_is_no_content() {
    let mut t = Tree::default();
    assert!(!t.has_content(kit_core::ROOT));
    apply(&mut t, r#"[["c",1,"window",{}],["a",0,1,0]]"#);
    assert!(!t.has_content(1));
    apply(&mut t, r#"[["c",2,"text",{"text":"a"}],["a",1,2,0]]"#);
    assert!(t.has_content(1));
    // Of another window it says nothing.
    apply(&mut t, r#"[["c",4,"window",{"window":{"id":"second"}}],["a",0,4,0]]"#);
    assert!(t.has_content(1) && !t.has_content(4) && !t.has_content(kit_core::NOWHERE));
    assert_eq!(t.windows().collect::<Vec<_>>(), vec![(1, None), (4, Some("second"))]);
    // An app whose window has no node.
    apply(&mut t, r#"[["d",0,1],["d",0,4],["c",3,"view",{}],["a",0,3,0]]"#);
    assert!(t.has_content(kit_core::ROOT) && t.windows().next().is_none());
}

#[test]
fn a_batch_says_which_roots_it_changed_and_where_its_effects_go() {
    let mut t = Tree::default();
    apply(
        &mut t,
        r#"[["c",1,"shell_surface",{"shell":{"name":"bar","level":"aboveWindows"}}],["c",2,"input",{}],["a",1,2,0],["a",0,1,0],
            ["c",3,"shell_surface",{"shell":{"name":"dock","level":"aboveWindows"}}],["c",4,"text",{"text":"a"}],["a",3,4,0],["a",0,3,0]]"#,
    );
    assert_eq!(t.take_touched(), vec![1, 3]);
    assert_eq!(t.take_effects_by_root(), vec![(Place::Root(1), Effect::InputCreated(2))]);
    // One surface changes: the other is not named.
    apply(&mut t, r#"[["t",4,"b"]]"#);
    assert_eq!(t.take_touched(), vec![3]);
    apply(&mut t, r#"[["v",2,"typed",0],["f",4],["b"],["rs"],["sv","width",3]]"#);
    assert_eq!(t.take_touched(), vec![1]);
    assert_eq!(
        t.take_effects_by_root(),
        vec![
            (Place::Root(1), Effect::InputReplaced(2)),
            (Place::Root(3), Effect::Focus("n4".into())),
            (Place::EveryRoot, Effect::Blur),
            (Place::EveryRoot, Effect::Rest),
            (Place::Program, Effect::Value("width".into(), 3.0)),
        ]
    );
    // Made in one batch and put in the tree by a later one: told then.
    apply(&mut t, r#"[["c",5,"input",{}]]"#);
    assert!(t.take_touched().is_empty() && t.take_effects_by_root().is_empty());
    apply(&mut t, r#"[["a",3,5,0]]"#);
    assert_eq!(t.take_effects_by_root(), vec![(Place::Root(3), Effect::InputCreated(5))]);
    assert_eq!(t.take_touched(), vec![3]);
    // What goes is told where it was, and made and gone in one batch is not told of but for what
    // is answered.
    apply(&mut t, r#"[["d",0,1],["c",6,"input",{}],["d",0,6],["ff",6,9],["fp",6,10],["pi",6,11]]"#);
    assert_eq!(t.take_touched(), vec![1]);
    assert_eq!(
        t.take_effects_by_root(),
        vec![
            (Place::Root(1), Effect::InputRemoved(2)),
            (Place::Program, Effect::Deleted(vec![1, 2])),
            (Place::Program, Effect::InputRemoved(6)),
            (Place::Program, Effect::Deleted(vec![6])),
            (Place::Program, Effect::FocusFirst(6, 9)),
            (Place::Program, Effect::FocusPlace(6, 10)),
            (Place::Program, Effect::PresentedIn(6, 11)),
        ]
    );
    // At the top in no root: the first root's.
    apply(&mut t, r#"[["c",7,"text",{"text":"loose"}],["a",0,7,0]]"#);
    assert_eq!(t.take_touched(), vec![3]);
}

#[test]
fn a_tree_left_with_no_node_gives_its_map_back() {
    // A removed node's slot stays in the map; once the last node is gone, the map's room goes
    // too (T541): an app kept with no window would otherwise hold room for its largest window.
    let mut t = Tree::default();
    let mut ops = vec![r#"["c",1,"view",{}]"#.to_string(), r#"["a",0,1,0]"#.to_string()];
    for id in 2..=500 {
        ops.push(format!(r#"["c",{id},"view",{{}}]"#));
        ops.push(format!(r#"["a",1,{id},0]"#));
    }
    apply(&mut t, &format!("[{}]", ops.join(",")));
    assert_eq!(t.nodes.len(), 500);
    apply(&mut t, r#"[["d",1,250]]"#);
    assert!(t.nodes.capacity() >= 500, "a tree with nodes left keeps its room");
    apply(&mut t, r#"[["d",0,1]]"#);
    assert!(t.nodes.is_empty());
    assert_eq!(t.nodes.capacity(), 0);
}

/// Every open app holds one of these for each element, and for each element of the rows its lists keep
/// (T566: 3,640 bytes before the rare props and the styles were put apart, 14 MB in a file list).
#[test]
fn an_element_stays_small() {
    let (node, props) = (size_of::<kit_core::tree::Node>(), size_of::<kit_core::props::Props>());
    assert!(node <= 280, "an element is {node} bytes, its props {props}: a prop few elements have goes in props::Rare");
}

#[test]
fn an_element_with_common_props_alone_keeps_no_rare_ones() {
    let read = |v| kit_core::props::Props::decode(&props(v)).unwrap();
    let common = read(json!({"tw": {"w": 40}, "id": "a", "label": "Save", "role": "button", "ev": 1, "disabled": true, "keys": null}));
    assert!(common.rare.is_none() && common.keys.is_none() && common.actions.is_empty());
    let rare = read(json!({"id": "a", "keys": ["Enter"]}));
    assert_eq!(rare.keys.as_deref(), Some(&["Enter".to_string()][..]));
    assert_eq!(rare.count, None);
}

#[test]
fn a_patch_reads_again_only_the_styles_it_names() {
    let mut t = Tree::default();
    t.apply(Op::Create { id: 1, kind: Kind::View, props: props(json!({"tw": {"w": 40}, "style": {"h": 20}, "glyph": {"o": "M3 7h18"}, "label": "Save", "keys": ["Enter"]})), classes: None }).unwrap();
    let shared = |t: &Tree| {
        let p = &t.nodes[&1].props;
        (p.tw.clone(), p.style.clone(), p.glyph.clone())
    };
    let before = shared(&t);
    t.apply(Op::Patch { id: 1, changes: props(json!({"label": "Open", "keys": null})), classes: None }).unwrap();
    let p = &t.nodes[&1].props;
    assert_eq!((p.label.as_deref(), &p.keys), (Some("Open"), &None));
    let after = shared(&t);
    assert!(Arc::ptr_eq(before.0.as_ref().unwrap(), after.0.as_ref().unwrap()));
    assert!(Arc::ptr_eq(before.1.as_ref().unwrap(), after.1.as_ref().unwrap()));
    assert!(Arc::ptr_eq(before.2.as_ref().unwrap(), after.2.as_ref().unwrap()));
    // Named, each is read, or taken away; the others stay.
    t.apply(Op::Patch { id: 1, changes: props(json!({"tw": {"w": 60}, "style": null})), classes: None }).unwrap();
    let last = shared(&t);
    assert_eq!(format!("{:?}", last.0), format!("{:?}", kit_core::props::Props::decode(&props(json!({"tw": {"w": 60}}))).unwrap().tw));
    assert!(last.1.is_none() && last.2 == before.2);
    // A value that cannot be read costs only itself, here too.
    t.apply(Op::Patch { id: 1, changes: props(json!({"disabled": "yes", "label": "Close"})), classes: None }).unwrap();
    assert_eq!(shared(&t), last);
    assert_eq!(t.nodes[&1].props.label.as_deref(), Some("Close"));
    assert_eq!(named(&mut t, "view"), ["disabled"]);
}

#[test]
fn a_change_moves_or_lands_by_the_batch_it_came_in_and_the_last_one_counts() {
    let mut t = Tree::default();
    apply(&mut t, r#"[["c",1,"view",{}],["c",2,"view",{}],["c",3,"view",{}],["a",1,2,0],["a",1,3,0],["a",0,1,0]]"#);
    let of = |t: &mut Tree| {
        let mut all: Vec<_> = t.take_changes(|_, _| true).into_iter().collect();
        all.sort_by_key(|(id, _)| *id);
        all
    };
    let came = Change { lands: true, comes_at_once: true, ..Change::default() };
    assert_eq!(of(&mut t), [(1, came), (2, came), (3, came)]);
    let (lands, moves) = (Change { lands: true, ..Change::default() }, Change { moves: true, ..Change::default() });
    // Two batches before one view.
    t.animate(true);
    apply(&mut t, r#"[["u",1,{"label":"a"}],["u",2,{"label":"a"}]]"#);
    t.animate(false);
    apply(&mut t, r#"[["u",2,{"label":"b"}],["u",3,{"label":"b"}]]"#);
    assert_eq!(of(&mut t), [(1, moves), (2, lands), (3, lands)]);
    assert_eq!(of(&mut t), []);
    // Both kinds in one batch.
    t.animate(false);
    apply(&mut t, r#"[["u",2,{"label":"c"}],["an",true],["u",3,{"label":"c"}]]"#);
    assert_eq!(of(&mut t), [(2, lands), (3, moves)]);
    // A move to another place is a change like any other.
    apply(&mut t, r#"[["an",false],["u",2,{"label":"d"}],["an",true],["a",1,2,0]]"#);
    assert_eq!(of(&mut t), [(2, moves)]);
    // One taken out leaves its mark on what held it, and none of its own.
    t.animate(false);
    apply(&mut t, r#"[["u",3,{"label":"d"}],["d",1,3]]"#);
    assert_eq!(of(&mut t), [(1, Change { loses_at_once: true, ..Change::default() })]);
}

#[test]
fn the_changes_of_another_root_stay_for_it() {
    let mut t = Tree::default();
    apply(&mut t, r#"[["c",1,"window",{}],["c",2,"view",{}],["a",1,2,0],["a",0,1,0],["c",3,"window",{}],["c",4,"view",{}],["a",3,4,0],["a",0,3,0]]"#);
    t.take_changes(|_, _| true);
    t.animate(true);
    apply(&mut t, r#"[["u",2,{"label":"a"}],["u",4,{"label":"a"}]]"#);
    let of = |t: &mut Tree, root| t.take_changes(|t, id| t.root_of(id) == Some(root)).into_keys().collect::<Vec<_>>();
    assert_eq!((of(&mut t, 1), of(&mut t, 1), of(&mut t, 3)), (vec![2], vec![], vec![4]));
}
