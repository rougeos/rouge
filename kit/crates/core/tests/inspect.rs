//! The inspect interface's wire format, with a stand-in backend.

use std::io::{BufRead, BufReader, Write};
use std::sync::{Arc, Mutex};

use kit_core::inspect::{Action, InspectNode, Inspector, handle, serve};
use serde_json::{Value, json};

#[derive(Default)]
struct Fake {
    acted: Mutex<Vec<(String, Action)>>,
}

impl Inspector for Fake {
    fn tree(&self) -> Result<InspectNode, String> {
        Ok(InspectNode {
            role: "group".into(),
            bounds: [0.0, 0.0, 100.0, 50.0],
            children: vec![InspectNode { id: Some("inc".into()), role: "button".into(), label: Some("+".into()), states: vec!["focusable".into()], ..Default::default() }],
            ..Default::default()
        })
    }
    fn act(&self, id: &str, action: Action) -> Result<(), String> {
        if id == "missing" {
            return Err("no node missing".into());
        }
        self.acted.lock().unwrap().push((id.into(), action));
        Ok(())
    }
    fn snapshot(&self, _path: &str) -> Result<(), String> {
        Ok(())
    }
    fn wait_idle(&self, _timeout_s: f64) -> Result<(), String> {
        Ok(())
    }
    fn frames(&self) -> Result<u64, String> {
        Ok(42)
    }
}

#[test]
fn answers_each_op() {
    let f = Fake::default();
    let tree = handle(&f, r#"{"op":"tree"}"#);
    assert_eq!(tree["ok"]["children"][0], json!({"id": "inc", "role": "button", "label": "+", "bounds": [0.0, 0.0, 0.0, 0.0], "states": ["focusable"]}));
    assert_eq!(handle(&f, r#"{"op":"act","id":"inc"}"#), json!({"ok": true}));
    assert_eq!(handle(&f, r#"{"op":"act","id":"inc","action":"focus"}"#), json!({"ok": true}));
    assert_eq!(*f.acted.lock().unwrap(), vec![("inc".to_string(), Action::Press), ("inc".to_string(), Action::Focus)]);
    assert_eq!(handle(&f, r#"{"op":"act","id":"missing"}"#), json!({"error": "no node missing"}));
    assert!(handle(&f, r#"{"op":"act","id":"inc","action":"dance"}"#)["error"].is_string());
    assert_eq!(handle(&f, r#"{"op":"frames"}"#), json!({"ok": 42}));
    assert_eq!(handle(&f, r#"{"op":"idle","timeout":1}"#), json!({"ok": true}));
    assert!(handle(&f, r#"{"op":"snapshot"}"#)["error"].is_string());
    assert!(handle(&f, "garbage")["error"].is_string());
    let t = f.tree().unwrap();
    assert_eq!(t.find("inc").unwrap().label.as_deref(), Some("+"));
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
