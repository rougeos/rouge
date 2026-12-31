//! The inspect interface's wire format, with a stand-in backend.

use std::io::{BufRead, BufReader, Write};
use std::sync::{Arc, Mutex};

use kit_core::inspect::{Action, Drawn, InspectNode, Inspector, handle, serve};
use serde_json::{Value, json};

#[derive(Default)]
struct Fake {
    acted: Mutex<Vec<(String, Action)>>,
    snaps: Mutex<Vec<(String, Option<[f32; 4]>)>>,
    items: Mutex<Vec<(u32, Option<String>)>>,
}

impl Inspector for Fake {
    fn tree(&self, _surface: Option<&str>) -> Result<InspectNode, String> {
        Ok(InspectNode {
            id: Some("root".into()),
            role: "group".into(),
            bounds: [0.0, 0.0, 100.0, 50.0],
            children: vec![
                InspectNode { id: Some("inc".into()), role: "button".into(), label: Some("+".into()), states: vec!["focusable".into()], ..Default::default() },
                InspectNode { id: Some("note".into()), role: "textbox".into(), value: Some("a wrnog word".into()), misspelled: vec!["wrnog".into()], ..Default::default() },
            ],
            ..Default::default()
        })
    }
    fn act(&self, id: &str, action: Action, _surface: Option<&str>) -> Result<(), String> {
        if id == "missing" {
            return Err("no node missing".into());
        }
        self.acted.lock().unwrap().push((id.into(), action));
        Ok(())
    }
    fn menu_item(&self, number: u32, surface: Option<&str>) -> Result<(), String> {
        self.items.lock().unwrap().push((number, surface.map(Into::into)));
        Ok(())
    }
    fn snapshot(&self, path: &str, area: Option<[f32; 4]>, _surface: Option<&str>) -> Result<(), String> {
        self.snaps.lock().unwrap().push((path.into(), area));
        Ok(())
    }
    fn wait_idle(&self, _timeout_s: f64, _surface: Option<&str>) -> Result<(), String> {
        Ok(())
    }
    fn frames(&self, _surface: Option<&str>) -> Result<u64, String> {
        Ok(42)
    }
}

#[test]
fn answers_each_op() {
    let f = Fake::default();
    let tree = handle(&f, r#"{"op":"tree"}"#);
    assert_eq!(tree["ok"]["children"][0], json!({"id": "inc", "role": "button", "label": "+", "bounds": [0.0, 0.0, 0.0, 0.0], "states": ["focusable"]}));
    // A text field's misspelled words, as marked; a node with none has no such key (T317).
    assert_eq!(tree["ok"]["children"][1]["misspelled"], json!(["wrnog"]));
    assert_eq!(handle(&f, r#"{"op":"act","id":"inc"}"#), json!({"ok": true}));
    assert_eq!(handle(&f, r#"{"op":"act","id":"inc","action":"focus"}"#), json!({"ok": true}));
    assert_eq!(*f.acted.lock().unwrap(), vec![("inc".to_string(), Action::Press), ("inc".to_string(), Action::Focus)]);
    assert_eq!(handle(&f, r#"{"op":"act","id":"missing"}"#), json!({"error": "no node missing"}));
    assert!(handle(&f, r#"{"op":"act","id":"inc","action":"dance"}"#)["error"].is_string());
    // An item of the menu bar, by its number, in the window named or in none.
    assert_eq!(handle(&f, r#"{"op":"menuitem","number":12}"#), json!({"ok": true}));
    assert_eq!(handle(&f, r#"{"op":"menuitem","number":3,"surface":"two"}"#), json!({"ok": true}));
    for not_one in [r#"{"op":"menuitem"}"#, r#"{"op":"menuitem","number":-1}"#, r#"{"op":"menuitem","number":"3"}"#, r#"{"op":"menuitem","number":4294967296}"#] {
        assert!(handle(&f, not_one)["error"].is_string(), "{not_one}");
    }
    assert_eq!(*f.items.lock().unwrap(), vec![(12, None), (3, Some("two".to_string()))]);
    assert_eq!(handle(&f, r#"{"op":"frames"}"#), json!({"ok": 42}));
    assert_eq!(handle(&f, r#"{"op":"idle","timeout":1}"#), json!({"ok": true}));
    // A backend that cannot present on request says so.
    assert!(handle(&f, r#"{"op":"present"}"#)["error"].is_string());
    assert!(handle(&f, r#"{"op":"snapshot"}"#)["error"].is_string());
    assert!(handle(&f, "garbage")["error"].is_string());
    // Snapshots: the window, a rectangle, a node's bounds; an empty or unknown node is refused.
    assert_eq!(handle(&f, r#"{"op":"snapshot","path":"a.png"}"#), json!({"ok": true}));
    assert_eq!(handle(&f, r#"{"op":"snapshot","path":"b.png","rect":[1,2,3,4]}"#), json!({"ok": true}));
    assert_eq!(handle(&f, r#"{"op":"snapshot","path":"c.png","id":"root"}"#), json!({"ok": true}));
    assert!(handle(&f, r#"{"op":"snapshot","path":"d.png","id":"inc"}"#)["error"].is_string());
    assert!(handle(&f, r#"{"op":"snapshot","path":"e.png","id":"nothing"}"#)["error"].is_string());
    assert_eq!(
        *f.snaps.lock().unwrap(),
        vec![("a.png".to_string(), None), ("b.png".to_string(), Some([1.0, 2.0, 3.0, 4.0])), ("c.png".to_string(), Some([0.0, 0.0, 100.0, 50.0]))]
    );
    // The appearance: this stand-in does not implement it, so the default refuses.
    assert!(handle(&f, r#"{"op":"appearance","dark":true}"#)["error"].is_string());
    assert!(handle(&f, r#"{"op":"appearance","dark":"yes"}"#)["error"].is_string());
    // Reduced motion, the same: refused by the default, and a value that is not a boolean.
    assert!(handle(&f, r#"{"op":"reduced_motion","on":true}"#)["error"].is_string());
    assert!(handle(&f, r#"{"op":"reduced_motion","on":"yes"}"#)["error"].as_str().unwrap().contains("true, false or null"));
    // The accent, the same: refused by the default, and a value that is no color.
    assert!(handle(&f, r#"{"op":"accent"}"#)["error"].is_string());
    assert!(handle(&f, r#"{"op":"accent","color":"blue"}"#)["error"].as_str().unwrap().contains("#rrggbb or null"));
    let t = f.tree(None).unwrap();
    assert_eq!(t.find("inc").unwrap().label.as_deref(), Some("+"));
    // This stand-in reports no drawing: the default refuses.
    assert!(handle(&f, r#"{"op":"drawn","id":"inc"}"#)["error"].is_string());
}

#[test]
fn serves_on_a_socket() {
    let dir = std::env::temp_dir().join(format!("kit-inspect-test-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("i.sock");
    serve(path.to_str().unwrap(), Arc::new(Fake::default())).unwrap();
    let mut s = std::os::unix::net::UnixStream::connect(&path).unwrap();
    writeln!(s, r#"{{"op":"frames"}}"#).unwrap();
    let mut line = String::new();
    BufReader::new(s.try_clone().unwrap()).read_line(&mut line).unwrap();
    let v: Value = serde_json::from_str(&line).unwrap();
    assert_eq!(v, json!({"ok": 42}));
    let _ = std::fs::remove_dir_all(&dir);
}

/// A backend that reports what it draws.
struct Moving;

impl Inspector for Moving {
    fn tree(&self, _surface: Option<&str>) -> Result<InspectNode, String> {
        Ok(InspectNode::default())
    }
    fn act(&self, _id: &str, _action: Action, _surface: Option<&str>) -> Result<(), String> {
        Ok(())
    }
    fn snapshot(&self, _path: &str, _area: Option<[f32; 4]>, _surface: Option<&str>) -> Result<(), String> {
        Ok(())
    }
    fn wait_idle(&self, _timeout_s: f64, _surface: Option<&str>) -> Result<(), String> {
        Ok(())
    }
    fn frames(&self, _surface: Option<&str>) -> Result<u64, String> {
        Ok(0)
    }
    fn drawn(&self, ids: &[String], _surface: Option<&str>) -> Result<Vec<Option<Drawn>>, String> {
        Ok(ids
            .iter()
            .map(|id| {
                (id == "dot").then(|| Drawn {
                    bounds: [10.0, 0.0, 16.0, 16.0],
                    target: [100.0, 0.0, 16.0, 16.0],
                    opacity: 0.5,
                    scale: 1.0,
                    fill: Some("#ff0000ff".into()),
                    moving: true,
                    exiting: false,
                    dragging: None,
                })
            })
            .collect())
    }
}

#[test]
fn reports_what_is_drawn_while_it_moves() {
    let dot = json!({"bounds": [10.0, 0.0, 16.0, 16.0], "target": [100.0, 0.0, 16.0, 16.0], "opacity": 0.5, "scale": 1.0,
        "fill": "#ff0000ff", "moving": true, "exiting": false});
    assert_eq!(handle(&Moving, r#"{"op":"drawn","id":"dot"}"#), json!({"ok": dot}));
    assert_eq!(handle(&Moving, r#"{"op":"drawn","id":"gone"}"#), json!({"ok": null}));
    assert_eq!(handle(&Moving, r#"{"op":"drawn","ids":["dot","gone"]}"#), json!({"ok": {"dot": dot, "gone": null}}));
    assert!(handle(&Moving, r#"{"op":"drawn"}"#)["error"].is_string());
    assert!(handle(&Moving, r#"{"op":"drawn","ids":[1]}"#)["error"].is_string());
}

#[test]
fn a_request_takes_the_surface_named_or_the_one_shown() {
    use kit_core::inspect::surface_for;
    let three = [("menu-bar", true), ("dock", true), ("panel", false)];
    assert_eq!(surface_for(Some("dock"), &three), Ok(Some(1)));
    assert_eq!(surface_for(Some("panel"), &three), Err("shell surface \"panel\" is not shown".into()));
    assert_eq!(surface_for(Some("nope"), &three), Err("no shell surface \"nope\" (declared: menu-bar, dock, panel)".into()));
    assert_eq!(surface_for(None, &three), Err("2 shell surfaces are shown (menu-bar, dock): name one with \"surface\"".into()));
    assert_eq!(surface_for(None, &[("menu-bar", true), ("panel", false)]), Ok(Some(0)));
    assert_eq!(surface_for(None, &[("panel", false)]), Err("no shell surface is shown (declared: panel)".into()));
}

#[test]
fn clock_and_input_requests_are_checked_before_the_backend() {
    let ins = Fake::default();
    let said = |line: &str| handle(&ins, line)["error"].as_str().unwrap_or_default().to_string();
    assert_eq!(said(r#"{"op":"clock","advance":-1}"#), "clock advances by 0 to 10000 ms");
    assert_eq!(said(r#"{"op":"clock","advance":"1"}"#), "clock advances by 0 to 10000 ms");
    assert_eq!(said(r#"{"op":"clock","advance":16.7}"#), "this backend cannot move its clock");
    assert_eq!(said(r#"{"op":"input","type":"press"}"#), "input press needs an id");
    assert_eq!(said(r#"{"op":"input","type":"key"}"#), "input key needs a name");
    assert_eq!(said(r#"{"op":"input","type":"swipe","id":"a"}"#), "unknown input type \"swipe\"");
    assert_eq!(said(r#"{"op":"input","type":"hover","id":"a"}"#), "this backend cannot take input");
}
