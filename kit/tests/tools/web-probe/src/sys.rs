//! The process tree's CPU time and memory, read with the system's own tools (`ps`, and
//! `footprint` on macOS: physical footprint, the macOS counterpart of PSS), and the inspect
//! socket.

use std::collections::BTreeMap;
use std::io::{BufRead, BufReader, Read, Write};
use std::process::Command;

use serde_json::Value;

pub fn inspect(sock: &str, req: &Value) -> Result<Value, String> {
    let mut s = std::os::unix::net::UnixStream::connect(sock).map_err(|e| e.to_string())?;
    writeln!(s, "{req}").map_err(|e| e.to_string())?;
    let mut line = String::new();
    BufReader::new(s).read_line(&mut line).map_err(|e| e.to_string())?;
    serde_json::from_str(&line).map_err(|e| e.to_string())
}

/// The screen as our compositor composed it (its control socket, `"picture"`), saved as PNG:
/// what is on screen, where the inspect interface's snapshot is the window drawn again.
pub fn compositor_picture(sock: &str, path: &std::path::Path) -> Result<(), String> {
    let e = |e: std::io::Error| e.to_string();
    let mut s = std::os::unix::net::UnixStream::connect(sock).map_err(e)?;
    writeln!(s, "{}", serde_json::json!({"cmd": "picture"})).map_err(e)?;
    let mut r = BufReader::new(s);
    let mut line = String::new();
    r.read_line(&mut line).map_err(e)?;
    let v: Value = serde_json::from_str(&line).map_err(|e| e.to_string())?;
    let n = v["bytes"].as_u64().ok_or_else(|| format!("no picture: {v}"))?;
    let mut png = vec![0; n as usize];
    r.read_exact(&mut png).map_err(e)?;
    std::fs::write(path, png).map_err(e)
}

/// The screen's scale, changed now, as a window's move to another screen changes it.
pub fn set_scale(sock: &str, scale: f32) -> Result<(), String> {
    let e = |e: std::io::Error| e.to_string();
    let mut s = std::os::unix::net::UnixStream::connect(sock).map_err(e)?;
    writeln!(s, "{}", serde_json::json!({"cmd": "set_scale", "scale": scale})).map_err(e)?;
    let mut line = String::new();
    BufReader::new(s).read_line(&mut line).map_err(e)?;
    let v: Value = serde_json::from_str(&line).map_err(|e| e.to_string())?;
    if v["ok"] == true && v["scale"].as_f64() == Some(f64::from(scale)) { Ok(()) } else { Err(format!("scale {scale} not set: {v}")) }
}

/// This process and its descendants: (pid, kind, command).
fn tree() -> Vec<(u32, String)> {
    let me = std::process::id();
    let out = Command::new("ps").args(["-A", "-o", "pid=,ppid=,command="]).output().map(|o| String::from_utf8_lossy(&o.stdout).to_string()).unwrap_or_default();
    let rows: Vec<(u32, u32, String)> = out
        .lines()
        .filter_map(|l| {
            let mut it = l.split_whitespace();
            let pid = it.next()?.parse().ok()?;
            let ppid = it.next()?.parse().ok()?;
            Some((pid, ppid, it.collect::<Vec<_>>().join(" ")))
        })
        .collect();
    let mut set = vec![me];
    let mut grew = true;
    while grew {
        grew = false;
        for (p, pp, _) in &rows {
            if set.contains(pp) && !set.contains(p) {
                set.push(*p);
                grew = true;
            }
        }
    }
    rows.into_iter().filter(|(p, ..)| set.contains(p)).map(|(p, _, c)| (p, kind(p == me, &c))).collect()
}

fn kind(me: bool, cmd: &str) -> String {
    if me {
        return "ours".into();
    }
    match cmd.split("--type=").nth(1).and_then(|r| r.split_whitespace().next()) {
        Some("utility") => {
            let sub = cmd.split("--utility-sub-type=").nth(1).and_then(|r| r.split_whitespace().next()).unwrap_or("");
            format!("utility:{}", sub.rsplit('.').nth(1).unwrap_or(sub))
        }
        Some(t) => t.into(),
        None => "other".into(),
    }
}

/// CPU seconds by process kind.
pub fn cpu_tree() -> BTreeMap<String, f64> {
    let mut m = BTreeMap::new();
    for (pid, k) in tree() {
        let out = Command::new("ps").args(["-o", "time=", "-p", &pid.to_string()]).output().map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string()).unwrap_or_default();
        // [[dd-]hh:]mm:ss.ss
        let secs = out.split(':').fold(0.0, |acc, p| acc * 60.0 + p.replace('-', "").parse::<f64>().unwrap_or(0.0));
        *m.entry(k).or_insert(0.0) += secs;
    }
    m
}

pub fn print_cpu(title: &str, a: &BTreeMap<String, f64>, b: &BTreeMap<String, f64>, secs: f64) {
    let mut parts = Vec::new();
    let mut total = 0.0;
    for (k, v) in b {
        let d = v - a.get(k).copied().unwrap_or(0.0);
        total += d;
        parts.push(format!("{k} {:.0}%", d / secs * 100.0));
    }
    println!("{title}: total {:.0}% of one core; {}", total / secs * 100.0, parts.join(", "));
}

/// Physical footprint by process kind, in MiB, and the total.
pub fn footprint_tree() -> String {
    let mut m: BTreeMap<String, (f64, u32)> = BTreeMap::new();
    for (pid, k) in tree() {
        let mb = footprint(pid);
        let e = m.entry(k).or_insert((0.0, 0));
        e.0 += mb;
        e.1 += 1;
    }
    let total: f64 = m.values().map(|v| v.0).sum();
    let parts: Vec<String> = m.iter().map(|(k, (mb, n))| format!("{k}x{n} {mb:.0}")).collect();
    format!("footprint {total:.0} MiB ({})", parts.join(", "))
}

#[cfg(target_os = "macos")]
fn footprint(pid: u32) -> f64 {
    let out = Command::new("footprint").args(["--noCategories", "-f", "bytes", "-p", &pid.to_string()]).output().map(|o| String::from_utf8_lossy(&o.stdout).to_string()).unwrap_or_default();
    out.lines()
        .find_map(|l| l.trim().strip_prefix("phys_footprint:").map(|v| v.trim().trim_end_matches(" B").trim().parse::<f64>().unwrap_or(0.0)))
        .unwrap_or(0.0)
        / 1048576.0
}

#[cfg(not(target_os = "macos"))]
fn footprint(pid: u32) -> f64 {
    // Proportional set size.
    std::fs::read_to_string(format!("/proc/{pid}/smaps_rollup"))
        .ok()
        .and_then(|s| s.lines().find_map(|l| l.strip_prefix("Pss:").map(|v| v.trim().trim_end_matches("kB").trim().parse::<f64>().unwrap_or(0.0))))
        .unwrap_or(0.0)
        / 1024.0
}
