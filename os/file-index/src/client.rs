//! The command for tests and tools: ask the running index as the launcher
//! would, read its status, or ask the root helper directly.

use crate::helper;
use crate::proto::{self, Reply, Request};
use serde_json::json;
use std::os::unix::ffi::OsStrExt;

fn runtime() -> Result<std::path::PathBuf, String> {
    Ok(std::path::PathBuf::from(std::env::var_os("XDG_RUNTIME_DIR").ok_or("XDG_RUNTIME_DIR is not set")?).join("rouge/file-index"))
}

fn lossy(p: &[u8]) -> String {
    String::from_utf8_lossy(p).into_owned()
}

fn reply_json(r: &Reply) -> serde_json::Value {
    match r {
        Reply::Answer { seq, flags, total, micros, rows } => json!({
            "seq": seq, "ready": flags & proto::A_READY != 0, "fuzzy": flags & proto::A_FUZZY != 0,
            "cut": flags & proto::A_CUT != 0, "truncated": flags & proto::A_TRUNCATED != 0,
            "estimate": flags & proto::A_ESTIMATE != 0,
            "total": total, "micros": micros,
            "rows": rows.iter().map(|r| json!({"kind": r.kind, "dir": r.dir, "path": lossy(&r.path)})).collect::<Vec<_>>(),
        }),
        Reply::Opened { seq, row, path } => json!({"opened": {"seq": seq, "row": row, "path": lossy(path)}}),
        Reply::Gone { seq, row } => json!({"gone": {"seq": seq, "row": row}}),
        Reply::Prepared { seq } => json!({"prepared": seq}),
        Reply::Error { seq, code, message } => json!({"error": {"seq": seq, "code": code, "message": message}}),
    }
}

/// `query [--socket P] [--limit N] [--prepare] [--open ROW] TEXT...`:
/// prints one JSON object. Exit 0 with an answer, 1 refused or an error,
/// 2 when the socket cannot be reached.
pub fn query(args: &[String]) -> i32 {
    let mut socket = None;
    let mut limit = 50u16;
    let mut prepare = false;
    let mut open = None;
    let mut rename: Option<(String, String)> = None;
    let mut words = Vec::new();
    let mut it = args.iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "--socket" => socket = it.next().cloned(),
            "--limit" => limit = it.next().and_then(|v| v.parse().ok()).unwrap_or(50),
            "--prepare" => prepare = true,
            "--open" => open = it.next().and_then(|v| v.parse::<u16>().ok()),
            // For tests: a rename between the answer and the Open.
            "--rename-before-open" => rename = it.next().cloned().zip(it.next().cloned()),
            _ => words.push(a.clone()),
        }
    }
    let path = match socket.map(std::path::PathBuf::from).map(Ok).unwrap_or_else(|| runtime().map(|r| r.join("query"))) {
        Ok(p) => p,
        Err(e) => {
            println!("{}", json!({"error": {"message": e}}));
            return 2;
        }
    };
    let fd = match proto::connect(path.as_os_str().as_bytes()) {
        Ok(fd) => fd,
        Err(e) => {
            println!("{}", json!({"connect": false, "error": {"message": format!("{}: {e}", path.display())}}));
            return 2;
        }
    };
    let mut out = json!({"connect": true});
    let mut buf = vec![0u8; proto::MAX_PACKET + 16];
    let mut get = |fd| -> Option<Reply> {
        match proto::recv(fd, &mut buf, false) {
            Ok(Some(n)) => Reply::decode(&buf[..n]).ok(),
            _ => None,
        }
    };
    let code = (|| {
        if prepare {
            let t = std::time::Instant::now();
            if proto::send(fd, &Request::Prepare { seq: 1 }.encode()).is_err() {
                return 1;
            }
            match get(fd) {
                Some(Reply::Prepared { .. }) => out["prepared_ms"] = json!(t.elapsed().as_millis() as u64),
                Some(r) => {
                    out["reply"] = reply_json(&r);
                    return 1;
                }
                None => {
                    out["error"] = json!({"message": "closed"});
                    return 1;
                }
            }
        }
        let t = std::time::Instant::now();
        if proto::send(fd, &Request::Query { seq: 2, limit, text: words.join(" ") }.encode()).is_err() {
            // A refused connection is told so, then closed: read why.
            match get(fd) {
                Some(r) => out["reply"] = reply_json(&r),
                None => out["error"] = json!({"message": "closed"}),
            }
            return 1;
        }
        match get(fd) {
            Some(r @ Reply::Answer { .. }) => {
                out["round_trip_us"] = json!(t.elapsed().as_micros() as u64);
                out["answer"] = reply_json(&r);
            }
            Some(r) => {
                out["reply"] = reply_json(&r);
                return 1;
            }
            None => {
                out["error"] = json!({"message": "closed without an answer"});
                return 1;
            }
        }
        if let Some(row) = open {
            if let Some((a, b)) = &rename {
                if let Err(e) = std::fs::rename(a, b) {
                    out["error"] = json!({"message": format!("rename: {e}")});
                    return 1;
                }
            }
            if proto::send(fd, &Request::Open { seq: 2, row }.encode()).is_err() {
                return 1;
            }
            let mut b = vec![0u8; proto::MAX_PACKET + 16];
            match proto::recv_fd(fd, &mut b) {
                Ok((n, f)) => match Reply::decode(&b[..n]) {
                    Ok(r) => {
                        out["open"] = reply_json(&r);
                        // What the descriptor sent with Opened is.
                        if let Some(f) = f {
                            let target = std::fs::read_link(format!("/proc/self/fd/{}", f.raw())).map(|p| p.display().to_string()).unwrap_or_default();
                            out["open"]["descriptor"] = json!(target);
                        }
                    }
                    Err(_) => return 1,
                },
                Err(_) => return 1,
            }
        }
        0
    })();
    // SAFETY: our own socket.
    unsafe { libc::close(fd) };
    println!("{out}");
    code
}

/// `status [--socket P]`: the Varlink status call; prints its reply.
pub fn status(args: &[String]) -> i32 {
    let path = match args.iter().position(|a| a == "--socket").and_then(|i| args.get(i + 1)) {
        Some(p) => std::path::PathBuf::from(p),
        None => match runtime() {
            Ok(r) => r.join("status"),
            Err(e) => {
                println!("{}", json!({"error": e}));
                return 2;
            }
        },
    };
    let mut s = match std::os::unix::net::UnixStream::connect(&path) {
        Ok(s) => s,
        Err(e) => {
            println!("{}", json!({"connect": false, "error": format!("{}: {e}", path.display())}));
            return 2;
        }
    };
    use std::io::{Read, Write};
    let _ = s.set_read_timeout(Some(std::time::Duration::from_secs(10)));
    if s.write_all(b"{\"method\":\"org.rouge.FileIndex.Status\"}\0").is_err() {
        println!("{}", json!({"error": "write"}));
        return 1;
    }
    let mut got = Vec::new();
    let mut b = [0u8; 4096];
    while !got.contains(&0) {
        match s.read(&mut b) {
            Ok(0) | Err(_) => break,
            Ok(n) => got.extend_from_slice(&b[..n]),
        }
    }
    match got.iter().position(|&x| x == 0) {
        Some(z) => {
            println!("{}", String::from_utf8_lossy(&got[..z]));
            0
        }
        None => {
            println!("{}", json!({"connect": true, "error": "closed without a reply"}));
            1
        }
    }
}

/// `changes-probe [--socket P] SINCE`: asks the root helper directly, as
/// the index would (for tests: a caller that is not the index service must
/// be refused).
pub fn changes_probe(args: &[String]) -> i32 {
    let mut socket = helper::SOCKET.to_string();
    let mut since = 0u64;
    let mut it = args.iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "--socket" => socket = it.next().cloned().unwrap_or_default(),
            v => since = v.parse().unwrap_or(0),
        }
    }
    match helper::ask(socket.as_bytes(), since) {
        Ok(v) => {
            println!("{}", json!({"answered": true, "folders": v.len(), "max_transid": v.iter().map(|c| c.transid).max()}));
            0
        }
        Err(e) => {
            println!("{}", json!({"answered": false, "error": e.to_string()}));
            1
        }
    }
}
