// SPDX-License-Identifier: GPL-3.0-only
//! Varlink framing with bounded `SCM_RIGHTS` descriptor passing, strict
//! request parsing, and audio file descriptor validation.

use crate::json::{self, JsonValue};
use std::io;
use std::os::fd::{AsRawFd, BorrowedFd, FromRawFd, OwnedFd, RawFd};
use std::os::unix::net::UnixStream;
use std::time::{Duration, Instant};

pub const INTERFACE: &str = "com.rougeos.Dictation";
pub const MESSAGE_MAX: usize = 4096;
pub const REQUIRED_SAMPLE_RATE: u32 = 16_000;
pub const MAX_SAMPLE_COUNT: u32 = 960_000;
pub const MAX_AUDIO_BYTES: usize = (MAX_SAMPLE_COUNT as usize) * 2;
pub const MIN_SAMPLE_COUNT: u32 = 320;
const MAX_RECV_FDS: usize = 8;
pub const MAX_FRAME_FDS: usize = 1;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Request {
    GetStatus,
    Transcribe {
        model_id: String,
        language: String,
        sample_rate: u32,
        sample_count: u32,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RequestError {
    BadRequest,
    MethodNotFound(String),
    InvalidParameter(&'static str),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FrameError {
    TooLong,
    TooManyFds,
    Truncated,
    Timeout,
    Closed,
    ControlTruncated,
    Io(io::ErrorKind),
}

pub fn is_valid_model_id(id: &str) -> bool {
    if id.is_empty() || id.len() > 64 {
        return false;
    }
    if id == "." || id == ".." || id.starts_with('.') {
        return false;
    }
    id.bytes()
        .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || matches!(b, b'.' | b'_' | b'-'))
}

pub fn is_valid_language(lang: &str) -> bool {
    if lang.is_empty() || lang.len() > 16 {
        return false;
    }
    lang.bytes()
        .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-'))
}

/// Parse and strictly validate one Varlink JSON request body (without NUL).
pub fn parse_request(raw: &[u8]) -> Result<Request, RequestError> {
    let text = std::str::from_utf8(raw).map_err(|_| RequestError::BadRequest)?;
    let root = json::parse(text).map_err(|_| RequestError::BadRequest)?;
    root.require_known_fields(
        &["method", "parameters", "more", "oneway", "upgrade"],
        "request",
    )
    .map_err(|_| RequestError::BadRequest)?;
    for flag in ["more", "oneway", "upgrade"] {
        if let Some(val) = root.get_opt(flag).map_err(|_| RequestError::BadRequest)? {
            if val.as_bool().map_err(|_| RequestError::BadRequest)? {
                return Err(RequestError::BadRequest);
            }
        }
    }
    let method = root.get_str("method").map_err(|_| RequestError::BadRequest)?;
    let params = match root.get_opt("parameters").map_err(|_| RequestError::BadRequest)? {
        Some(v) => {
            v.as_object().map_err(|_| RequestError::BadRequest)?;
            Some(v)
        }
        None => None,
    };

    match method {
        "com.rougeos.Dictation.GetStatus" => {
            if let Some(p) = params {
                p.require_known_fields(&[], "GetStatus")
                    .map_err(|_| RequestError::InvalidParameter("unknown_parameter"))?;
            }
            Ok(Request::GetStatus)
        }
        "com.rougeos.Dictation.Transcribe" => {
            let p = params.ok_or(RequestError::InvalidParameter("missing_parameters"))?;
            p.require_known_fields(
                &["model_id", "language", "sample_rate", "sample_count"],
                "Transcribe",
            )
            .map_err(|_| RequestError::InvalidParameter("unknown_parameter"))?;

            let model_id = p
                .get_str("model_id")
                .map_err(|_| RequestError::InvalidParameter("model_id"))?;
            if !is_valid_model_id(model_id) {
                return Err(RequestError::InvalidParameter("model_id"));
            }

            let language = p
                .get_str("language")
                .map_err(|_| RequestError::InvalidParameter("language"))?;
            if !is_valid_language(language) {
                return Err(RequestError::InvalidParameter("language"));
            }

            let sample_rate = p
                .get_u32("sample_rate")
                .map_err(|_| RequestError::InvalidParameter("sample_rate"))?;
            if sample_rate != REQUIRED_SAMPLE_RATE {
                return Err(RequestError::InvalidParameter("sample_rate"));
            }

            let sample_count = p
                .get_u32("sample_count")
                .map_err(|_| RequestError::InvalidParameter("sample_count"))?;
            if !(MIN_SAMPLE_COUNT..=MAX_SAMPLE_COUNT).contains(&sample_count) {
                return Err(RequestError::InvalidParameter("sample_count"));
            }

            Ok(Request::Transcribe {
                model_id: model_id.to_string(),
                language: language.to_string(),
                sample_rate,
                sample_count,
            })
        }
        _ => Err(RequestError::MethodNotFound(method.to_string())),
    }
}

pub fn method_not_found_reply(method: &str) -> String {
    format!(
        "{{\"error\":\"org.varlink.service.MethodNotFound\",\"parameters\":{{\"method\":{}}}}}",
        json::encode_string(method)
    )
}

pub fn error_reply(name: &str, code: Option<&str>) -> String {
    let qualified = if name.contains('.') {
        name.to_string()
    } else {
        format!("{INTERFACE}.{name}")
    };
    match code {
        Some(c) => format!(
            "{{\"error\":{},\"parameters\":{{\"code\":{}}}}}",
            json::encode_string(&qualified),
            json::encode_string(c)
        ),
        None => format!(
            "{{\"error\":{},\"parameters\":{{}}}}",
            json::encode_string(&qualified)
        ),
    }
}

/// Build the NUL-terminated Varlink `NotAllowed` refusal frame passed to
/// `rouge_peer::serve`.
pub fn refusal_frame() -> Vec<u8> {
    let mut bytes = error_reply("NotAllowed", None).into_bytes();
    bytes.push(0);
    bytes
}

/// A model that `GetStatus` lists: one that can be called now.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CallableModel {
    pub id: String,
    pub languages: Vec<String>,
    /// The longest recording that `Transcribe` takes for it.
    pub longest_samples: u32,
}

pub fn status_reply(available: bool, accelerator: &str, models: &[CallableModel]) -> String {
    let models: Vec<String> = models
        .iter()
        .map(|m| {
            format!(
                "{{\"id\":{},\"languages\":{},\"longest_samples\":{}}}",
                json::encode_string(&m.id),
                json::encode_string_array(&m.languages),
                m.longest_samples
            )
        })
        .collect();
    format!(
        "{{\"parameters\":{{\"available\":{},\"accelerator\":{},\"models\":[{}]}}}}",
        if available { "true" } else { "false" },
        json::encode_string(accelerator),
        models.join(",")
    )
}

pub fn transcribe_reply(transcript: &str, language: &str, duration_ms: u64) -> String {
    format!(
        "{{\"parameters\":{{\"transcript\":{},\"language\":{},\"duration_ms\":{}}}}}",
        json::encode_string(transcript),
        json::encode_string(language),
        duration_ms
    )
}

/// Validate that `fd` is readable (never `O_WRONLY`/`O_PATH`), is a regular
/// file or FIFO, and (if regular) matches `expected_bytes <= MAX_AUDIO_BYTES`.
pub fn validate_audio_fd(fd: BorrowedFd<'_>, expected_bytes: usize) -> Result<(), &'static str> {
    if expected_bytes == 0 || expected_bytes > MAX_AUDIO_BYTES {
        return Err("sample_count");
    }
    // Reject write-only or O_PATH descriptors before attempting any read.
    // SAFETY: fcntl(F_GETFL) on a valid borrowed descriptor.
    let fl = unsafe { libc::fcntl(fd.as_raw_fd(), libc::F_GETFL) };
    if fl < 0 {
        return Err("audio_fd_mode");
    }
    let accmode = fl & libc::O_ACCMODE;
    if accmode != libc::O_RDONLY && accmode != libc::O_RDWR {
        return Err("audio_fd_mode");
    }
    #[cfg(target_os = "linux")]
    if (fl & libc::O_PATH) != 0 {
        return Err("audio_fd_mode");
    }

    // SAFETY: zero-initialized stat buffer populated by POSIX fstat.
    let mut st: libc::stat = unsafe { std::mem::zeroed() };
    let rc = unsafe { libc::fstat(fd.as_raw_fd(), &mut st) };
    if rc != 0 {
        return Err("audio_fd_stat");
    }
    let kind = st.st_mode & libc::S_IFMT;
    if kind == libc::S_IFREG {
        if st.st_size <= 0 {
            return Err("audio_empty");
        }
        let sz = usize::try_from(st.st_size).map_err(|_| "audio_oversized")?;
        if sz > MAX_AUDIO_BYTES || sz > expected_bytes {
            return Err("audio_oversized");
        }
        if sz < expected_bytes {
            return Err("audio_truncated");
        }
        Ok(())
    } else if kind == libc::S_IFIFO {
        Ok(())
    } else {
        Err("audio_fd_type")
    }
}

/// Strictly read exactly `expected_bytes` from an already-validated regular file
/// or FIFO descriptor.
///
/// - For `S_IFREG`: reads via `pread()` from offset 0 (immune to shared caller
///   file offsets / concurrent `lseek()`) and checks EOF at `expected_bytes`.
/// - For `S_IFIFO`: sets `O_NONBLOCK`, reads under `poll()` until exactly
///   `expected_bytes` arrive, then performs ONE non-blocking 1-byte check for
///   already-buffered trailing data without stalling if the writer keeps its
///   write end open while awaiting the Varlink reply.
pub fn read_exact_audio_fd(
    fd: BorrowedFd<'_>,
    expected_bytes: usize,
    timeout: Duration,
) -> Result<Vec<u8>, &'static str> {
    validate_audio_fd(fd, expected_bytes)?;

    let mut st: libc::stat = unsafe { std::mem::zeroed() };
    if unsafe { libc::fstat(fd.as_raw_fd(), &mut st) } != 0 {
        return Err("audio_fd_stat");
    }
    let kind = st.st_mode & libc::S_IFMT;

    if kind == libc::S_IFREG {
        let mut buf = vec![0u8; expected_bytes];
        let mut off = 0usize;
        while off < expected_bytes {
            // SAFETY: buf[off..] is valid writable memory; pread does not use/modify offset.
            let n = unsafe {
                libc::pread(
                    fd.as_raw_fd(),
                    buf[off..].as_mut_ptr().cast(),
                    expected_bytes - off,
                    off as libc::off_t,
                )
            };
            if n < 0 {
                if io::Error::last_os_error().kind() == io::ErrorKind::Interrupted {
                    continue;
                }
                return Err("audio_read");
            }
            if n == 0 {
                return Err("audio_truncated");
            }
            off += n as usize;
        }
        // Verify no extra bytes were appended past expected_bytes.
        let mut extra = [0u8; 1];
        loop {
            let n = unsafe {
                libc::pread(
                    fd.as_raw_fd(),
                    extra.as_mut_ptr().cast(),
                    1,
                    expected_bytes as libc::off_t,
                )
            };
            if n < 0 {
                if io::Error::last_os_error().kind() == io::ErrorKind::Interrupted {
                    continue;
                }
                return Err("audio_read");
            }
            if n > 0 {
                return Err("audio_oversized");
            }
            break;
        }
        return Ok(buf);
    }

    // S_IFIFO: ensure O_NONBLOCK so read() can never block indefinitely if a
    // second reader races with poll(POLLIN).
    let fl = unsafe { libc::fcntl(fd.as_raw_fd(), libc::F_GETFL) };
    if fl < 0 || unsafe { libc::fcntl(fd.as_raw_fd(), libc::F_SETFL, fl | libc::O_NONBLOCK) } != 0 {
        return Err("audio_read");
    }

    let deadline = Instant::now() + timeout;
    let mut buf = Vec::with_capacity(expected_bytes.min(MAX_AUDIO_BYTES));
    let mut chunk = [0u8; 16_384];

    while buf.len() < expected_bytes {
        let Some(left) = deadline.checked_duration_since(Instant::now()) else {
            return Err("audio_timeout");
        };
        let ms = left.as_millis().clamp(1, libc::c_int::MAX as u128) as libc::c_int;
        let mut pfd = libc::pollfd {
            fd: fd.as_raw_fd(),
            events: libc::POLLIN,
            revents: 0,
        };
        // SAFETY: one valid pollfd.
        let pr = unsafe { libc::poll(&mut pfd, 1, ms) };
        if pr < 0 {
            if io::Error::last_os_error().kind() == io::ErrorKind::Interrupted {
                continue;
            }
            return Err("audio_read");
        }
        if pr == 0 {
            continue;
        }
        let want = (expected_bytes - buf.len()).min(chunk.len());
        // SAFETY: chunk[..want] is valid writable memory; fd is O_NONBLOCK.
        let n = unsafe { libc::read(fd.as_raw_fd(), chunk.as_mut_ptr().cast(), want) };
        if n < 0 {
            let err = io::Error::last_os_error();
            if matches!(err.kind(), io::ErrorKind::Interrupted | io::ErrorKind::WouldBlock) {
                continue;
            }
            return Err("audio_read");
        }
        if n == 0 {
            return Err("audio_truncated");
        }
        buf.extend_from_slice(&chunk[..n as usize]);
    }

    // One non-blocking 1-byte probe: reject immediately-buffered trailing data
    // without stalling if the writer keeps its end open waiting for the reply.
    // Only EOF (0) and EAGAIN/EWOULDBLOCK indicate no extra buffered byte; any
    // other read error fails closed as `audio_read`.
    let mut extra = [0u8; 1];
    loop {
        let n = unsafe { libc::read(fd.as_raw_fd(), extra.as_mut_ptr().cast(), 1) };
        if n > 0 {
            return Err("audio_oversized");
        }
        if n == 0 {
            break;
        }
        let kind = io::Error::last_os_error().kind();
        if kind == io::ErrorKind::Interrupted {
            continue;
        }
        if kind == io::ErrorKind::WouldBlock {
            break;
        }
        return Err("audio_read");
    }

    Ok(buf)
}

fn set_cloexec(fd: RawFd) -> io::Result<()> {
    // SAFETY: fcntl on an owned descriptor.
    let flags = unsafe { libc::fcntl(fd, libc::F_GETFD) };
    if flags < 0 {
        return Err(io::Error::last_os_error());
    }
    if unsafe { libc::fcntl(fd, libc::F_SETFD, flags | libc::FD_CLOEXEC) } != 0 {
        return Err(io::Error::last_os_error());
    }
    Ok(())
}

/// Read one NUL-terminated Varlink frame together with any `SCM_RIGHTS` file
/// descriptors, bounded in both total size and total wall-clock time.
pub fn read_varlink_with_fds(
    stream: &UnixStream,
    max_bytes: usize,
    timeout: Duration,
) -> Result<(Vec<u8>, Vec<OwnedFd>), FrameError> {
    let deadline = Instant::now() + timeout;
    let fd = stream.as_raw_fd();
    let mut msg = Vec::new();
    let mut fds: Vec<OwnedFd> = Vec::new();
    let mut data_buf = [0u8; 4096];

    // Space for up to MAX_RECV_FDS descriptors in ancillary control data.
    let cmsg_space = unsafe {
        libc::CMSG_SPACE((std::mem::size_of::<libc::c_int>() * MAX_RECV_FDS) as u32)
    } as usize;
    let mut ctrl_buf = vec![0u64; cmsg_space.div_ceil(8)];

    #[cfg(target_os = "linux")]
    let recv_flags = libc::MSG_DONTWAIT | libc::MSG_CMSG_CLOEXEC;
    #[cfg(not(target_os = "linux"))]
    let recv_flags = libc::MSG_DONTWAIT;

    loop {
        let Some(left) = deadline.checked_duration_since(Instant::now()) else {
            return Err(FrameError::Timeout);
        };
        let ms = left.as_millis().clamp(1, libc::c_int::MAX as u128) as libc::c_int;
        let mut pfd = libc::pollfd {
            fd,
            events: libc::POLLIN,
            revents: 0,
        };
        // SAFETY: one valid pollfd.
        let pr = unsafe { libc::poll(&mut pfd, 1, ms) };
        if pr < 0 {
            let err = io::Error::last_os_error();
            if err.kind() == io::ErrorKind::Interrupted {
                continue;
            }
            return Err(FrameError::Io(err.kind()));
        }
        if pr == 0 {
            continue;
        }

        let room = max_bytes
            .saturating_add(1)
            .saturating_sub(msg.len())
            .min(data_buf.len());
        let mut iov = libc::iovec {
            iov_base: data_buf.as_mut_ptr().cast(),
            iov_len: room,
        };
        ctrl_buf.fill(0);
        // SAFETY: zero-initialized msghdr populated with valid local buffers.
        let mut hdr: libc::msghdr = unsafe { std::mem::zeroed() };
        hdr.msg_iov = &mut iov;
        hdr.msg_iovlen = 1;
        hdr.msg_control = ctrl_buf.as_mut_ptr().cast();
        hdr.msg_controllen = cmsg_space as _;

        // SAFETY: recvmsg writes into data_buf and ctrl_buf which live for the call.
        let n = unsafe { libc::recvmsg(fd, &mut hdr, recv_flags) };
        if n < 0 {
            let err = io::Error::last_os_error();
            if matches!(err.kind(), io::ErrorKind::Interrupted | io::ErrorKind::WouldBlock) {
                continue;
            }
            return Err(FrameError::Io(err.kind()));
        }

        // Collect every received FD into OwnedFd immediately so none can leak,
        // and enforce a strict total FD cap across the entire Varlink frame.
        let mut too_many_fds = false;
        let mut cmsg = unsafe { libc::CMSG_FIRSTHDR(&hdr) };
        while !cmsg.is_null() {
            let (level, ty, len) = unsafe { ((*cmsg).cmsg_level, (*cmsg).cmsg_type, (*cmsg).cmsg_len) };
            if level == libc::SOL_SOCKET && ty == libc::SCM_RIGHTS {
                let hdr_len = unsafe { libc::CMSG_LEN(0) } as usize;
                let data_len = (len as usize).saturating_sub(hdr_len);
                let count = data_len / std::mem::size_of::<libc::c_int>();
                let ptr = unsafe { libc::CMSG_DATA(cmsg) };
                for i in 0..count {
                    // SAFETY: within CMSG_DATA payload bounds.
                    let raw = unsafe {
                        ptr.add(i * std::mem::size_of::<libc::c_int>())
                            .cast::<libc::c_int>()
                            .read_unaligned()
                    };
                    if raw >= 0 {
                        // SAFETY: newly received descriptor owned by this process.
                        let owned = unsafe { OwnedFd::from_raw_fd(raw) };
                        let _ = set_cloexec(owned.as_raw_fd());
                        if fds.len() < MAX_FRAME_FDS && !too_many_fds {
                            fds.push(owned);
                        } else {
                            // Drop excess descriptor immediately to prevent FD exhaustion.
                            drop(owned);
                            too_many_fds = true;
                        }
                    }
                }
            }
            cmsg = unsafe { libc::CMSG_NXTHDR(&hdr, cmsg) };
        }

        if too_many_fds {
            fds.clear();
            return Err(FrameError::TooManyFds);
        }

        if (hdr.msg_flags & libc::MSG_CTRUNC) != 0 {
            fds.clear();
            return Err(FrameError::ControlTruncated);
        }

        if n == 0 {
            if msg.is_empty() {
                return Err(FrameError::Closed);
            }
            return Err(FrameError::Truncated);
        }
        let got = n as usize;
        if let Some(nul) = data_buf[..got].iter().position(|&b| b == 0) {
            msg.extend_from_slice(&data_buf[..nul]);
            if msg.len() > max_bytes {
                return Err(FrameError::TooLong);
            }
            return Ok((msg, fds));
        }
        msg.extend_from_slice(&data_buf[..got]);
        if msg.len() > max_bytes {
            return Err(FrameError::TooLong);
        }
    }
}

/// Write one NUL-terminated Varlink frame within a single total deadline.
pub fn write_varlink(stream: &UnixStream, body: &[u8], timeout: Duration) -> io::Result<()> {
    let deadline = Instant::now() + timeout;
    let mut buf = Vec::with_capacity(body.len() + 1);
    buf.extend_from_slice(body);
    buf.push(0);

    let fd = stream.as_raw_fd();
    #[cfg(target_os = "linux")]
    let send_flags = libc::MSG_DONTWAIT | libc::MSG_NOSIGNAL;
    #[cfg(not(target_os = "linux"))]
    let send_flags = libc::MSG_DONTWAIT;

    let mut sent = 0usize;
    while sent < buf.len() {
        let Some(left) = deadline.checked_duration_since(Instant::now()) else {
            return Err(io::Error::from(io::ErrorKind::TimedOut));
        };
        let ms = left.as_millis().clamp(1, libc::c_int::MAX as u128) as libc::c_int;
        let mut pfd = libc::pollfd {
            fd,
            events: libc::POLLOUT,
            revents: 0,
        };
        // SAFETY: one valid pollfd.
        let pr = unsafe { libc::poll(&mut pfd, 1, ms) };
        if pr < 0 {
            let err = io::Error::last_os_error();
            if err.kind() == io::ErrorKind::Interrupted {
                continue;
            }
            return Err(err);
        }
        if pr == 0 {
            continue;
        }
        if Instant::now() >= deadline {
            return Err(io::Error::from(io::ErrorKind::TimedOut));
        }
        // SAFETY: sends slice of our owned buffer without blocking.
        let n = unsafe {
            libc::send(
                fd,
                buf[sent..].as_ptr().cast(),
                buf.len() - sent,
                send_flags,
            )
        };
        if n < 0 {
            let err = io::Error::last_os_error();
            if matches!(err.kind(), io::ErrorKind::Interrupted | io::ErrorKind::WouldBlock) {
                continue;
            }
            return Err(err);
        }
        sent += n as usize;
    }
    Ok(())
}

/// Send a NUL-terminated Varlink frame with zero or more `SCM_RIGHTS` FDs.
pub fn send_varlink_with_fds(
    stream: &UnixStream,
    body: &[u8],
    fds: &[BorrowedFd<'_>],
) -> io::Result<()> {
    let mut buf = Vec::with_capacity(body.len() + 1);
    buf.extend_from_slice(body);
    buf.push(0);

    let mut iov = libc::iovec {
        iov_base: buf.as_ptr() as *mut libc::c_void,
        iov_len: buf.len(),
    };
    // SAFETY: zero-initialized msghdr.
    let mut hdr: libc::msghdr = unsafe { std::mem::zeroed() };
    hdr.msg_iov = &mut iov;
    hdr.msg_iovlen = 1;

    let mut ctrl_buf: Vec<u64> = Vec::new();
    if !fds.is_empty() {
        let fd_bytes = (fds.len() * std::mem::size_of::<libc::c_int>()) as u32;
        let space = unsafe { libc::CMSG_SPACE(fd_bytes) } as usize;
        ctrl_buf.resize(space.div_ceil(8), 0);
        hdr.msg_control = ctrl_buf.as_mut_ptr().cast();
        hdr.msg_controllen = space as _;
        unsafe {
            let cmsg = libc::CMSG_FIRSTHDR(&hdr);
            (*cmsg).cmsg_level = libc::SOL_SOCKET;
            (*cmsg).cmsg_type = libc::SCM_RIGHTS;
            (*cmsg).cmsg_len = libc::CMSG_LEN(fd_bytes) as _;
            let data = libc::CMSG_DATA(cmsg);
            for (i, fd) in fds.iter().enumerate() {
                data.add(i * std::mem::size_of::<libc::c_int>())
                    .cast::<libc::c_int>()
                    .write_unaligned(fd.as_raw_fd());
            }
        }
    }

    #[cfg(target_os = "linux")]
    let flags = libc::MSG_NOSIGNAL;
    #[cfg(not(target_os = "linux"))]
    let flags = 0;

    loop {
        // SAFETY: buffers remain live across sendmsg.
        let n = unsafe { libc::sendmsg(stream.as_raw_fd(), &hdr, flags) };
        if n < 0 {
            let err = io::Error::last_os_error();
            if err.kind() == io::ErrorKind::Interrupted {
                continue;
            }
            return Err(err);
        }
        let sent = n as usize;
        if sent < buf.len() {
            return write_varlink(stream, &buf[sent..buf.len() - 1], Duration::from_secs(5));
        }
        return Ok(());
    }
}

/// Non-blocking check for whether the peer has closed its read side / exited.
///
/// Only `POLLHUP | POLLERR | POLLNVAL` indicates true peer departure; a client
/// calling `shutdown(SHUT_WR)` while still waiting for the Varlink reply only
/// asserts `POLLIN`/`POLLRDHUP` and must NOT be treated as a disconnect.
pub fn peer_has_left(stream: &UnixStream) -> bool {
    #[cfg(target_os = "linux")]
    let events = 0;
    // On macOS/BSD, poll() only reports POLLHUP on a closed Unix socket when
    // POLLOUT is polled (0 ms non-blocking check; SHUT_WR leaves POLLOUT clean).
    #[cfg(not(target_os = "linux"))]
    let events = libc::POLLOUT;

    let mut pfd = libc::pollfd {
        fd: stream.as_raw_fd(),
        events,
        revents: 0,
    };
    // SAFETY: one valid pollfd, 0 ms timeout.
    let r = unsafe { libc::poll(&mut pfd, 1, 0) };
    if r <= 0 {
        return false;
    }
    (pfd.revents & (libc::POLLHUP | libc::POLLERR | libc::POLLNVAL)) != 0
}

/// Extract fields from a parsed JSON reply object in tests.
pub fn parse_json_object(raw: &[u8]) -> Result<JsonValue, String> {
    let text = std::str::from_utf8(raw).map_err(|_| "invalid UTF-8".to_string())?;
    json::parse(text).map_err(|e| e.to_string())
}
