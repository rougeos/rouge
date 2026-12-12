//! systemd-homed, through homectl. Only the service calls these.

use crate::util::{self, Out};
use serde_json::Value;
use std::time::Duration;

/// A homed operation can take minutes (a filesystem check after an unclean
/// shutdown, a large image); anything longer means homed is stuck.
const TIMEOUT: Duration = Duration::from_secs(600);

pub fn homectl(args: &[&str], env: &[(&str, &str)]) -> Result<Out, String> {
    let mut a = vec!["--no-pager", "--no-legend", "--no-ask-password"];
    a.extend_from_slice(args);
    util::run_opts("homectl", &a, env, TIMEOUT, true)
}

/// homectl that must succeed.
pub fn call(what: &str, args: &[&str], env: &[(&str, &str)]) -> Result<Out, String> {
    let o = homectl(args, env)?;
    if o.code != 0 {
        return Err(format!("{what}: homectl exited {}: {}", o.code, o.text()));
    }
    Ok(o)
}

/// Every home homed knows, with its state ("inactive", "active", "dirty",
/// "unfixated", "absent", ...).
pub fn list() -> Result<Vec<(String, String)>, String> {
    let o = call("list", &["list"], &[])?;
    Ok(o.stdout
        .lines()
        .filter_map(|l| {
            let f: Vec<&str> = l.split_whitespace().collect();
            if f.len() >= 4 {
                Some((f[0].to_string(), f[3].to_string()))
            } else {
                None
            }
        })
        .collect())
}

pub struct Home {
    pub name: String,
    pub state: String,
    pub uid: u32,
    pub gid: u32,
    pub member_of: Vec<String>,
    pub real_name: String,
    pub image: String,
}

impl Home {
    pub fn active(&self) -> bool {
        // "lingering": active, with sign-out not yet finished.
        matches!(self.state.as_str(), "active" | "lingering")
    }
    pub fn admin(&self) -> bool {
        self.member_of.iter().any(|g| g == "wheel")
    }
    pub fn dir(&self) -> String {
        format!("/home/{}", self.name)
    }
}

fn state_of(v: &Value) -> String {
    // The state is in the record's per-machine "status" section.
    if let Some(st) = v.get("status").and_then(Value::as_object) {
        for s in st.values() {
            if let Some(x) = s.get("state").and_then(Value::as_str) {
                return x.to_string();
            }
        }
    }
    "unknown".to_string()
}

fn num(v: &Value, key: &str) -> u32 {
    if let Some(n) = v.get(key).and_then(Value::as_u64) {
        return n as u32;
    }
    if let Some(b) = v.get("binding").and_then(Value::as_object) {
        for s in b.values() {
            if let Some(n) = s.get(key).and_then(Value::as_u64) {
                return n as u32;
            }
        }
    }
    0
}

pub fn inspect(name: &str) -> Result<Home, String> {
    let o = call(&format!("inspect {name}"), &["inspect", "--json=short", name], &[])?;
    let v: Value = serde_json::from_str(o.stdout.trim()).map_err(|e| format!("inspect {name}: {e}"))?;
    let image = v
        .get("binding")
        .and_then(Value::as_object)
        .and_then(|b| b.values().find_map(|s| s.get("imagePath").and_then(Value::as_str)))
        .or_else(|| v.get("imagePath").and_then(Value::as_str))
        .unwrap_or("")
        .to_string();
    Ok(Home {
        name: name.to_string(),
        state: state_of(&v),
        uid: num(&v, "uid"),
        gid: num(&v, "gid"),
        member_of: v
            .get("memberOf")
            .and_then(Value::as_array)
            .map(|a| a.iter().filter_map(|x| x.as_str().map(String::from)).collect())
            .unwrap_or_default(),
        real_name: v.get("realName").and_then(Value::as_str).unwrap_or("").to_string(),
        image: if image.is_empty() { format!("/home/{name}.home") } else { image },
    })
}

/// Whether homed knows the account at all.
pub fn exists(name: &str) -> Result<bool, String> {
    Ok(list()?.iter().any(|(n, _)| n == name))
}

/// The recovery key homectl prints after creating a home with one:
/// eight groups of eight "modhex" characters.
pub fn find_recovery_key(text: &str) -> Option<String> {
    const MODHEX: &str = "cbdefghijklnrtuv";
    text.split(|c: char| c.is_whitespace())
        .find(|w| {
            let g: Vec<&str> = w.split('-').collect();
            g.len() == 8 && g.iter().all(|p| p.len() == 8 && p.chars().all(|c| MODHEX.contains(c)))
        })
        .map(String::from)
}
