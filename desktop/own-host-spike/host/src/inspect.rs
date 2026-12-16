//! A small inspect socket: newline-delimited JSON-RPC 2.0 over a Unix socket, with the methods
//! and result shapes of Rune's inspect protocol that the React proof's scripts use
//! (`hello`, `tree`, `action`, `quit`). Requests are answered on the UI thread.

use std::io::{BufRead, BufReader, Write};
use std::os::unix::net::UnixListener;
use std::time::Duration;

use serde_json::{Value, json};

use crate::{UserEvent, wake};

pub fn serve(path: String) {
    let _ = std::fs::remove_file(&path);
    let Ok(listener) = UnixListener::bind(&path) else {
        eprintln!("ownhost: cannot bind inspect socket {path}");
        return;
    };
    std::thread::Builder::new()
        .name("ownhost-inspect".into())
        .spawn(move || {
            for conn in listener.incoming().flatten() {
                std::thread::spawn(move || {
                    let mut w = match conn.try_clone() {
                        Ok(w) => w,
                        Err(_) => return,
                    };
                    let r = BufReader::new(conn);
                    for line in r.lines() {
                        let Ok(line) = line else { break };
                        let Ok(req) = serde_json::from_str::<Value>(&line) else { continue };
                        let id = req.get("id").cloned().unwrap_or(json!(null));
                        let method = req.get("method").and_then(|m| m.as_str()).unwrap_or("").to_string();
                        let params = req.get("params").cloned().unwrap_or(json!({}));
                        let (tx, rx) = std::sync::mpsc::channel();
                        let reply = if wake(UserEvent::Inspect(method, params, tx)) {
                            rx.recv_timeout(Duration::from_secs(20)).unwrap_or(json!({"error": {"code": -32000, "message": "timeout"}}))
                        } else {
                            json!({"error": {"code": -32000, "message": "not running"}})
                        };
                        let out = if let Some(e) = reply.get("error") {
                            json!({"jsonrpc": "2.0", "id": id, "error": e})
                        } else {
                            json!({"jsonrpc": "2.0", "id": id, "result": reply})
                        };
                        if w.write_all((out.to_string() + "\n").as_bytes()).is_err() {
                            break;
                        }
                    }
                });
            }
        })
        .ok();
}
