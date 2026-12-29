//! The opening, by varlink: `Formats` and `Open`.

use std::io::{Read, Write};
use std::os::unix::net::UnixStream;
use std::time::{Duration, Instant};

use rouge_media_protocol::{Reason, CALL_MAX, CONFIG_MAX, SIDE_LONG, SIDE_SHORT, VERSION};
use rouge_peer::log;
use serde::Deserialize;
use serde_json::{json, Value};

use crate::ffmpeg::Decoder;
use crate::shares::Shares;

/// The whole opening, however many calls, has this long.
const OPENING: Duration = Duration::from_secs(20);
/// Calls in an opening, `Open` among them.
const CALLS_MAX: usize = 4;
/// The decoder's threads, by the page's measurement.
const VIDEO_THREADS: u32 = 4;

/// What an `Open` asks for.
struct Opened {
    codec: Codec,
    config: Vec<u8>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Codec {
    H264,
    Hevc,
    Aac,
}

impl Codec {
    pub fn is_video(self) -> bool {
        self != Codec::Aac
    }
    pub fn name(self) -> &'static std::ffi::CStr {
        match self {
            Codec::H264 => c"h264",
            Codec::Hevc => c"hevc",
            Codec::Aac => c"aac",
        }
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Call {
    method: String,
    #[serde(default)]
    parameters: Option<Value>,
    #[serde(default)]
    upgrade: bool,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct OpenParameters {
    version: i64,
    codec: String,
    config: String,
    width: i64,
    height: i64,
}

/// Why an `Open` is not granted. `Busy` is told apart from `Unsupported` in the
/// journal and in the answer.
pub enum Refused {
    Unsupported(Reason),
    Busy,
}

/// The caller's share of streams (src/shares.rs).
fn take_share(shares: Option<&mut Shares>, codec: Codec) -> Result<(), Refused> {
    if shares.is_some_and(|shares| !shares.take(codec.is_video())) {
        return Err(Refused::Busy);
    }
    Ok(())
}

fn reply(socket: &mut UnixStream, value: Value) -> bool {
    let mut bytes = value.to_string().into_bytes();
    bytes.push(0);
    socket.write_all(&bytes).is_ok()
}

fn error(socket: &mut UnixStream, name: &str, parameters: Value) -> bool {
    reply(socket, json!({"error": name, "parameters": parameters}))
}

/// One call, up to its zero byte. `buffer` keeps what came after it.
fn read_call(socket: &mut UnixStream, buffer: &mut Vec<u8>, deadline: Instant) -> Option<Vec<u8>> {
    loop {
        if let Some(end) = buffer.iter().position(|&b| b == 0) {
            if end > CALL_MAX {
                return None;
            }
            let call = buffer[..end].to_vec();
            buffer.drain(..=end);
            return Some(call);
        }
        if buffer.len() > CALL_MAX {
            return None;
        }
        let left = deadline.checked_duration_since(Instant::now()).filter(|d| !d.is_zero())?;
        socket.set_read_timeout(Some(left)).ok()?;
        let mut part = [0u8; 4096];
        match socket.read(&mut part) {
            Ok(0) | Err(_) => return None,
            Ok(n) => buffer.extend_from_slice(&part[..n]),
        }
    }
}

/// Answers calls until an `Open` is granted, and gives its decoder. None: the
/// connection is over.
pub fn opening(
    socket: &mut UnixStream,
    buffer: &mut Vec<u8>,
    app: &str,
    mut shares: Option<&mut Shares>,
) -> Option<(Codec, Decoder)> {
    let deadline = Instant::now() + OPENING;
    for _ in 0..CALLS_MAX {
        let bytes = read_call(socket, buffer, deadline)?;
        let call = std::str::from_utf8(&bytes)
            .ok()
            .filter(|s| s.trim_start().starts_with('{'))
            .and_then(|s| serde_json::from_str::<Call>(s).ok());
        let Some(call) = call else {
            error(socket, "org.varlink.service.InvalidParameter", json!({"parameter": "call"}));
            return None;
        };
        match call.method.as_str() {
            "com.rougeos.Media.Formats" if !call.upgrade => {
                let ok = reply(
                    socket,
                    json!({"parameters": {"version": VERSION, "formats": ["h264", "hevc", "aac"],
                        "maxWidth": SIDE_LONG, "maxHeight": SIDE_SHORT}}),
                );
                if !ok {
                    return None;
                }
            }
            "com.rougeos.Media.Open" if call.upgrade => match open(call.parameters) {
                Ok((version, opened)) => {
                    if let Err(refused) = take_share(shares.take(), opened.codec) {
                        refuse(socket, refused, app);
                        return None;
                    }
                    let threads = if opened.codec.is_video() { VIDEO_THREADS } else { 1 };
                    let Some(decoder) = Decoder::open(opened.codec.name(), &opened.config, threads) else {
                        log!("failed: the decoder did not take the codec data of {app}");
                        error(socket, "com.rougeos.Media.Failed", json!({}));
                        return None;
                    };
                    return reply(socket, json!({"parameters": {"version": version}})).then_some((opened.codec, decoder));
                }
                Err(Some(refused)) => {
                    refuse(socket, refused, app);
                    return None;
                }
                Err(None) => {
                    error(socket, "org.varlink.service.InvalidParameter", json!({"parameter": "parameters"}));
                    return None;
                }
            },
            "com.rougeos.Media.Formats" | "com.rougeos.Media.Open" => {
                error(socket, "org.varlink.service.InvalidParameter", json!({"parameter": "upgrade"}));
                return None;
            }
            // The caller's own words are never sent back.
            _ => {
                error(socket, "org.varlink.service.MethodNotFound", json!({}));
                return None;
            }
        }
    }
    None
}

fn refuse(socket: &mut UnixStream, refused: Refused, app: &str) {
    match refused {
        Refused::Unsupported(reason) => {
            log!("unsupported: {} for {app}", reason.name());
            error(socket, "com.rougeos.Media.Unsupported", json!({"reason": reason.name()}));
        }
        Refused::Busy => busy(socket, app),
    }
}

/// Also said before any call is read.
pub fn busy(socket: &mut UnixStream, app: &str) {
    log!("busy: the share of {app} is used up");
    error(socket, "com.rougeos.Media.Busy", json!({}));
}

/// Err(None): not the method's parameters.
fn open(parameters: Option<Value>) -> Result<(u32, Opened), Option<Refused>> {
    let p: OpenParameters = parameters.filter(Value::is_object).and_then(|v| serde_json::from_value(v).ok()).ok_or(None)?;
    let no = |reason| Some(Refused::Unsupported(reason));
    if p.version < 1 {
        return Err(no(Reason::Version));
    }
    let codec = match p.codec.as_str() {
        "h264" => Codec::H264,
        "hevc" => Codec::Hevc,
        "aac" => Codec::Aac,
        _ => return Err(no(Reason::Codec)),
    };
    let config = base64(&p.config, CONFIG_MAX).ok_or(None)?;
    // What the container says. What the stream says is judged as it comes.
    let (long, short) = (p.width.max(p.height), p.width.min(p.height));
    if short < 0 || long > i64::from(SIDE_LONG) || short > i64::from(SIDE_SHORT) {
        return Err(no(Reason::Size));
    }
    let version = u32::try_from(p.version).unwrap_or(VERSION).min(VERSION);
    Ok((version, Opened { codec, config }))
}

/// Standard base64 with its padding, at most `max` bytes out.
pub fn base64(text: &str, max: usize) -> Option<Vec<u8>> {
    let text = text.as_bytes();
    if !text.len().is_multiple_of(4) || text.len() / 4 * 3 > max + 2 {
        return None;
    }
    let pad = text.iter().rev().take_while(|&&c| c == b'=').count();
    if pad > 2 {
        return None;
    }
    let (mut out, mut bits, mut count) = (Vec::with_capacity(text.len() / 4 * 3), 0u32, 0);
    for &c in &text[..text.len() - pad] {
        let value = match c {
            b'A'..=b'Z' => c - b'A',
            b'a'..=b'z' => c - b'a' + 26,
            b'0'..=b'9' => c - b'0' + 52,
            b'+' => 62,
            b'/' => 63,
            _ => return None,
        };
        bits = (bits << 6 | u32::from(value)) & 0x00ff_ffff;
        count += 6;
        if count >= 8 {
            count -= 8;
            out.push((bits >> count) as u8);
        }
    }
    (out.len() <= max).then_some(out)
}
