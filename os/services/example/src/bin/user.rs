//! rouge-example-user: the per-user half of the skeleton (os/docs/service.md).
//! A user unit: it keeps a secret of the user's in its state folder inside
//! the user's encrypted folder (~/config/xdg/state/rouge-example), calls
//! the system half's Count(), and writes the signed reply there, signed
//! again with the user's secret. Then it exits.

#[path = "../common.rs"]
mod common;

use common::*;
use serde_json::{json, Value};
use std::os::unix::net::UnixStream;
use std::time::Duration;

fn run() -> std::io::Result<()> {
    let dir = state_dir()?;
    let key = secret(&dir)?;
    let mut s = UnixStream::connect(SOCKET)?;
    let call = json!({ "method": format!("{INTERFACE}.Count"), "parameters": {} });
    rouge_peer::write_message(&mut s, call.to_string().as_bytes(), Duration::from_secs(5))?;
    let reply = rouge_peer::read_message(&mut s, MESSAGE_MAX, Duration::from_secs(10))
        .map_err(|e| std::io::Error::other(format!("no reply: {e:?}")))?;
    let v: Value = serde_json::from_slice(&reply).map_err(std::io::Error::other)?;
    if let Some(e) = v.get("error") {
        return Err(std::io::Error::other(format!("refused: {e}")));
    }
    let p = &v["parameters"];
    let text = format!("{}:{}", p["uid"], p["count"]);
    let out = json!({ "reply": p, "user_mac": mac(&key, &text) });
    write_atomic(&dir, "last.json", out.to_string().as_bytes())?;
    println!("rouge-example-user: count {} for uid {}", p["count"], p["uid"]);
    Ok(())
}

fn main() {
    if let Err(e) = run() {
        eprintln!("rouge-example-user: {e}");
        std::process::exit(1);
    }
}
