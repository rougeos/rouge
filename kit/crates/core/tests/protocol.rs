//! The protocol's encoding: batches, events and requests, as docs/protocol.md gives them.

use kit_core::backend::GlideLaunch;
use kit_core::protocol::{Batch, Event, Kind, LaunchAnswer, Op, Request, decode_batch, encode_batch};
use kit_core::props::Glyph;
use kit_core::system_menu::{MenuEntry, MenuItem, MenuPlace};
use serde_json::{Value, json};

#[test]
fn decodes_every_op() {
    let s = r#"{"seq": 12, "notify": true, "ops": [
        ["c", 7, "view", {"id": "a", "ev": 1}],
        ["c", 8, "raw", {"text": "hi"}],
        ["u", 7, {"label": "A", "role": null}],
        ["t", 8, "there"],
        ["v", 9, "abc", 3],
        ["a", 0, 7, 0],
        ["a", 7, 8, 0],
        ["d", 7, 8],
        ["f", 7],
        ["b"],
        ["s", 7, 1.5, 20]
    ]}"#;
    let b = decode_batch(s).unwrap();
    assert_eq!(b.seq, 12);
    assert!(b.notify);
    assert_eq!(b.ops.len(), 11);
    assert!(matches!(&b.ops[0], Op::Create { id: 7, kind: Kind::View, props, .. } if props["id"] == "a"));
    assert!(matches!(&b.ops[1], Op::Create { id: 8, kind: Kind::Raw, .. }));
    assert!(matches!(&b.ops[2], Op::Patch { id: 7, changes, .. } if changes["role"].is_null()));
    assert_eq!(b.ops[3], Op::Text { id: 8, text: "there".into() });
    assert_eq!(b.ops[4], Op::Value { id: 9, value: "abc".into(), ack: 3 });
    assert_eq!(b.ops[5], Op::Insert { parent: 0, child: 7, before: 0 });
    assert_eq!(b.ops[7], Op::Remove { parent: 7, child: 8 });
    assert_eq!(b.ops[8], Op::Focus { id: 7 });
    assert_eq!(b.ops[9], Op::Blur);
    assert_eq!(b.ops[10], Op::ScrollTo { id: 7, x: 1.5, y: 20.0 });
}

#[test]
fn round_trips_through_the_encoder() {
    let b = Batch {
        seq: 3,
        notify: false,
        animate: true,
        ops: vec![
            Op::Create { id: 1, kind: Kind::Input, props: json!({"placeholder": "x"}).as_object().unwrap().clone(), classes: None },
            Op::Value { id: 1, value: "é✓".into(), ack: 0 },
            Op::Insert { parent: 0, child: 1, before: 0 },
            Op::ScrollTo { id: 1, x: 0.0, y: 4.0 },
            Op::Show { id: 1, place: kit_core::props::ScrollPlace::Row("k".into()), animated: None },
            Op::Show { id: 1, place: kit_core::props::ScrollPlace::End, animated: None },
            Op::Show { id: 1, place: kit_core::props::ScrollPlace::Visible("k".into()), animated: None },
            Op::Show { id: 1, place: kit_core::props::ScrollPlace::Offset(kit_core::props::ScrollOffset::Along(12.5)), animated: None },
            Op::InsertText { id: 1, text: "👍\nb".into() },
            Op::Edit { id: 1, edit: kit_core::protocol::FieldEdit::SelectAll },
            Op::Show { id: 1, place: kit_core::props::ScrollPlace::Top { key: "k".into(), inset: Some(8.0) }, animated: None },
            Op::Show { id: 1, place: kit_core::props::ScrollPlace::Top { key: "k".into(), inset: None }, animated: None },
            Op::ClearPassword { id: 1 },
            Op::Reveal { id: 1 },
            Op::Fling { id: 1, speed: -400.0 },
            Op::FocusFirst { id: 1, ask: 12 },
            Op::FocusPlace { id: 1, ask: 13 },
            Op::PresentedIn { id: 1, ask: 14 },
            Op::Handed { ask: 15 },
            Op::Rest,
            Op::SetValue { name: "table-1:name".into(), value: -12.5 },
            Op::Animate { on: false },
            Op::Animate { on: true },
            Op::Commands { root: 0, doc: json!({"commands": [{"id": "file.newFolder", "isEnabled": true}]}) },
            Op::Blur,
        ],
        ..Default::default()
    };
    assert_eq!(decode_batch(&encode_batch(&b)).unwrap(), b);
    let answered = Batch {
        seq: 4,
        answers: Some(9),
        trace: Some(json!({"recv": 1.5})),
        input: Some(kit_core::protocol::InputAnswer { n: 7, received: 1.5, handled: 2.0, committing: 2.125, sent: 2.25 }),
        controls: Some(kit_core::protocol::WindowControls { closable: false, minimizable: true }),
        ..Default::default()
    };
    assert_eq!(decode_batch(&encode_batch(&answered)).unwrap(), answered);
}

#[test]
fn a_windows_content_size_is_given_taken_back_or_left_alone() {
    use kit_core::backend::ContentSize;
    let size = |s: &str| decode_batch(&format!(r#"{{"seq": 1, "ops": []{s}}}"#)).unwrap().content_size;
    let picture = ContentSize { width: 864.0, height: 540.0, is_proportional: true };
    assert_eq!(size(""), None, "nothing said");
    assert_eq!(size(r#", "content_size": null"#), Some(None), "none any more");
    assert_eq!(size(r#", "content_size": {"width": 864, "height": 540, "is_proportional": true}"#), Some(Some(picture)));
    assert_eq!(size(r#", "content_size": {"width": 864, "height": 540}"#), Some(Some(ContentSize { is_proportional: false, ..picture })));
    // What is not a size counts as none.
    for bad in [r#"{"width": 0, "height": 540}"#, r#"{"width": 864}"#, r#"{"width": -1, "height": 1}"#, r#""864x540""#] {
        assert_eq!(size(&format!(r#", "content_size": {bad}"#)), Some(None), "{bad}");
    }
    for content_size in [Some(None), Some(Some(picture)), Some(Some(ContentSize { is_proportional: false, ..picture }))] {
        let b = Batch { seq: 2, content_size, tells_late_size: true, ..Default::default() };
        assert_eq!(decode_batch(&encode_batch(&b)).unwrap(), b);
    }
}

#[test]
fn a_windows_first_size_is_given_taken_back_or_left_alone() {
    let size = |s: &str| decode_batch(&format!(r#"{{"seq": 1, "ops": []{s}}}"#)).unwrap().first_size;
    assert_eq!(size(""), None, "nothing said");
    assert_eq!(size(r#", "first_size": null"#), Some(None), "none any more");
    for first_size in [Some(None), Some(Some((740.0, 520.0)))] {
        let b = Batch { seq: 2, first_size, ..Default::default() };
        assert_eq!(decode_batch(&encode_batch(&b)).unwrap(), b);
    }
}

#[test]
fn a_windows_smallest_size_is_given_taken_back_or_left_alone() {
    let size = |s: &str| decode_batch(&format!(r#"{{"seq": 1, "ops": []{s}}}"#)).unwrap().min_size;
    assert_eq!(size(""), None, "nothing said");
    assert_eq!(size(r#", "min_size": null"#), Some(None), "none any more");
    assert_eq!(size(r#", "min_size": {"width": 700, "height": 500}"#), Some(Some((700.0, 500.0))));
    assert_eq!(size(r#", "min_size": {"width": 0, "height": 500}"#), Some(None), "not a size");
    for min_size in [Some(None), Some(Some((700.0, 500.0)))] {
        let b = Batch { seq: 2, min_size, ..Default::default() };
        assert_eq!(decode_batch(&encode_batch(&b)).unwrap(), b);
    }
}

#[test]
fn a_shared_value_set_by_the_interface_reaches_the_backend() {
    let mut t = kit_core::tree::Tree::default();
    let b = decode_batch(r#"{"seq": 1, "ops": [["sv", "table-1:size", 40]]}"#).unwrap();
    for op in b.ops {
        assert!(!t.apply(op).unwrap(), "a value changes no node");
    }
    assert_eq!(t.take_effects(), vec![kit_core::tree::Effect::Value("table-1:size".into(), 40.0)]);
}

#[test]
fn each_windows_commands_are_kept_whole_for_the_inspect_interface() {
    let mut t = kit_core::tree::Tree::default();
    assert!(t.commands_in(0).is_null(), "nothing published yet");
    let apply = |t: &mut kit_core::tree::Tree, ops: &str| {
        for op in decode_batch(&format!(r#"{{"seq": 1, "ops": {ops}}}"#)).unwrap().ops {
            t.apply(op).unwrap();
        }
    };
    let back = json!({"commands": [{"id": "go.back", "title": "Back"}]});
    assert!(!t.apply(Op::Commands { root: 0, doc: back.clone() }).unwrap(), "a publication changes no node");
    assert_eq!(t.commands_in(0), &back);
    // A later publication replaces it whole.
    apply(&mut t, r#"[["cm", {"commands": []}]]"#);
    assert_eq!(t.commands_in(0), &json!({"commands": []}));
    assert!(t.take_effects().is_empty());
    // Two windows publish in one batch: each has its own, until it is gone.
    apply(&mut t, r#"[["c",1,"window",{}],["a",0,1,0],["c",2,"window",{}],["a",0,2,0],["cm",{"menus":["one"]},1],["cm",{"menus":["two"]},2]]"#);
    assert_eq!((t.commands_in(1), t.commands_in(2)), (&json!({"menus": ["one"]}), &json!({"menus": ["two"]})));
    // One that has none any more says so.
    apply(&mut t, r#"[["cm",null,2]]"#);
    assert_eq!((t.commands_in(2), t.commands_kept(2).as_deref()), (&json!({"commands": []}), Some(&json!({"commands": []}))));
    apply(&mut t, r#"[["cm",{"menus":["two"]},2]]"#);
    // One that was taken out has its own for as long as it stays on the screen.
    apply(&mut t, r#"[["d",0,1]]"#);
    assert_eq!(t.commands_in(1), &json!({"menus": ["one"]}));
    t.let_go(1);
    apply(&mut t, r#"[["cm",{"menus":["late"]},1]]"#);
    // What was published in no window is what the others answer with.
    assert_eq!((t.commands_in(1), t.commands_in(2)), (&json!({"commands": []}), &json!({"menus": ["two"]})));
}

#[test]
fn a_styles_cursor_is_named_as_in_css() {
    use kit_core::{style::Style, surface::Cursor};
    let named = |s: &str| Style::from_json(s).unwrap().cursor;
    assert_eq!(named(r#"{"cursor": "col-resize"}"#), Some(Cursor::ColResize));
    assert_eq!(named(r#"{"cursor": "default"}"#), Some(Cursor::Default));
    assert_eq!(named(r#"{"cursor": "no-such-shape"}"#), Some(Cursor::Default));
    assert_eq!(named("{}"), None);
}

#[test]
fn a_batch_lands_at_once_unless_marked_animated() {
    assert!(!decode_batch(r#"{"seq": 1, "ops": []}"#).unwrap().animate);
    assert!(!decode_batch(r#"{"seq": 1, "animate": false, "ops": []}"#).unwrap().animate);
    assert!(decode_batch(r#"{"seq": 1, "animate": true, "ops": []}"#).unwrap().animate);
}

#[test]
fn rejects_bad_batches() {
    assert!(decode_batch("{}").is_err());
    assert!(decode_batch(r#"{"ops": [["zz", 1]]}"#).unwrap_err().contains("unknown op"));
    assert!(decode_batch(r#"{"ops": [["c", 1, "div", {}]]}"#).unwrap_err().contains("bad kind"));
    assert!(decode_batch(r#"{"ops": [["u", "x", {}]]}"#).unwrap_err().contains("expected an id"));
    assert!(decode_batch("not json").is_err());
}

#[test]
fn encodes_events_as_the_interface_reads_them() {
    let v = |e: Event| serde_json::from_str::<Value>(&e.encode()).unwrap();
    assert_eq!(v(Event::Press { id: 4, mods: Default::default() }), json!({"t": "press", "id": 4}));
    let held = Event::Key { key: " ".into(), shift: false, cmd: false, alt: false, ctrl: false, repeat: true, root: None, early: None, popup: None };
    assert_eq!(v(held), json!({"t": "key", "key": " ", "shift": false, "cmd": false, "alt": false, "ctrl": false, "repeat": true}));
    assert_eq!(v(Event::Navigate { to: "back", root: None }), json!({"t": "navigate", "to": "back"}));
    assert_eq!(v(Event::MenuItem { number: 12, root: None }), json!({"t": "menuitem", "number": 12}));
    assert_eq!(v(Event::MenuItem { number: 12, root: Some(4) }), json!({"t": "menuitem", "number": 12, "root": 4}));
    let mods = kit_core::protocol::PressMods { shift: true, cmd: true, count: 1, ..Default::default() };
    assert_eq!(v(Event::Press { id: 4, mods }), json!({"t": "press", "id": 4, "shift": true, "cmd": true}));
    assert_eq!(v(Event::Row { id: 2, key: "k".into(), action: 1, mods, at: None }), json!({"t": "row", "id": 2, "key": "k", "action": 1, "shift": true, "cmd": true}));
    // The second press of a double press carries its count; a single press does not.
    let twice = kit_core::protocol::PressMods { count: 2, ..Default::default() };
    assert_eq!(v(Event::Press { id: 4, mods: twice }), json!({"t": "press", "id": 4, "count": 2}));
    assert_eq!(v(Event::Row { id: 2, key: "k".into(), action: 0, mods: twice, at: None }), json!({"t": "row", "id": 2, "key": "k", "action": 0, "count": 2}));
    assert_eq!(v(Event::DoublePress { id: 4, early: None }), json!({"t": "dpress", "id": 4}));
    let early = kit_core::protocol::PressMods { early: Some("focus"), ..Default::default() };
    assert_eq!(v(Event::Press { id: 4, mods: early }), json!({"t": "press", "id": 4, "early": "focus"}));
    assert_eq!(v(Event::Row { id: 2, key: "k".into(), action: 0, mods: early, at: None }), json!({"t": "row", "id": 2, "key": "k", "action": 0, "early": "focus"}));
    let pressed = Event::Row { id: 2, key: "k".into(), action: 1, mods: Default::default(), at: Some([12.5, 40.0]) };
    assert_eq!(v(pressed), json!({"t": "row", "id": 2, "key": "k", "action": 1, "at": [12.5, 40.0]}));
    assert_eq!(v(Event::LongPress { id: 4, mods }), json!({"t": "longpress", "id": 4, "shift": true, "cmd": true}));
    assert_eq!(v(Event::Action { id: 4, n: 1, early: None }), json!({"t": "action", "id": 4, "n": 1}));
    assert_eq!(v(Event::Input { id: 2, v: "ab".into(), seq: 7 }), json!({"t": "input", "id": 2, "v": "ab", "seq": 7}));
    assert_eq!(v(Event::Password { id: 2, empty: false, same: true, expired: false }), json!({"t": "password", "id": 2, "empty": false, "same": true}));
    assert_eq!(v(Event::Submit { id: 2, v: "ab".into(), seq: 7, early: None }), json!({"t": "submit", "id": 2, "v": "ab", "seq": 7}));
    assert_eq!(v(Event::Focus { id: 2, on: true, keyboard: false }), json!({"t": "focus", "id": 2, "on": true}));
    assert_eq!(v(Event::Focus { id: 2, on: true, keyboard: true }), json!({"t": "focus", "id": 2, "on": true, "keyboard": true}));
    assert_eq!(v(Event::FocusWithin { id: 2, on: false }), json!({"t": "focuswithin", "id": 2, "on": false}));
    assert_eq!(v(Event::Selection { id: 2, start: 3, end: 9 }), json!({"t": "selection", "id": 2, "start": 3, "end": 9}));
    assert_eq!(v(Event::Hover { id: 2, on: false }), json!({"t": "hover", "id": 2, "on": false}));
    assert_eq!(v(Event::Scroll { id: 2, x: 0.0, y: 12.5 }), json!({"t": "scroll", "id": 2, "x": 0.0, "y": 12.5}));
    assert_eq!(v(Event::Size { id: 2, w: 300.0, h: 200.5 }), json!({"t": "size", "id": 2, "w": 300.0, "h": 200.5}));
    assert_eq!(v(Event::Range { id: 2, first: 3, last: 40, columns: None }), json!({"t": "range", "id": 2, "first": 3, "last": 40}));
    assert_eq!(v(Event::Range { id: 2, first: 5, last: 40, columns: Some(5) }), json!({"t": "range", "id": 2, "first": 5, "last": 40, "columns": 5}));
    assert_eq!(v(Event::Rows { id: 2, first: 3, last: 40, req: 7 }), json!({"t": "rows", "id": 2, "first": 3, "last": 40, "req": 7}));
    assert_eq!(v(Event::FocusedFirst { ask: 3, found: true }), json!({"t": "focusedfirst", "ask": 3, "found": true}));
    assert_eq!(v(Event::FocusPlace { ask: 4, rect: None, visible: None }), json!({"t": "focusplace", "ask": 4}));
    assert_eq!(
        v(Event::FocusPlace { ask: 5, rect: Some([1.0, 2.0, 3.0, 4.0]), visible: Some([1.0, 2.0, 3.0, 0.0]) }),
        json!({"t": "focusplace", "ask": 5, "rect": [1.0, 2.0, 3.0, 4.0], "visible": [1.0, 2.0, 3.0, 0.0]})
    );
    assert_eq!(v(Event::Presented { seq: 9, ms: 1.5 }), json!({"t": "presented", "seq": 9, "ms": 1.5}));
    assert_eq!(v(Event::PresentedIn { ask: 6, shown: false }), json!({"t": "presentedin", "ask": 6, "shown": false}));
    assert_eq!(v(Event::Handed { ask: 7, handed: true }), json!({"t": "handed", "ask": 7, "handed": true}));
    assert_eq!(v(Event::Error { message: "m".into() }), json!({"t": "error", "message": "m"}));
    assert_eq!(v(Event::Ping { seq: 5 }), json!({"t": "ping", "seq": 5}));
    assert_eq!(v(Event::Closed), json!({"t": "closed"}));
    assert_eq!(v(Event::WindowClosed { root: None, hold: None, is_quit: false }), json!({"t": "windowclosed"}));
    assert_eq!(v(Event::WindowClosed { root: None, hold: None, is_quit: true }), json!({"t": "windowclosed", "isQuit": true}));
    assert_eq!(v(Event::WindowClosed { root: Some(7), hold: Some(kit_core::protocol::Hold::Asked), is_quit: false }), json!({"t": "windowclosed", "root": 7, "hold": "asked"}));
    assert_eq!(v(Event::WindowClosed { root: None, hold: Some(kit_core::protocol::Hold::Over), is_quit: false }), json!({"t": "windowclosed", "hold": "over"}));
    assert_eq!(v(Event::QuitRequest), json!({"t": "quitrequest"}));
    assert_eq!(v(Event::SystemMenuClosed { id: 3, value: Some("copy".into()), early: None }), json!({"t": "system-menu-closed", "id": 3, "value": "copy"}));
    assert_eq!(v(Event::SystemMenuClosed { id: 3, value: None, early: None }), json!({"t": "system-menu-closed", "id": 3, "value": null}));
    assert_eq!(v(Event::Launch { launch: kit_core::launch::Launch::Activate, ask: None, is_by_press: false }), json!({"t": "launch", "kind": "activate"}));
    assert_eq!(v(Event::Launch { launch: kit_core::launch::Launch::Activate, ask: None, is_by_press: true }), json!({"t": "launch", "kind": "activate", "isByPress": true}));
    assert_eq!(v(Event::ActivationToken { req: 3, environment: [("A", "t".into())].into() }), json!({"t": "activationtoken", "req": 3, "environment": {"A": "t"}}));
    assert_eq!(v(Event::ActivationToken { req: 4, environment: [].into() }), json!({"t": "activationtoken", "req": 4, "environment": {}}));
    assert_eq!(v(Event::Copied { req: 2, taken: false }), json!({"t": "copied", "req": 2, "taken": false}));
    // None that is held, and nobody knows: never the same.
    assert_eq!(v(Event::HeldWindows { req: 4, windows: Some(vec![]) }), json!({"t": "heldwindows", "req": 4, "windows": []}));
    assert_eq!(v(Event::HeldWindows { req: 4, windows: None }), json!({"t": "heldwindows", "req": 4}));
    assert_eq!(
        v(Event::CutText { req: 5, text: Some("a.pdf".into()), rect: Some([1.0, 2.0, 30.0, 18.0]) }),
        json!({"t": "cuttext", "req": 5, "text": "a.pdf", "rect": [1.0, 2.0, 30.0, 18.0]})
    );
    assert_eq!(v(Event::CutText { req: 6, text: None, rect: None }), json!({"t": "cuttext", "req": 6}));
    assert_eq!(v(Event::Launch { launch: kit_core::launch::Launch::Open { paths: vec!["/a".into()], is_in_new_window: false }, ask: Some(3), is_by_press: false }), json!({"t": "launch", "kind": "open", "paths": ["/a"], "ask": 3}));
    assert_eq!(v(Event::Launch { launch: kit_core::launch::Launch::Link { uri: "one:a?b=c".into() }, ask: None, is_by_press: false }), json!({"t": "launch", "kind": "link", "uri": "one:a?b=c"}));
}

#[test]
fn decodes_requests() {
    assert_eq!(Request::decode(r#"{"op":"stats"}"#).unwrap(), Request::Stats);
    assert_eq!(Request::decode(r#"{"op":"rect","id":5}"#).unwrap(), Request::Rect { id: 5 });
    assert_eq!(Request::decode(r#"{"op":"scroll","id":5}"#).unwrap(), Request::Scroll { id: 5 });
    assert_eq!(Request::decode(r#"{"op":"caret","id":5}"#).unwrap(), Request::Caret { id: 5 });
    assert_eq!(Request::decode(r#"{"op":"value","name":"feed"}"#).unwrap(), Request::Value { name: "feed".into() });
    assert_eq!(Request::decode(r#"{"op":"appearance","dark":true}"#).unwrap(), Request::Appearance { dark: Some(true) });
    assert_eq!(Request::decode(r#"{"op":"appearance","dark":null}"#).unwrap(), Request::Appearance { dark: None });
    let none = std::collections::HashMap::new;
    assert_eq!(Request::decode(r#"{"op":"language","tag":"ja"}"#).unwrap(), Request::Language { tag: Some("ja".into()), words: none() });
    assert_eq!(Request::decode(r#"{"op":"language","tag":null}"#).unwrap(), Request::Language { tag: None, words: none() });
    assert_eq!(Request::decode(r#"{"op":"language","tag":""}"#).unwrap(), Request::Language { tag: None, words: none() });
    assert_eq!(
        Request::decode(r#"{"op":"language","tag":"fr","words":{"cut":"Couper","copy":3}}"#).unwrap(),
        Request::Language { tag: Some("fr".into()), words: [("cut".into(), "Couper".into())].into() }
    );
    assert_eq!(Request::decode(r#"{"op":"window","open":true}"#).unwrap(), Request::Window { open: true });
    assert_eq!(Request::decode(r#"{"op":"window","open":false}"#).unwrap(), Request::Window { open: false });
    assert_eq!(Request::decode(r#"{"op":"unfinished","summary":"Copying"}"#).unwrap(), Request::Unfinished { summary: Some("Copying".into()), window: None });
    let in_one = Request::Unfinished { summary: Some("Copying".into()), window: Some("transfer".into()) };
    assert_eq!(Request::decode(r#"{"op":"unfinished","summary":"Copying","window":"transfer"}"#).unwrap(), in_one);
    assert_eq!(Request::decode(r#"{"op":"unfinished","summary":null}"#).unwrap(), Request::Unfinished { summary: None, window: None });
    assert_eq!(Request::decode(r#"{"op":"quit"}"#).unwrap(), Request::Quit { asks: false });
    assert_eq!(Request::decode(r#"{"op":"quit","asks":true}"#).unwrap(), Request::Quit { asks: true });
    let answer = |rest: &str| Request::decode(&format!(r#"{{"op":"launched","ask":3{rest}}}"#)).unwrap();
    for (rest, is) in [
        (r#","root":7"#, LaunchAnswer::Root(7)),
        (r#","window":"b""#, LaunchAnswer::Named("b".into())),
        (r#","refused":true"#, LaunchAnswer::Refused),
        ("", LaunchAnswer::Any),
    ] {
        assert_eq!(answer(rest), Request::Launched { ask: 3, answer: is });
    }
    assert!(Request::decode(r#"{"op":"launched","root":7}"#).is_err(), "of no launch");
    assert_eq!(Request::decode(r#"{"op":"bringForward","root":7}"#).unwrap(), Request::BringForward { root: 7 });
    assert!(Request::decode(r#"{"op":"bringForward"}"#).is_err(), "of no window");
    assert_eq!(Request::decode(r#"{"op":"closeWindow"}"#).unwrap(), Request::CloseWindow { root: None });
    assert_eq!(Request::decode(r#"{"op":"closeWindow","root":7}"#).unwrap(), Request::CloseWindow { root: Some(7) });
    assert!(Request::decode(r#"{"op":"window"}"#).is_err());
    assert_eq!(Request::decode(r#"{"op":"activationToken","req":3}"#).unwrap(), Request::ActivationToken { req: 3, can_open_nothing: false });
    let maybe = r#"{"op":"activationToken","req":3,"canOpenNothing":true}"#;
    assert_eq!(Request::decode(maybe).unwrap(), Request::ActivationToken { req: 3, can_open_nothing: true });
    assert!(Request::decode(r#"{"op":"activationToken"}"#).is_err());
    assert_eq!(Request::decode(r#"{"op":"heldWindows","req":4}"#).unwrap(), Request::HeldWindows { req: 4 });
    assert!(Request::decode(r#"{"op":"heldWindows"}"#).is_err());
    let copies = vec![vec!["ab".to_string(), "cd".into()], vec![]];
    assert_eq!(Request::decode(r#"{"op":"quitCopies","req":6,"copies":[["ab","cd"],[]],"within":9}"#).unwrap(), Request::QuitCopies { req: 6, copies, within: 9 });
    for bad in [r#"{"op":"quitCopies","req":6,"within":9}"#, r#"{"op":"quitCopies","req":6,"copies":["ab"],"within":9}"#, r#"{"op":"quitCopies","req":6,"copies":[["ab",1]],"within":9}"#, r#"{"op":"quitCopies","req":6,"copies":[]}"#] {
        assert!(Request::decode(bad).is_err(), "{bad}");
    }
    assert_eq!(
        Request::decode(r#"{"op":"cutText","req":5,"id":7,"at":[120,48.5]}"#).unwrap(),
        Request::CutText { req: 5, id: 7, at: [120.0, 48.5] }
    );
    assert!(Request::decode(r#"{"op":"cutText","req":5,"id":7}"#).is_err());
    assert!(Request::decode(r#"{"op":"cutText","id":7,"at":[1,2]}"#).is_err());
    assert_eq!(Request::decode(r#"{"op":"copy","req":2,"text":"84"}"#).unwrap(), Request::Copy { req: 2, text: "84".into(), files: vec![] });
    assert_eq!(
        Request::decode(r#"{"op":"copy","req":3,"files":["/a/b","/c"]}"#).unwrap(),
        Request::Copy { req: 3, text: "b\nc".into(), files: vec!["/a/b".into(), "/c".into()] }
    );
    assert!(Request::decode(r#"{"op":"copy","req":3,"files":["b"]}"#).is_err());
    assert!(Request::decode(r#"{"op":"copy","req":3,"files":[]}"#).is_err());
    assert_eq!(Request::decode(r#"{"op":"readClipboard","req":4}"#).unwrap(), Request::ReadClipboard { req: 4 });
    assert_eq!(Request::decode(r#"{"op":"watchClipboard","on":true}"#).unwrap(), Request::WatchClipboard { on: true });
    assert!(Request::decode(r#"{"op":"copy","text":"84"}"#).is_err());
    assert!(Request::decode(r#"{"op":"copy","req":2}"#).is_err());
    assert!(Request::decode(r#"{"op":"nope"}"#).is_err());
    assert!(Request::decode(r#"{"op":"scrolling","mode":"own"}"#).is_err());
    assert_eq!(Request::decode(r#"{"op":"launch","launch":"native"}"#).unwrap(), Request::Launch { launch: GlideLaunch::Native });
    assert_eq!(Request::decode(r#"{"op":"launch","launch":"chosen"}"#).unwrap(), Request::Launch { launch: GlideLaunch::Chosen });
    assert!(Request::decode(r#"{"op":"launch","launch":"0.2"}"#).is_err());
    assert_eq!(GlideLaunch::default(), GlideLaunch::Native);
    // The lift's return has no switch since T331: a native list's, the physics' own.
    assert!(Request::decode(r#"{"op":"lift-return","lift":"native"}"#).is_err());
}

#[test]
fn an_element_claims_only_the_chords_it_names() {
    use kit_core::props::claims_key;
    let list: Vec<String> = ["ArrowUp", "ArrowDown", "Mod+a", "*"].iter().map(|s| s.to_string()).collect();
    // The arrows, with Shift or Alt (extend, jump) or nothing: the list's.
    assert!(claims_key(&list, "ArrowUp", false, false, false));
    // With the shortcut modifier: not named, so on to the window (Command-Up: Enclosing Folder).
    assert!(!claims_key(&list, "ArrowUp", true, false, false));
    assert!(!claims_key(&list, "ArrowUp", true, true, false), "Control elsewhere than macOS sets both");
    // Named with Mod: the list's (Select All).
    assert!(claims_key(&list, "a", true, false, false));
    // Control alone, on macOS: Ctrl+ names it.
    assert!(!claims_key(&list, "ArrowDown", false, true, false));
    assert!(claims_key(&["Ctrl+ArrowDown".to_string()], "ArrowDown", false, true, false));
    // Type-ahead: a typed character, never a chord.
    assert!(claims_key(&list, "x", false, false, true));
    assert!(!claims_key(&list, "x", true, false, false));
}

#[test]
fn decodes_a_menu_shown_by_the_system() {
    let menu = |s: &str| match Request::decode(s) {
        Ok(Request::SystemMenu { id, menu }) => Ok((id, menu)),
        Ok(r) => panic!("{r:?}"),
        Err(e) => Err(e),
    };
    assert_eq!(Request::decode(r#"{"op":"system-menus"}"#).unwrap(), Request::SystemMenus);
    let (id, m) = menu(
        r#"{"op":"system-menu","id":7,"anchor":"edit","selected":"copy","minWidth":160,"gap":2,"iconSize":14,"iconStroke":1.5,"entries":[
            {"value":"copy","label":"Copy","icon":{"v":24,"o":"M4 12h16"},"shortcut":"Mod+C","isChecked":true},
            {"separator":true},
            {"group":"Change"},
            {"label":"More","icon":{"v":24,"o":"M4 12h16"},"isDisabled":true,"entries":[{"value":"upper","label":"Upper","isDisabled":true,"isDestructive":true}]}]}"#,
    )
    .unwrap();
    let item = |value: &str, label: &str| MenuItem { value: value.into(), label: label.into(), icon: None, shortcut: None, is_disabled: false, is_checked: false, is_destructive: false };
    let line = Some(Glyph { v: 24, o: "M4 12h16".into(), f: None, faint: None });
    assert_eq!(id, 7);
    assert_eq!(m.place, MenuPlace::Element("edit".into()));
    assert_eq!(m.selected.as_deref(), Some("copy"));
    assert_eq!((m.min_width, m.gap, m.icon_size, m.icon_stroke), (160.0, 2.0, 14.0, 1.5));
    assert_eq!(
        m.entries,
        vec![
            MenuEntry::Item(MenuItem { icon: line.clone(), shortcut: Some("Mod+C".into()), is_checked: true, ..item("copy", "Copy") }),
            MenuEntry::Separator,
            MenuEntry::Group("Change".into()),
            MenuEntry::Submenu {
                label: "More".into(),
                icon: line,
                is_disabled: true,
                entries: vec![MenuEntry::Item(MenuItem { is_disabled: true, is_destructive: true, ..item("upper", "Upper") })],
            },
        ]
    );
    assert_eq!(menu(r#"{"op":"system-menu","id":1,"at":[12,34.5],"entries":[]}"#).unwrap().1.place, MenuPlace::Point(12.0, 34.5));
    // The window it opens in, when the app says which.
    assert_eq!(m.root, None);
    assert_eq!(menu(r#"{"op":"system-menu","id":1,"root":9,"anchor":"edit","entries":[]}"#).unwrap().1.root, Some(9));
    // Where it opens, its number and its lines are all needed.
    for bad in [
        r#"{"op":"system-menu","id":1,"entries":[]}"#,
        r#"{"op":"system-menu","id":1,"anchor":"a","at":[1,2],"entries":[]}"#,
        r#"{"op":"system-menu","id":1,"at":[1],"entries":[]}"#,
        r#"{"op":"system-menu","anchor":"a","entries":[]}"#,
        r#"{"op":"system-menu","id":1,"anchor":"a"}"#,
        r#"{"op":"system-menu","id":1,"anchor":"a","entries":[{"value":"x"}]}"#,
        r#"{"op":"system-menu","id":1,"anchor":"a","entries":[{"label":"X"}]}"#,
        r#"{"op":"system-menu","id":1,"anchor":"a","entries":[{"value":"x","label":"X","icon":{"v":24}}]}"#,
    ] {
        assert!(menu(bad).is_err(), "{bad}");
    }
}

#[test]
fn a_batch_moves_when_any_change_in_it_does() {
    let is_moving = |s: &str| decode_batch(s).unwrap().is_moving();
    assert!(is_moving(r#"{"animate": true, "ops": [["b"]]}"#));
    assert!(is_moving(r#"{"ops": [["b"], ["an", true], ["b"]]}"#));
    assert!(!is_moving(r#"{"ops": [["b"]]}"#));
}
