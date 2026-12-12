//! The smallest D-Bus client that does what the service needs: call a method
//! of org.freedesktop.home1.Manager on the system bus with string arguments,
//! and wait for its reply or error. Written here rather than taken from a
//! crate to keep the service's dependencies to two small crates.
//!
//! The calls that carry secrets (signing in, changing a password) go through
//! this rather than homectl: homectl reads secrets non-interactively only on
//! its first attempt, and after an authentication error it asks through the
//! password agent and waits there indefinitely.

use std::io::{BufRead, BufReader, Read, Write};
use std::os::unix::net::UnixStream;
use std::time::Duration;

const BUS: &str = "/run/dbus/system_bus_socket";

fn pad(buf: &mut Vec<u8>, align: usize) {
    while !buf.len().is_multiple_of(align) {
        buf.push(0);
    }
}

fn put_u32(buf: &mut Vec<u8>, v: u32) {
    pad(buf, 4);
    buf.extend_from_slice(&v.to_le_bytes());
}

fn put_str(buf: &mut Vec<u8>, s: &str) {
    put_u32(buf, s.len() as u32);
    buf.extend_from_slice(s.as_bytes());
    buf.push(0);
}

fn put_sig(buf: &mut Vec<u8>, s: &str) {
    buf.push(s.len() as u8);
    buf.extend_from_slice(s.as_bytes());
    buf.push(0);
}

/// One header field: (code, variant of the given type).
fn put_field(buf: &mut Vec<u8>, code: u8, ty: char, val: &str) {
    pad(buf, 8);
    buf.push(code);
    put_sig(buf, &ty.to_string());
    match ty {
        'g' => put_sig(buf, val),
        _ => put_str(buf, val),
    }
}

fn method_call(serial: u32, dest: &str, path: &str, iface: &str, member: &str, args: &[&str]) -> Vec<u8> {
    let mut body = Vec::new();
    for a in args {
        put_str(&mut body, a);
    }
    let mut fields = Vec::new();
    // The fields array starts at offset 16 of the message, a multiple of 8,
    // so offsets inside `fields` have the same alignment as in the message.
    put_field(&mut fields, 1, 'o', path);
    put_field(&mut fields, 2, 's', iface);
    put_field(&mut fields, 3, 's', member);
    put_field(&mut fields, 6, 's', dest);
    if !args.is_empty() {
        put_field(&mut fields, 8, 'g', &"s".repeat(args.len()));
    }
    let mut msg = vec![b'l', 1, 0, 1];
    msg.extend_from_slice(&(body.len() as u32).to_le_bytes());
    msg.extend_from_slice(&serial.to_le_bytes());
    msg.extend_from_slice(&(fields.len() as u32).to_le_bytes());
    msg.extend_from_slice(&fields);
    pad(&mut msg, 8);
    msg.extend_from_slice(&body);
    msg
}

struct Msg {
    kind: u8,
    reply_serial: Option<u32>,
    error_name: Option<String>,
    body: Vec<u8>,
}

fn u32_at(b: &[u8], off: usize) -> Result<u32, String> {
    b.get(off..off + 4)
        .map(|x| u32::from_le_bytes([x[0], x[1], x[2], x[3]]))
        .ok_or_else(|| "short D-Bus message".to_string())
}

fn read_msg(r: &mut impl Read) -> Result<Msg, String> {
    let mut head = [0u8; 16];
    r.read_exact(&mut head).map_err(|e| format!("D-Bus read: {e}"))?;
    if head[0] != b'l' {
        return Err("big-endian D-Bus message, not supported".to_string());
    }
    let body_len = u32_at(&head, 4)? as usize;
    let fields_len = u32_at(&head, 12)? as usize;
    let fields_padded = fields_len.div_ceil(8) * 8;
    let mut rest = vec![0u8; fields_padded + body_len];
    r.read_exact(&mut rest).map_err(|e| format!("D-Bus read: {e}"))?;
    let fields = &rest[..fields_len];
    let mut m = Msg { kind: head[1], reply_serial: None, error_name: None, body: rest[fields_padded..].to_vec() };
    // Offsets in `fields` are relative to message offset 16 (8-aligned).
    let mut i = 0;
    while i < fields.len() {
        i = i.div_ceil(8) * 8;
        if i >= fields.len() {
            break;
        }
        let code = fields[i];
        let slen = *fields.get(i + 1).ok_or("bad header field")? as usize;
        let sig = String::from_utf8_lossy(fields.get(i + 2..i + 2 + slen).ok_or("bad header field")?).to_string();
        i += 2 + slen + 1;
        match sig.as_str() {
            "u" => {
                i = i.div_ceil(4) * 4;
                let v = u32_at(fields, i)?;
                i += 4;
                if code == 5 {
                    m.reply_serial = Some(v);
                }
            }
            "s" | "o" => {
                i = i.div_ceil(4) * 4;
                let n = u32_at(fields, i)? as usize;
                let s = String::from_utf8_lossy(fields.get(i + 4..i + 4 + n).ok_or("bad header field")?).to_string();
                i += 4 + n + 1;
                if code == 4 {
                    m.error_name = Some(s);
                }
            }
            "g" => {
                let n = *fields.get(i).ok_or("bad header field")? as usize;
                i += 1 + n + 1;
            }
            other => return Err(format!("unexpected header field type {other:?}")),
        }
    }
    Ok(m)
}

fn first_string(body: &[u8]) -> String {
    match u32_at(body, 0) {
        Ok(n) => body.get(4..4 + n as usize).map(|s| String::from_utf8_lossy(s).to_string()).unwrap_or_default(),
        Err(_) => String::new(),
    }
}

pub struct Bus {
    stream: UnixStream,
    serial: u32,
}

impl Bus {
    pub fn system(timeout: Duration) -> Result<Bus, String> {
        let mut stream = UnixStream::connect(BUS).map_err(|e| format!("system bus: {e}"))?;
        stream.set_read_timeout(Some(timeout)).map_err(|e| e.to_string())?;
        let uid = unsafe { libc::geteuid() }.to_string();
        let hex: String = uid.bytes().map(|b| format!("{b:02x}")).collect();
        stream.write_all(format!("\0AUTH EXTERNAL {hex}\r\n").as_bytes()).map_err(|e| e.to_string())?;
        let mut line = String::new();
        BufReader::new(&stream).read_line(&mut line).map_err(|e| format!("D-Bus auth: {e}"))?;
        if !line.starts_with("OK ") {
            return Err(format!("D-Bus authentication refused: {}", line.trim()));
        }
        stream.write_all(b"BEGIN\r\n").map_err(|e| e.to_string())?;
        let mut bus = Bus { stream, serial: 0 };
        bus.call("org.freedesktop.DBus", "/org/freedesktop/DBus", "org.freedesktop.DBus", "Hello", &[])?;
        Ok(bus)
    }

    /// Call a method whose arguments are all strings; return the reply's
    /// first string argument (empty if none), or the D-Bus error.
    pub fn call(&mut self, dest: &str, path: &str, iface: &str, member: &str, args: &[&str]) -> Result<String, String> {
        self.serial += 1;
        let serial = self.serial;
        let msg = method_call(serial, dest, path, iface, member, args);
        self.stream.write_all(&msg).map_err(|e| format!("D-Bus write: {e}"))?;
        loop {
            let m = read_msg(&mut self.stream)?;
            if m.reply_serial != Some(serial) {
                continue; // a signal, such as NameAcquired
            }
            return match m.kind {
                2 => Ok(first_string(&m.body)),
                3 => Err(format!("{}: {}", m.error_name.unwrap_or_default(), first_string(&m.body))),
                k => Err(format!("unexpected D-Bus message type {k}")),
            };
        }
    }
}

/// Call org.freedesktop.home1.Manager.<member>(args...).
pub fn home1(member: &str, args: &[&str]) -> Result<String, String> {
    let mut bus = Bus::system(Duration::from_secs(600))?;
    bus.call("org.freedesktop.home1", "/org/freedesktop/home1", "org.freedesktop.home1.Manager", member, args)
}

/// A secret for homed: {"password": [...]}, each entry tried in turn.
pub fn secret(passwords: &[&str]) -> String {
    serde_json::json!({ "password": passwords }).to_string()
}
