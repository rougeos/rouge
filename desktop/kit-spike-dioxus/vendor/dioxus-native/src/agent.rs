//! SPIKE: the agent tree server.
//!
//! When `ROUGE_AGENT_SOCKET` is set, the app listens on that Unix socket for
//! newline-delimited JSON requests and answers each with one JSON line:
//!
//! - `{"cmd":"tree"}` returns the window's semantic tree: AccessKit roles and
//!   names, with the author id (the element's `id` attribute) of every control,
//!   values, states, bounds and supported actions.
//! - `{"cmd":"click","id":"counter-button"}`
//! - `{"cmd":"set_value","id":"name-input","value":"Ada"}`
//! - `{"cmd":"focus","id":"name-input"}`
//!
//! Actions act on the node directly (a DOM event targeted at it), not through
//! synthetic pointer input. The tree is the same enriched AccessKit tree pushed
//! to AT-SPI, so agents and screen readers see one schema.
//!
//! In the desktop design this would travel over a Wayland protocol to the
//! compositor; a socket keeps the spike self-contained.

use std::collections::HashMap;
use std::io::{BufRead, BufReader, Write};
use std::os::unix::net::UnixListener;
use std::path::PathBuf;
use std::sync::mpsc;
use std::time::Duration;

use accesskit::{Action, Node, NodeId, Role, Toggled};
use blitz_shell::accessibility::{enriched_tree, node_by_author_id, perform_action};
use blitz_shell::{BlitzShellEvent, BlitzShellProxy, View};
use serde_json::{Value, json};
use winit::window::WindowId;

use crate::{DioxusNativeEvent, DioxusNativeWindowRenderer};

pub struct AgentRequest {
    pub line: String,
    pub reply: mpsc::Sender<String>,
}

pub fn start(proxy: BlitzShellProxy, window: WindowId, path: PathBuf) {
    let _ = std::fs::remove_file(&path);
    let listener = match UnixListener::bind(&path) {
        Ok(l) => l,
        Err(e) => {
            eprintln!("agent socket {}: {e}", path.display());
            return;
        }
    };
    eprintln!("agent socket listening on {}", path.display());
    std::thread::spawn(move || {
        for stream in listener.incoming().flatten() {
            let proxy = proxy.clone();
            std::thread::spawn(move || {
                let Ok(read) = stream.try_clone() else { return };
                let mut write = stream;
                for line in BufReader::new(read).lines() {
                    let Ok(line) = line else { break };
                    let (tx, rx) = mpsc::channel();
                    proxy.send_event(BlitzShellEvent::embedder_event(DioxusNativeEvent::Agent {
                        window,
                        request: AgentRequest { line, reply: tx },
                    }));
                    let reply = rx
                        .recv_timeout(Duration::from_secs(5))
                        .unwrap_or_else(|_| r#"{"error":"timeout"}"#.to_string());
                    if writeln!(write, "{reply}").is_err() {
                        break;
                    }
                }
            });
        }
    });
}

pub fn handle(view: &mut View<DioxusNativeWindowRenderer>, line: &str) -> String {
    let req: Value = match serde_json::from_str(line) {
        Ok(v) => v,
        Err(e) => return json!({ "error": format!("bad request: {e}") }).to_string(),
    };
    let cmd = req["cmd"].as_str().unwrap_or("");
    match cmd {
        "tree" => {
            let doc = view.doc.inner();
            let update = enriched_tree(&doc);
            let nodes: HashMap<u64, &Node> = update.nodes.iter().map(|(id, n)| (id.0, n)).collect();
            let focus = update.focus.0;
            let tree = node_json(u64::MAX, &nodes, focus);
            json!({ "tree": tree }).to_string()
        }
        "click" | "focus" | "set_value" => {
            let Some(author_id) = req["id"].as_str() else {
                return json!({ "error": "missing id" }).to_string();
            };
            let action = match cmd {
                "click" => Action::Click,
                "focus" => Action::Focus,
                _ => Action::SetValue,
            };
            let result = {
                let mut doc = view.doc.inner_mut();
                match node_by_author_id(&doc, author_id) {
                    Some(node) => perform_action(&mut doc, node, action, req["value"].as_str()),
                    None => Err(format!("no node with id {author_id}")),
                }
            };
            // Run the event handlers and re-render now, so the next `tree`
            // reflects the action.
            view.poll();
            view.request_redraw();
            match result {
                Ok(()) => json!({ "ok": true }).to_string(),
                Err(e) => json!({ "error": e }).to_string(),
            }
        }
        _ => json!({ "error": format!("unknown cmd {cmd:?}") }).to_string(),
    }
}

/// Convert to JSON, folding away what carries no meaning for an agent: text
/// runs (their text is already in the parent's name) and unnamed generic
/// containers without an author id (their children are hoisted).
fn node_json(id: u64, nodes: &HashMap<u64, &Node>, focus: u64) -> Vec<Value> {
    let Some(node) = nodes.get(&id) else { return vec![] };
    let children: Vec<Value> = node
        .children()
        .iter()
        .flat_map(|c: &NodeId| node_json(c.0, nodes, focus))
        .collect();
    let role = node.role();
    if role == Role::TextRun {
        return vec![];
    }
    let meaningless = matches!(role, Role::GenericContainer | Role::Unknown)
        && node.author_id().is_none()
        && node.label().is_none();
    if meaningless {
        return children;
    }
    let mut out = serde_json::Map::new();
    out.insert("role".into(), json!(format!("{role:?}")));
    if let Some(a) = node.author_id() {
        out.insert("id".into(), json!(a));
    }
    if let Some(l) = node.label() {
        out.insert("name".into(), json!(l));
    }
    if let Some(v) = node.value() {
        out.insert("value".into(), json!(v));
    }
    if let Some(t) = node.toggled() {
        out.insert("checked".into(), json!(t == Toggled::True));
    }
    if node.is_disabled() {
        out.insert("disabled".into(), json!(true));
    }
    if id == focus {
        out.insert("focused".into(), json!(true));
    }
    if let Some(b) = node.bounds() {
        out.insert("bounds".into(), json!([b.x0.round(), b.y0.round(), (b.x1 - b.x0).round(), (b.y1 - b.y0).round()]));
    }
    let actions: Vec<&str> = [(Action::Click, "click"), (Action::Focus, "focus"), (Action::SetValue, "set_value")]
        .into_iter()
        .filter(|(a, _)| node.supports_action(*a))
        .map(|(_, n)| n)
        .collect();
    if !actions.is_empty() {
        out.insert("actions".into(), json!(actions));
    }
    if !children.is_empty() {
        out.insert("children".into(), Value::Array(children));
    }
    vec![Value::Object(out)]
}
