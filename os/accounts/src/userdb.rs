//! systemd's user database interface (io.systemd.UserDatabase over Varlink),
//! served from the records: how the rest of the OS (nss-systemd, so getent,
//! id, ls, logind, polkit) learns about our users without /etc/passwd
//! (spec 26 section 9). <https://systemd.io/USER_GROUP_API/>
//!
//! Varlink: one JSON object per message, each followed by a NUL byte. A call
//! with "more" gets every match, each reply but the last marked "continues".
//! The answers come from an in-memory copy of the records, so a lookup never
//! waits for an account operation.

use crate::record::Record;
use serde_json::{json, Map, Value};
use std::io::{BufRead, BufReader, Write};
use std::os::unix::fs::PermissionsExt;
use std::os::unix::net::{UnixListener, UnixStream};
use std::sync::{Arc, RwLock};

pub const SERVICE: &str = "io.rouge.Accounts";
pub const DIR: &str = "/run/systemd/userdb";
const ADMIN_GROUP: &str = "wheel";

pub type Snapshot = Arc<RwLock<Vec<Record>>>;

pub fn user_record(r: &Record) -> Value {
    let mut v = json!({"userName": r.user_name, "uid": r.uid, "gid": r.gid, "realName": r.real_name,
                       "homeDirectory": format!("/home/{}", r.user_name), "shell": "/bin/bash",
                       "disposition": "regular", "service": SERVICE});
    if r.admin {
        v["memberOf"] = json!([ADMIN_GROUP]);
    }
    v
}

pub fn group_record(r: &Record) -> Value {
    json!({"groupName": r.user_name, "gid": r.gid, "disposition": "regular", "service": SERVICE})
}

fn err(name: &str) -> Value {
    json!({"error": name, "parameters": {}})
}

/// The replies to one call (each a full message), or an error.
pub fn answer(call: &Value, records: &[Record]) -> Vec<Value> {
    let method = call.get("method").and_then(Value::as_str).unwrap_or("");
    let empty = Map::new();
    let p = call.get("parameters").and_then(Value::as_object).unwrap_or(&empty);
    let more = call.get("more").and_then(Value::as_bool).unwrap_or(false);
    if let Some(s) = p.get("service").and_then(Value::as_str) {
        if s != SERVICE {
            return vec![err("io.systemd.UserDatabase.BadService")];
        }
    }
    let s = |k: &str| p.get(k).and_then(Value::as_str);
    let n = |k: &str| p.get(k).and_then(Value::as_u64);
    let items: Vec<Value> = match method {
        "io.systemd.UserDatabase.GetUserRecord" => records
            .iter()
            .filter(|r| s("userName").map(|x| x == r.user_name).unwrap_or(true))
            .filter(|r| n("uid").map(|x| x == r.uid as u64).unwrap_or(true))
            .map(|r| json!({"record": user_record(r), "incomplete": false}))
            .collect(),
        "io.systemd.UserDatabase.GetGroupRecord" => records
            .iter()
            .filter(|r| s("groupName").map(|x| x == r.user_name).unwrap_or(true))
            .filter(|r| n("gid").map(|x| x == r.gid as u64).unwrap_or(true))
            .map(|r| json!({"record": group_record(r), "incomplete": false}))
            .collect(),
        "io.systemd.UserDatabase.GetMemberships" => records
            .iter()
            .filter(|r| r.admin)
            .filter(|r| s("userName").map(|x| x == r.user_name).unwrap_or(true))
            .filter(|_| s("groupName").map(|x| x == ADMIN_GROUP).unwrap_or(true))
            .map(|r| json!({"userName": r.user_name, "groupName": ADMIN_GROUP}))
            .collect(),
        "org.varlink.service.GetInfo" => {
            return vec![json!({"parameters": {"vendor": "Rouge", "product": "rouge-accounts", "version": "1",
                                              "url": "", "interfaces": ["io.systemd.UserDatabase"]}})];
        }
        _ => return vec![err("org.varlink.service.MethodNotFound")],
    };
    if items.is_empty() {
        return vec![err("io.systemd.UserDatabase.NoRecordFound")];
    }
    if !more {
        return vec![json!({"parameters": items[0]})];
    }
    let last = items.len() - 1;
    items
        .into_iter()
        .enumerate()
        .map(|(i, it)| if i < last { json!({"parameters": it, "continues": true}) } else { json!({"parameters": it}) })
        .collect()
}

fn serve_conn(stream: UnixStream, snap: Snapshot) {
    let mut w = match stream.try_clone() {
        Ok(s) => s,
        Err(_) => return,
    };
    let _ = stream.set_read_timeout(Some(std::time::Duration::from_secs(60)));
    let mut r = BufReader::new(stream);
    loop {
        let mut buf = Vec::new();
        match r.read_until(0, &mut buf) {
            Ok(0) | Err(_) => return,
            Ok(_) => {}
        }
        if buf.last() == Some(&0) {
            buf.pop();
        }
        let call: Value = match serde_json::from_slice(&buf) {
            Ok(v) => v,
            Err(_) => return,
        };
        let oneway = call.get("oneway").and_then(Value::as_bool).unwrap_or(false);
        let replies = {
            let recs = snap.read().unwrap_or_else(|e| e.into_inner());
            answer(&call, &recs)
        };
        if oneway {
            continue;
        }
        for m in replies {
            let mut b = m.to_string().into_bytes();
            b.push(0);
            if w.write_all(&b).is_err() {
                return;
            }
        }
    }
}

/// Listen on /run/systemd/userdb/io.rouge.Accounts, in a thread of its own.
pub fn start(snap: Snapshot) -> Result<(), String> {
    std::fs::create_dir_all(DIR).map_err(|e| format!("mkdir {DIR}: {e}"))?;
    let path = format!("{DIR}/{SERVICE}");
    let _ = std::fs::remove_file(&path);
    let l = UnixListener::bind(&path).map_err(|e| format!("bind {path}: {e}"))?;
    // Every user's lookups come here; the records hold nothing secret.
    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o666)).map_err(|e| e.to_string())?;
    std::thread::spawn(move || {
        for s in l.incoming().flatten() {
            let snap = snap.clone();
            std::thread::spawn(move || serve_conn(s, snap));
        }
    });
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::record::sample;

    #[test]
    fn lookups() {
        let mut a = sample("u1");
        a.uid = 1000;
        let mut b = sample("u2");
        b.uid = 1001;
        b.gid = 1001;
        b.admin = false;
        let recs = vec![a, b];
        let by_name = answer(&json!({"method": "io.systemd.UserDatabase.GetUserRecord",
                                     "parameters": {"userName": "u2", "service": SERVICE}}), &recs);
        assert_eq!(by_name.len(), 1);
        assert_eq!(by_name[0]["parameters"]["record"]["uid"], 1001);
        assert!(by_name[0]["parameters"]["record"].get("memberOf").is_none());
        let all = answer(&json!({"method": "io.systemd.UserDatabase.GetUserRecord", "parameters": {}, "more": true}), &recs);
        assert_eq!(all.len(), 2);
        assert_eq!(all[0]["continues"], true);
        assert!(all[1].get("continues").is_none());
        let none = answer(&json!({"method": "io.systemd.UserDatabase.GetUserRecord", "parameters": {"uid": 5}}), &recs);
        assert_eq!(none[0]["error"], "io.systemd.UserDatabase.NoRecordFound");
        let bad = answer(&json!({"method": "io.systemd.UserDatabase.GetUserRecord", "parameters": {"service": "x"}}), &recs);
        assert_eq!(bad[0]["error"], "io.systemd.UserDatabase.BadService");
        let m = answer(&json!({"method": "io.systemd.UserDatabase.GetMemberships", "parameters": {"userName": "u1"}, "more": true}), &recs);
        assert_eq!(m.len(), 1);
        assert_eq!(m[0]["parameters"]["groupName"], "wheel");
        let g = answer(&json!({"method": "io.systemd.UserDatabase.GetGroupRecord", "parameters": {"gid": 1001}}), &recs);
        assert_eq!(g[0]["parameters"]["record"]["groupName"], "u2");
    }
}
