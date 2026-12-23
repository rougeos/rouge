// SPDX-License-Identifier: MIT
//! Pure-Rust D-Bus v1 binary wire protocol engine, SASL `EXTERNAL` handshake,
//! and UNIX domain socket (path + Linux abstract) framing.
//!
//! Zero external crate dependencies — strictly `std`.

use std::fmt;
use std::io::{self, Read, Write};
use std::os::unix::io::OwnedFd;
#[cfg(any(test, feature = "mock"))]
use std::os::unix::net::UnixListener;
use std::os::unix::net::UnixStream;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

/// D-Bus protocol major version.
pub const DBUS_PROTOCOL_VERSION: u8 = 1;

/// Maximum D-Bus header fields byte length accepted (64 KiB).
pub const MAX_HEADER_FIELDS_BYTES: usize = 64 * 1024;

/// Maximum D-Bus message size accepted by the service (1 MiB).
pub const MAX_MESSAGE_BYTES: usize = 1024 * 1024;

/// Maximum container nesting depth allowed during marshaling/unmarshaling.
pub const MAX_NESTING_DEPTH: usize = 32;

/// Maximum number of elements allowed in a single D-Bus array.
pub const MAX_ARRAY_ITEMS: usize = 4096;

/// Maximum total decoded `DbusValue` nodes across an entire message (prevents heap amplification).
pub const MAX_DECODED_VALUES: usize = 512;

/// Maximum number of UNIX file descriptors accepted in a single D-Bus message.
pub const MAX_UNIX_FDS: usize = 16;

/// Maximum number of out-of-band signals buffered while awaiting a reply on client calls.
pub const MAX_BUFFERED_SIGNALS: usize = 256;

/// Maximum number of non-matching messages discarded during a single control-bus call.
pub const MAX_CONTROL_SKIP: usize = 1024;

/// Default Linux system bus socket path.
pub const DEFAULT_SYSTEM_BUS_PATH: &str = "/run/dbus/system_bus_socket";

/// Well-known D-Bus daemon constants.
pub const DBUS_SERVICE_DBUS: &str = "org.freedesktop.DBus";
pub const DBUS_PATH_DBUS: &str = "/org/freedesktop/DBus";
pub const DBUS_INTERFACE_DBUS: &str = "org.freedesktop.DBus";
pub const DBUS_INTERFACE_INTROSPECTABLE: &str = "org.freedesktop.DBus.Introspectable";
pub const DBUS_INTERFACE_PROPERTIES: &str = "org.freedesktop.DBus.Properties";
pub const DBUS_INTERFACE_PEER: &str = "org.freedesktop.DBus.Peer";

/// `RequestName` flags & reply codes.
pub const DBUS_NAME_FLAG_ALLOW_REPLACEMENT: u32 = 0x1;
pub const DBUS_NAME_FLAG_REPLACE_EXISTING: u32 = 0x2;
pub const DBUS_NAME_FLAG_DO_NOT_QUEUE: u32 = 0x4;

pub const DBUS_REQUEST_NAME_REPLY_PRIMARY_OWNER: u32 = 1;
pub const DBUS_REQUEST_NAME_REPLY_IN_QUEUE: u32 = 2;
pub const DBUS_REQUEST_NAME_REPLY_EXISTS: u32 = 3;
pub const DBUS_REQUEST_NAME_REPLY_ALREADY_OWNER: u32 = 4;

/// Message flags.
pub const FLAG_NO_REPLY_EXPECTED: u8 = 0x01;
pub const FLAG_NO_AUTO_START: u8 = 0x02;
pub const FLAG_ALLOW_INTERACTIVE_AUTHORIZATION: u8 = 0x04;

/// Header field codes (D-Bus Specification).
pub const HDR_PATH: u8 = 1;
pub const HDR_INTERFACE: u8 = 2;
pub const HDR_MEMBER: u8 = 3;
pub const HDR_ERROR_NAME: u8 = 4;
pub const HDR_REPLY_SERIAL: u8 = 5;
pub const HDR_DESTINATION: u8 = 6;
pub const HDR_SENDER: u8 = 7;
pub const HDR_SIGNATURE: u8 = 8;
pub const HDR_UNIX_FDS: u8 = 9;

#[derive(Debug)]
pub enum DbusError {
    Io(io::Error),
    Framing(String),
    MessageTooLarge {
        serial: Option<u32>,
        sender: Option<String>,
        flags: u8,
        total_bytes: usize,
    },
    Protocol(String),
    Auth(String),
    InvalidSignature(String),
    InvalidObjectPath(String),
    RemoteError { name: String, message: String },
}

impl fmt::Display for DbusError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            DbusError::Io(e) => write!(f, "D-Bus I/O error: {e}"),
            DbusError::Framing(s) => write!(f, "D-Bus framing error: {s}"),
            DbusError::MessageTooLarge { total_bytes, .. } => {
                write!(f, "D-Bus message exceeds size limit ({total_bytes} bytes)")
            }
            DbusError::Protocol(s) => write!(f, "D-Bus protocol error: {s}"),
            DbusError::Auth(s) => write!(f, "D-Bus SASL auth error: {s}"),
            DbusError::InvalidSignature(s) => write!(f, "invalid D-Bus signature: {s}"),
            DbusError::InvalidObjectPath(s) => write!(f, "invalid D-Bus object path: {s}"),
            DbusError::RemoteError { name, message } => {
                write!(f, "D-Bus remote error {name}: {message}")
            }
        }
    }
}

impl std::error::Error for DbusError {}

impl From<io::Error> for DbusError {
    fn from(e: io::Error) -> Self {
        DbusError::Io(e)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum MessageType {
    MethodCall = 1,
    MethodReturn = 2,
    Error = 3,
    Signal = 4,
}

impl MessageType {
    pub fn from_byte(b: u8) -> Result<Self, DbusError> {
        match b {
            1 => Ok(MessageType::MethodCall),
            2 => Ok(MessageType::MethodReturn),
            3 => Ok(MessageType::Error),
            4 => Ok(MessageType::Signal),
            _ => Err(DbusError::Protocol(format!("invalid message type: {b}"))),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Endian {
    Little,
    Big,
}

impl Endian {
    pub fn from_byte(b: u8) -> Result<Self, DbusError> {
        match b {
            b'l' => Ok(Endian::Little),
            b'B' => Ok(Endian::Big),
            _ => Err(DbusError::Protocol(format!(
                "invalid endianness byte: 0x{b:02x}"
            ))),
        }
    }
}

/// D-Bus dynamically-typed value supporting all wire types used by
/// `io.rouge.Biometrics` and standard `org.freedesktop.DBus.*` interfaces.
#[derive(Clone, Debug, PartialEq)]
pub enum DbusValue {
    Byte(u8),
    Boolean(bool),
    Int16(i16),
    Uint16(u16),
    Int32(i32),
    Uint32(u32),
    Int64(i64),
    Uint64(u64),
    Double(f64),
    String(String),
    ObjectPath(String),
    Signature(String),
    UnixFd(u32),
    ByteArray(Vec<u8>),
    Array {
        elem_sig: String,
        items: Vec<DbusValue>,
    },
    Struct(Vec<DbusValue>),
    DictEntry(Box<DbusValue>, Box<DbusValue>),
    Variant(Box<DbusValue>),
}

impl DbusValue {
    /// Returns the exact D-Bus type signature of this value.
    pub fn signature(&self) -> String {
        match self {
            DbusValue::Byte(_) => "y".to_string(),
            DbusValue::Boolean(_) => "b".to_string(),
            DbusValue::Int16(_) => "n".to_string(),
            DbusValue::Uint16(_) => "q".to_string(),
            DbusValue::Int32(_) => "i".to_string(),
            DbusValue::Uint32(_) => "u".to_string(),
            DbusValue::Int64(_) => "x".to_string(),
            DbusValue::Uint64(_) => "t".to_string(),
            DbusValue::Double(_) => "d".to_string(),
            DbusValue::String(_) => "s".to_string(),
            DbusValue::ObjectPath(_) => "o".to_string(),
            DbusValue::Signature(_) => "g".to_string(),
            DbusValue::UnixFd(_) => "h".to_string(),
            DbusValue::ByteArray(_) => "ay".to_string(),
            DbusValue::Array { elem_sig, .. } => format!("a{elem_sig}"),
            DbusValue::Struct(fields) => {
                let mut s = String::from("(");
                for f in fields {
                    s.push_str(&f.signature());
                }
                s.push(')');
                s
            }
            DbusValue::DictEntry(k, v) => format!("{{{}{}}}", k.signature(), v.signature()),
            DbusValue::Variant(_) => "v".to_string(),
        }
    }

    pub fn as_str(&self) -> Option<&str> {
        match self {
            DbusValue::String(s) | DbusValue::ObjectPath(s) | DbusValue::Signature(s) => Some(s),
            _ => None,
        }
    }

    pub fn as_u32(&self) -> Option<u32> {
        match self {
            DbusValue::Uint32(v) => Some(*v),
            _ => None,
        }
    }

    pub fn as_unix_fd(&self) -> Option<u32> {
        match self {
            DbusValue::UnixFd(idx) => Some(*idx),
            _ => None,
        }
    }

    pub fn as_bool(&self) -> Option<bool> {
        match self {
            DbusValue::Boolean(v) => Some(*v),
            _ => None,
        }
    }

    pub fn as_array(&self) -> Option<&[DbusValue]> {
        match self {
            DbusValue::Array { items, .. } => Some(items),
            _ => None,
        }
    }

    pub fn as_bytes(&self) -> Option<&[u8]> {
        match self {
            DbusValue::ByteArray(bytes) => Some(bytes),
            _ => None,
        }
    }

    pub fn as_struct(&self) -> Option<&[DbusValue]> {
        match self {
            DbusValue::Struct(fields) => Some(fields),
            _ => None,
        }
    }

    pub fn into_variant_inner(self) -> Option<DbusValue> {
        match self {
            DbusValue::Variant(v) => Some(*v),
            _ => None,
        }
    }

    pub fn dict_sv(entries: Vec<(String, DbusValue)>) -> DbusValue {
        DbusValue::Array {
            elem_sig: "{sv}".to_string(),
            items: entries
                .into_iter()
                .map(|(k, v)| {
                    DbusValue::DictEntry(
                        Box::new(DbusValue::String(k)),
                        Box::new(DbusValue::Variant(Box::new(v))),
                    )
                })
                .collect(),
        }
    }
}

/// Parsed D-Bus message header fields, inspected before decoding any body bytes.
#[derive(Clone, Debug)]
pub struct ParsedHeader {
    pub msg_type: MessageType,
    pub flags: u8,
    pub serial: u32,
    pub path: Option<String>,
    pub interface: Option<String>,
    pub member: Option<String>,
    pub error_name: Option<String>,
    pub reply_serial: Option<u32>,
    pub destination: Option<String>,
    pub sender: Option<String>,
    pub signature: Option<String>,
    pub unix_fds: Option<u32>,
}

/// Decision returned by a header pre-check callback before any body byte is decoded.
pub enum BodyDecision {
    /// Decode the body normally (still subject to size and decoded-node bounds).
    Decode,
    /// Drain and discard the body without allocating or decoding, closing any FDs.
    DiscardSilent,
    /// Drain and discard the body without decoding and report a recoverable rejection.
    Reject {
        error_name: &'static str,
        message: String,
    },
}

/// Stream-aligned result of reading a single D-Bus message with header pre-checking.
#[derive(Debug)]
pub enum RecvOutcome {
    Message(DbusMessage),
    Discarded,
    Rejected {
        serial: Option<u32>,
        sender: Option<String>,
        flags: u8,
        error_name: &'static str,
        detail: String,
    },
}

/// Decoded or outgoing D-Bus v1 message.
#[derive(Debug)]
pub struct DbusMessage {
    pub msg_type: MessageType,
    pub flags: u8,
    pub serial: u32,
    pub path: Option<String>,
    pub interface: Option<String>,
    pub member: Option<String>,
    pub error_name: Option<String>,
    pub reply_serial: Option<u32>,
    pub destination: Option<String>,
    pub sender: Option<String>,
    pub unix_fds: Option<u32>,
    pub body: Vec<DbusValue>,
    /// File descriptors received via `SCM_RIGHTS` (RAII `OwnedFd`, closed on drop).
    pub fds: Vec<OwnedFd>,
}

impl DbusMessage {
    pub fn method_call(
        serial: u32,
        destination: &str,
        path: &str,
        interface: &str,
        member: &str,
        body: Vec<DbusValue>,
    ) -> Self {
        Self {
            msg_type: MessageType::MethodCall,
            flags: 0,
            serial,
            path: Some(path.to_string()),
            interface: Some(interface.to_string()),
            member: Some(member.to_string()),
            error_name: None,
            reply_serial: None,
            destination: Some(destination.to_string()),
            sender: None,
            unix_fds: None,
            body,
            fds: Vec::new(),
        }
    }

    pub fn method_return(
        serial: u32,
        reply_serial: u32,
        destination: Option<&str>,
        body: Vec<DbusValue>,
    ) -> Self {
        Self {
            msg_type: MessageType::MethodReturn,
            flags: FLAG_NO_REPLY_EXPECTED,
            serial,
            path: None,
            interface: None,
            member: None,
            error_name: None,
            reply_serial: Some(reply_serial),
            destination: destination.map(str::to_string),
            sender: None,
            unix_fds: None,
            body,
            fds: Vec::new(),
        }
    }

    pub fn error_reply(
        serial: u32,
        reply_serial: u32,
        destination: Option<&str>,
        error_name: &str,
        message: &str,
    ) -> Self {
        Self {
            msg_type: MessageType::Error,
            flags: FLAG_NO_REPLY_EXPECTED,
            serial,
            path: None,
            interface: None,
            member: None,
            error_name: Some(error_name.to_string()),
            reply_serial: Some(reply_serial),
            destination: destination.map(str::to_string),
            sender: None,
            unix_fds: None,
            body: vec![DbusValue::String(message.to_string())],
            fds: Vec::new(),
        }
    }

    pub fn signal(
        serial: u32,
        path: &str,
        interface: &str,
        member: &str,
        body: Vec<DbusValue>,
    ) -> Self {
        Self {
            msg_type: MessageType::Signal,
            flags: FLAG_NO_REPLY_EXPECTED,
            serial,
            path: Some(path.to_string()),
            interface: Some(interface.to_string()),
            member: Some(member.to_string()),
            error_name: None,
            reply_serial: None,
            destination: None,
            sender: None,
            unix_fds: None,
            body,
            fds: Vec::new(),
        }
    }

    /// Clones header and body metadata without duplicating any attached file descriptors.
    #[cfg(test)]
    pub fn clone_without_fds(&self) -> Self {
        Self {
            msg_type: self.msg_type,
            flags: self.flags,
            serial: self.serial,
            path: self.path.clone(),
            interface: self.interface.clone(),
            member: self.member.clone(),
            error_name: self.error_name.clone(),
            reply_serial: self.reply_serial,
            destination: self.destination.clone(),
            sender: self.sender.clone(),
            unix_fds: self.unix_fds,
            body: self.body.clone(),
            fds: Vec::new(),
        }
    }

    pub fn body_signature(&self) -> String {
        let mut s = String::new();
        for v in &self.body {
            s.push_str(&v.signature());
        }
        s
    }

    /// Encodes the complete D-Bus message in little-endian wire format.
    pub fn marshal(&self) -> Result<Vec<u8>, DbusError> {
        if self.serial == 0 {
            return Err(DbusError::Protocol("D-Bus serial must be non-zero".into()));
        }

        let mut body_buf = Vec::new();
        for v in &self.body {
            marshal_value(&mut body_buf, v, 0)?;
        }
        if body_buf.len() > MAX_MESSAGE_BYTES {
            return Err(DbusError::Protocol("body exceeds maximum message size".into()));
        }

        let mut fields: Vec<(u8, DbusValue)> = Vec::new();
        if let Some(ref p) = self.path {
            validate_object_path(p)?;
            fields.push((HDR_PATH, DbusValue::ObjectPath(p.clone())));
        }
        if let Some(ref i) = self.interface {
            fields.push((HDR_INTERFACE, DbusValue::String(i.clone())));
        }
        if let Some(ref m) = self.member {
            fields.push((HDR_MEMBER, DbusValue::String(m.clone())));
        }
        if let Some(ref e) = self.error_name {
            fields.push((HDR_ERROR_NAME, DbusValue::String(e.clone())));
        }
        if let Some(rs) = self.reply_serial {
            fields.push((HDR_REPLY_SERIAL, DbusValue::Uint32(rs)));
        }
        if let Some(ref d) = self.destination {
            fields.push((HDR_DESTINATION, DbusValue::String(d.clone())));
        }
        if let Some(ref s) = self.sender {
            fields.push((HDR_SENDER, DbusValue::String(s.clone())));
        }
        let body_sig = self.body_signature();
        if !body_sig.is_empty() {
            fields.push((HDR_SIGNATURE, DbusValue::Signature(body_sig)));
        }
        let unix_fd_count = self.unix_fds.or_else(|| {
            if self.fds.is_empty() {
                None
            } else {
                Some(self.fds.len() as u32)
            }
        });
        if let Some(fds) = unix_fd_count {
            fields.push((HDR_UNIX_FDS, DbusValue::Uint32(fds)));
        }

        let mut out = Vec::with_capacity(64 + body_buf.len());
        out.push(b'l');
        out.push(self.msg_type as u8);
        out.push(self.flags);
        out.push(DBUS_PROTOCOL_VERSION);
        out.extend_from_slice(&(body_buf.len() as u32).to_le_bytes());
        out.extend_from_slice(&self.serial.to_le_bytes());

        let array_len_pos = out.len();
        out.extend_from_slice(&0u32.to_le_bytes());
        pad_to(&mut out, 8);
        let array_start = out.len();
        for (code, val) in fields {
            pad_to(&mut out, 8);
            out.push(code);
            let variant = DbusValue::Variant(Box::new(val));
            marshal_value(&mut out, &variant, 0)?;
        }
        let array_len = (out.len() - array_start) as u32;
        out[array_len_pos..array_len_pos + 4].copy_from_slice(&array_len.to_le_bytes());

        pad_to(&mut out, 8);
        out.extend_from_slice(&body_buf);
        if out.len() > MAX_MESSAGE_BYTES {
            return Err(DbusError::Protocol("encoded message exceeds limit".into()));
        }
        Ok(out)
    }

    /// Decodes a complete D-Bus message buffer (little- or big-endian) with no attached FDs.
    pub fn unmarshal(buf: &[u8]) -> Result<Self, DbusError> {
        Self::unmarshal_with_fds(buf, Vec::new())
    }

    /// Decodes a complete D-Bus message buffer together with its `SCM_RIGHTS` file descriptors.
    ///
    /// On any error, `fds` is dropped and every descriptor is closed automatically.
    pub fn unmarshal_with_fds(buf: &[u8], fds: Vec<OwnedFd>) -> Result<Self, DbusError> {
        if fds.len() > MAX_UNIX_FDS {
            return Err(DbusError::Protocol(format!(
                "received {} UNIX FDs, exceeding limit {}",
                fds.len(),
                MAX_UNIX_FDS
            )));
        }
        if buf.len() < 16 {
            return Err(DbusError::Protocol("message shorter than 16 bytes".into()));
        }
        if buf.len() > MAX_MESSAGE_BYTES {
            return Err(DbusError::Protocol("message exceeds size limit".into()));
        }
        let endian = Endian::from_byte(buf[0])?;
        let msg_type = MessageType::from_byte(buf[1])?;
        let flags = buf[2];
        let version = buf[3];
        if version != DBUS_PROTOCOL_VERSION {
            return Err(DbusError::Protocol(format!(
                "unsupported protocol version {version}"
            )));
        }

        let body_len = read_u32_at(buf, 4, endian)? as usize;
        let serial = read_u32_at(buf, 8, endian)?;
        if serial == 0 {
            return Err(DbusError::Protocol("received zero serial".into()));
        }
        let fields_len = read_u32_at(buf, 12, endian)? as usize;
        if fields_len > MAX_HEADER_FIELDS_BYTES {
            return Err(DbusError::Protocol(format!(
                "header fields exceed size limit ({fields_len} bytes)"
            )));
        }
        let fields_end = 16usize
            .checked_add(fields_len)
            .ok_or_else(|| DbusError::Protocol("header fields length overflow".into()))?;
        let body_start = align_up(fields_end, 8);
        let expected_total = body_start
            .checked_add(body_len)
            .ok_or_else(|| DbusError::Protocol("message length overflow".into()))?;
        if buf.len() < expected_total {
            return Err(DbusError::Protocol(format!(
                "truncated message: have {} bytes, expected {}",
                buf.len(),
                expected_total
            )));
        }

        let mut remaining_values = MAX_DECODED_VALUES;
        let header = parse_header_fields(
            &buf[..body_start],
            fields_end,
            endian,
            msg_type,
            flags,
            serial,
            &mut remaining_values,
        )?;
        decode_body(
            &buf[body_start..body_start + body_len],
            header,
            endian,
            fds,
            &mut remaining_values,
        )
    }
}

fn parse_header_fields(
    header_buf: &[u8],
    fields_end: usize,
    endian: Endian,
    msg_type: MessageType,
    flags: u8,
    serial: u32,
    remaining_values: &mut usize,
) -> Result<ParsedHeader, DbusError> {
    if serial == 0 {
        return Err(DbusError::Protocol("received zero serial".into()));
    }
    if fields_end > header_buf.len() {
        return Err(DbusError::Protocol("header fields extend past header buffer".into()));
    }
    // Verify header-to-body alignment padding bytes are zero.
    if header_buf[fields_end..].iter().any(|&b| b != 0) {
        return Err(DbusError::Protocol("non-zero header padding byte".into()));
    }

    let mut cursor = Cursor::new(&header_buf[..fields_end], 16, endian);
    let mut path = None;
    let mut interface = None;
    let mut member = None;
    let mut error_name = None;
    let mut reply_serial = None;
    let mut destination = None;
    let mut sender = None;
    let mut signature: Option<String> = None;
    let mut unix_fds = None;

    while cursor.pos < fields_end {
        cursor.align(8)?;
        let code = cursor.read_u8()?;
        let val = unmarshal_variant(&mut cursor, 0, remaining_values)?;
        match code {
            HDR_PATH => match val {
                DbusValue::ObjectPath(p) => path = Some(p),
                _ => return Err(DbusError::Protocol("HDR_PATH must be object path".into())),
            },
            HDR_INTERFACE => match val {
                DbusValue::String(s) => interface = Some(s),
                _ => return Err(DbusError::Protocol("HDR_INTERFACE must be string".into())),
            },
            HDR_MEMBER => match val {
                DbusValue::String(s) => member = Some(s),
                _ => return Err(DbusError::Protocol("HDR_MEMBER must be string".into())),
            },
            HDR_ERROR_NAME => match val {
                DbusValue::String(s) => error_name = Some(s),
                _ => return Err(DbusError::Protocol("HDR_ERROR_NAME must be string".into())),
            },
            HDR_REPLY_SERIAL => match val {
                DbusValue::Uint32(u) => reply_serial = Some(u),
                _ => {
                    return Err(DbusError::Protocol(
                        "HDR_REPLY_SERIAL must be uint32".into(),
                    ))
                }
            },
            HDR_DESTINATION => match val {
                DbusValue::String(s) => destination = Some(s),
                _ => {
                    return Err(DbusError::Protocol(
                        "HDR_DESTINATION must be string".into(),
                    ))
                }
            },
            HDR_SENDER => match val {
                DbusValue::String(s) => sender = Some(s),
                _ => return Err(DbusError::Protocol("HDR_SENDER must be string".into())),
            },
            HDR_SIGNATURE => match val {
                DbusValue::Signature(g) => signature = Some(g),
                _ => {
                    return Err(DbusError::Protocol(
                        "HDR_SIGNATURE must be signature".into(),
                    ))
                }
            },
            HDR_UNIX_FDS => match val {
                DbusValue::Uint32(n) => {
                    if (n as usize) > MAX_UNIX_FDS {
                        return Err(DbusError::Protocol(format!(
                            "HDR_UNIX_FDS {n} exceeds limit {MAX_UNIX_FDS}"
                        )));
                    }
                    unix_fds = Some(n);
                }
                _ => return Err(DbusError::Protocol("HDR_UNIX_FDS must be uint32".into())),
            },
            _ => {
                // Per D-Bus spec: ignore unknown header fields.
            }
        }
    }

    Ok(ParsedHeader {
        msg_type,
        flags,
        serial,
        path,
        interface,
        member,
        error_name,
        reply_serial,
        destination,
        sender,
        signature,
        unix_fds,
    })
}

fn decode_body(
    body_buf: &[u8],
    header: ParsedHeader,
    endian: Endian,
    fds: Vec<OwnedFd>,
    remaining_values: &mut usize,
) -> Result<DbusMessage, DbusError> {
    let expected_fds = header.unix_fds.unwrap_or(0) as usize;
    if fds.len() != expected_fds {
        return Err(DbusError::Protocol(format!(
            "UNIX FD count mismatch: header claims {expected_fds}, received {}",
            fds.len()
        )));
    }

    let mut body = Vec::new();
    if let Some(ref sig) = header.signature {
        let sig_types = split_signature(sig)?;
        let mut bcur = Cursor::new(body_buf, 0, endian);
        for t in sig_types {
            body.push(unmarshal_type(&mut bcur, &t, 0, remaining_values)?);
        }
        if bcur.pos != body_buf.len() {
            return Err(DbusError::Protocol(format!(
                "trailing {} bytes in D-Bus body",
                body_buf.len() - bcur.pos
            )));
        }
    } else if !body_buf.is_empty() {
        return Err(DbusError::Protocol(
            "non-empty body with missing SIGNATURE header".into(),
        ));
    }

    validate_unix_fd_indices(&body, fds.len(), 0)?;

    Ok(DbusMessage {
        msg_type: header.msg_type,
        flags: header.flags,
        serial: header.serial,
        path: header.path,
        interface: header.interface,
        member: header.member,
        error_name: header.error_name,
        reply_serial: header.reply_serial,
        destination: header.destination,
        sender: header.sender,
        unix_fds: header.unix_fds,
        body,
        fds,
    })
}

fn validate_unix_fd_indices(
    values: &[DbusValue],
    fd_count: usize,
    depth: usize,
) -> Result<(), DbusError> {
    if depth > MAX_NESTING_DEPTH {
        return Err(DbusError::Protocol("FD validation nesting depth exceeded".into()));
    }
    for v in values {
        match v {
            DbusValue::UnixFd(idx) => {
                if (*idx as usize) >= fd_count {
                    return Err(DbusError::Protocol(format!(
                        "UNIX FD index {idx} out of bounds for {fd_count} received FD(s)"
                    )));
                }
            }
            DbusValue::Array { items, .. } | DbusValue::Struct(items) => {
                validate_unix_fd_indices(items, fd_count, depth + 1)?;
            }
            DbusValue::DictEntry(k, val) => {
                validate_unix_fd_indices(std::slice::from_ref(k.as_ref()), fd_count, depth + 1)?;
                validate_unix_fd_indices(std::slice::from_ref(val.as_ref()), fd_count, depth + 1)?;
            }
            DbusValue::Variant(inner) => {
                validate_unix_fd_indices(std::slice::from_ref(inner.as_ref()), fd_count, depth + 1)?;
            }
            _ => {}
        }
    }
    Ok(())
}

/// Validates a D-Bus object path according to the D-Bus specification.
pub fn validate_object_path(path: &str) -> Result<(), DbusError> {
    if !path.starts_with('/') {
        return Err(DbusError::InvalidObjectPath(format!(
            "object path must start with '/': {path}"
        )));
    }
    if path.len() > 1 && path.ends_with('/') {
        return Err(DbusError::InvalidObjectPath(format!(
            "object path must not end with '/': {path}"
        )));
    }
    if path.contains("//") {
        return Err(DbusError::InvalidObjectPath(format!(
            "object path must not contain '//': {path}"
        )));
    }
    for b in path.bytes() {
        if !(b.is_ascii_alphanumeric() || b == b'_' || b == b'/') {
            return Err(DbusError::InvalidObjectPath(format!(
                "invalid char in object path: {path}"
            )));
        }
    }
    Ok(())
}

/// Returns the D-Bus alignment boundary (1, 2, 4, or 8) for a single complete type signature.
pub fn type_alignment(sig: &str) -> Result<usize, DbusError> {
    let first = sig
        .as_bytes()
        .first()
        .copied()
        .ok_or_else(|| DbusError::InvalidSignature("empty type signature".into()))?;
    match first {
        b'y' | b'g' | b'v' => Ok(1),
        b'n' | b'q' => Ok(2),
        b'b' | b'i' | b'u' | b's' | b'o' | b'a' | b'h' => Ok(4),
        b'x' | b't' | b'd' | b'(' | b'{' => Ok(8),
        _ => Err(DbusError::InvalidSignature(format!(
            "unknown D-Bus type code '{}'",
            first as char
        ))),
    }
}

/// Splits a concatenated D-Bus signature into individual complete types.
pub fn split_signature(sig: &str) -> Result<Vec<String>, DbusError> {
    if sig.len() > 255 {
        return Err(DbusError::InvalidSignature(
            "signature exceeds 255 bytes".into(),
        ));
    }
    let bytes = sig.as_bytes();
    let mut idx = 0;
    let mut out = Vec::new();
    while idx < bytes.len() {
        let end = consume_single_complete_type(bytes, idx, 0)?;
        out.push(sig[idx..end].to_string());
        idx = end;
    }
    Ok(out)
}

fn consume_single_complete_type(
    bytes: &[u8],
    start: usize,
    depth: usize,
) -> Result<usize, DbusError> {
    if depth > MAX_NESTING_DEPTH {
        return Err(DbusError::InvalidSignature(
            "signature nesting depth exceeded".into(),
        ));
    }
    if start >= bytes.len() {
        return Err(DbusError::InvalidSignature(
            "unexpected end of signature".into(),
        ));
    }
    match bytes[start] {
        b'y' | b'b' | b'n' | b'q' | b'i' | b'u' | b'x' | b't' | b'd' | b's' | b'o' | b'g'
        | b'v' | b'h' => Ok(start + 1),
        b'a' => consume_single_complete_type(bytes, start + 1, depth + 1),
        b'(' => {
            let mut pos = start + 1;
            if pos >= bytes.len() || bytes[pos] == b')' {
                return Err(DbusError::InvalidSignature(
                    "empty struct in signature".into(),
                ));
            }
            while pos < bytes.len() && bytes[pos] != b')' {
                pos = consume_single_complete_type(bytes, pos, depth + 1)?;
            }
            if pos >= bytes.len() || bytes[pos] != b')' {
                return Err(DbusError::InvalidSignature("unclosed struct '('".into()));
            }
            Ok(pos + 1)
        }
        b'{' => {
            let mut pos = start + 1;
            if pos >= bytes.len() {
                return Err(DbusError::InvalidSignature(
                    "unclosed dict entry '{'".into(),
                ));
            }
            match bytes[pos] {
                b'y' | b'b' | b'n' | b'q' | b'i' | b'u' | b'x' | b't' | b'd' | b's' | b'o'
                | b'g' | b'h' => pos += 1,
                _ => {
                    return Err(DbusError::InvalidSignature(
                        "dict entry key must be basic type".into(),
                    ))
                }
            }
            pos = consume_single_complete_type(bytes, pos, depth + 1)?;
            if pos >= bytes.len() || bytes[pos] != b'}' {
                return Err(DbusError::InvalidSignature(
                    "unclosed dict entry '{'".into(),
                ));
            }
            Ok(pos + 1)
        }
        other => Err(DbusError::InvalidSignature(format!(
            "unexpected type byte 0x{other:02x}"
        ))),
    }
}

#[inline]
pub fn align_up(offset: usize, align: usize) -> usize {
    debug_assert!(align.is_power_of_two());
    (offset + align - 1) & !(align - 1)
}

#[inline]
fn pad_to(buf: &mut Vec<u8>, align: usize) {
    let target = align_up(buf.len(), align);
    if target > buf.len() {
        buf.resize(target, 0);
    }
}

fn marshal_value(buf: &mut Vec<u8>, val: &DbusValue, depth: usize) -> Result<(), DbusError> {
    if depth > MAX_NESTING_DEPTH {
        return Err(DbusError::Protocol("marshal nesting depth exceeded".into()));
    }
    match val {
        DbusValue::Byte(v) => buf.push(*v),
        DbusValue::Boolean(v) => {
            pad_to(buf, 4);
            buf.extend_from_slice(&(if *v { 1u32 } else { 0u32 }).to_le_bytes());
        }
        DbusValue::Int16(v) => {
            pad_to(buf, 2);
            buf.extend_from_slice(&v.to_le_bytes());
        }
        DbusValue::Uint16(v) => {
            pad_to(buf, 2);
            buf.extend_from_slice(&v.to_le_bytes());
        }
        DbusValue::Int32(v) => {
            pad_to(buf, 4);
            buf.extend_from_slice(&v.to_le_bytes());
        }
        DbusValue::Uint32(v) => {
            pad_to(buf, 4);
            buf.extend_from_slice(&v.to_le_bytes());
        }
        DbusValue::Int64(v) => {
            pad_to(buf, 8);
            buf.extend_from_slice(&v.to_le_bytes());
        }
        DbusValue::Uint64(v) => {
            pad_to(buf, 8);
            buf.extend_from_slice(&v.to_le_bytes());
        }
        DbusValue::Double(v) => {
            pad_to(buf, 8);
            buf.extend_from_slice(&v.to_bits().to_le_bytes());
        }
        DbusValue::String(s) => {
            if s.as_bytes().contains(&0) {
                return Err(DbusError::Protocol("D-Bus string contains NUL byte".into()));
            }
            pad_to(buf, 4);
            buf.extend_from_slice(&(s.len() as u32).to_le_bytes());
            buf.extend_from_slice(s.as_bytes());
            buf.push(0);
        }
        DbusValue::ObjectPath(p) => {
            validate_object_path(p)?;
            pad_to(buf, 4);
            buf.extend_from_slice(&(p.len() as u32).to_le_bytes());
            buf.extend_from_slice(p.as_bytes());
            buf.push(0);
        }
        DbusValue::Signature(g) => {
            if g.len() > 255 || g.as_bytes().contains(&0) {
                return Err(DbusError::InvalidSignature(g.clone()));
            }
            let _ = split_signature(g)?;
            buf.push(g.len() as u8);
            buf.extend_from_slice(g.as_bytes());
            buf.push(0);
        }
        DbusValue::UnixFd(idx) => {
            pad_to(buf, 4);
            buf.extend_from_slice(&idx.to_le_bytes());
        }
        DbusValue::ByteArray(bytes) => {
            if bytes.len() > MAX_MESSAGE_BYTES {
                return Err(DbusError::Protocol("byte array exceeds size limit".into()));
            }
            pad_to(buf, 4);
            buf.extend_from_slice(&(bytes.len() as u32).to_le_bytes());
            buf.extend_from_slice(bytes);
        }
        DbusValue::Array { elem_sig, items } => {
            if items.len() > MAX_ARRAY_ITEMS {
                return Err(DbusError::Protocol("array exceeds maximum item count".into()));
            }
            let elem_align = type_alignment(elem_sig)?;
            pad_to(buf, 4);
            let len_pos = buf.len();
            buf.extend_from_slice(&0u32.to_le_bytes());
            pad_to(buf, elem_align);
            let data_start = buf.len();
            for item in items {
                marshal_value(buf, item, depth + 1)?;
            }
            let data_len = (buf.len() - data_start) as u32;
            buf[len_pos..len_pos + 4].copy_from_slice(&data_len.to_le_bytes());
        }
        DbusValue::Struct(fields) => {
            if fields.is_empty() {
                return Err(DbusError::Protocol("empty struct is invalid in D-Bus".into()));
            }
            pad_to(buf, 8);
            for f in fields {
                marshal_value(buf, f, depth + 1)?;
            }
        }
        DbusValue::DictEntry(k, v) => {
            pad_to(buf, 8);
            marshal_value(buf, k, depth + 1)?;
            marshal_value(buf, v, depth + 1)?;
        }
        DbusValue::Variant(inner) => {
            let sig = inner.signature();
            if sig.len() > 255 {
                return Err(DbusError::InvalidSignature("variant signature > 255".into()));
            }
            buf.push(sig.len() as u8);
            buf.extend_from_slice(sig.as_bytes());
            buf.push(0);
            marshal_value(buf, inner, depth + 1)?;
        }
    }
    Ok(())
}

struct Cursor<'a> {
    buf: &'a [u8],
    pos: usize,
    endian: Endian,
}

impl<'a> Cursor<'a> {
    fn new(buf: &'a [u8], pos: usize, endian: Endian) -> Self {
        Self { buf, pos, endian }
    }

    fn align(&mut self, align: usize) -> Result<(), DbusError> {
        let next = align_up(self.pos, align);
        if next > self.buf.len() {
            return Err(DbusError::Protocol("unexpected EOF during alignment".into()));
        }
        if self.buf[self.pos..next].iter().any(|&b| b != 0) {
            return Err(DbusError::Protocol("non-zero alignment padding byte".into()));
        }
        self.pos = next;
        Ok(())
    }

    fn read_bytes(&mut self, n: usize) -> Result<&'a [u8], DbusError> {
        let end = self
            .pos
            .checked_add(n)
            .ok_or_else(|| DbusError::Protocol("cursor overflow".into()))?;
        if end > self.buf.len() {
            return Err(DbusError::Protocol(format!(
                "unexpected EOF: need {n} bytes at offset {}, len {}",
                self.pos,
                self.buf.len()
            )));
        }
        let slice = &self.buf[self.pos..end];
        self.pos = end;
        Ok(slice)
    }

    fn read_u8(&mut self) -> Result<u8, DbusError> {
        Ok(self.read_bytes(1)?[0])
    }

    fn read_u16(&mut self) -> Result<u16, DbusError> {
        self.align(2)?;
        let b = self.read_bytes(2)?;
        Ok(match self.endian {
            Endian::Little => u16::from_le_bytes([b[0], b[1]]),
            Endian::Big => u16::from_be_bytes([b[0], b[1]]),
        })
    }

    fn read_u32(&mut self) -> Result<u32, DbusError> {
        self.align(4)?;
        let b = self.read_bytes(4)?;
        Ok(match self.endian {
            Endian::Little => u32::from_le_bytes([b[0], b[1], b[2], b[3]]),
            Endian::Big => u32::from_be_bytes([b[0], b[1], b[2], b[3]]),
        })
    }

    fn read_u64(&mut self) -> Result<u64, DbusError> {
        self.align(8)?;
        let b = self.read_bytes(8)?;
        let arr: [u8; 8] = b
            .try_into()
            .map_err(|_| DbusError::Protocol("short u64 read".into()))?;
        Ok(match self.endian {
            Endian::Little => u64::from_le_bytes(arr),
            Endian::Big => u64::from_be_bytes(arr),
        })
    }

    fn read_string(&mut self) -> Result<String, DbusError> {
        let len = self.read_u32()? as usize;
        if len > MAX_MESSAGE_BYTES {
            return Err(DbusError::Protocol("string exceeds size limit".into()));
        }
        let bytes = self.read_bytes(len)?;
        let nul = self.read_u8()?;
        if nul != 0 {
            return Err(DbusError::Protocol("missing trailing NUL in string".into()));
        }
        if bytes.contains(&0) {
            return Err(DbusError::Protocol("interior NUL in string".into()));
        }
        String::from_utf8(bytes.to_vec())
            .map_err(|_| DbusError::Protocol("invalid UTF-8 in D-Bus string".into()))
    }

    fn read_signature(&mut self) -> Result<String, DbusError> {
        let len = self.read_u8()? as usize;
        let bytes = self.read_bytes(len)?;
        let nul = self.read_u8()?;
        if nul != 0 {
            return Err(DbusError::Protocol(
                "missing trailing NUL in signature".into(),
            ));
        }
        if bytes.contains(&0) {
            return Err(DbusError::InvalidSignature(
                "interior NUL in signature".into(),
            ));
        }
        let s = std::str::from_utf8(bytes)
            .map_err(|_| DbusError::InvalidSignature("non-UTF8 signature".into()))?;
        let _ = split_signature(s)?;
        Ok(s.to_string())
    }
}

fn read_u32_at(buf: &[u8], offset: usize, endian: Endian) -> Result<u32, DbusError> {
    if offset + 4 > buf.len() {
        return Err(DbusError::Protocol("truncated u32".into()));
    }
    let arr = [
        buf[offset],
        buf[offset + 1],
        buf[offset + 2],
        buf[offset + 3],
    ];
    Ok(match endian {
        Endian::Little => u32::from_le_bytes(arr),
        Endian::Big => u32::from_be_bytes(arr),
    })
}

fn unmarshal_variant(
    cur: &mut Cursor<'_>,
    depth: usize,
    remaining: &mut usize,
) -> Result<DbusValue, DbusError> {
    if depth > MAX_NESTING_DEPTH {
        return Err(DbusError::Protocol(
            "unmarshal nesting depth exceeded".into(),
        ));
    }
    let sig = cur.read_signature()?;
    let types = split_signature(&sig)?;
    if types.len() != 1 {
        return Err(DbusError::InvalidSignature(format!(
            "variant signature must be a single complete type, got '{sig}'"
        )));
    }
    unmarshal_type(cur, &types[0], depth + 1, remaining)
}

fn unmarshal_type(
    cur: &mut Cursor<'_>,
    sig: &str,
    depth: usize,
    remaining: &mut usize,
) -> Result<DbusValue, DbusError> {
    if depth > MAX_NESTING_DEPTH {
        return Err(DbusError::Protocol(
            "unmarshal nesting depth exceeded".into(),
        ));
    }
    if *remaining == 0 {
        return Err(DbusError::Protocol(format!(
            "message exceeds maximum decoded value count ({MAX_DECODED_VALUES})"
        )));
    }
    *remaining -= 1;

    let first = sig
        .as_bytes()
        .first()
        .copied()
        .ok_or_else(|| DbusError::InvalidSignature("empty type".into()))?;
    match first {
        b'y' => Ok(DbusValue::Byte(cur.read_u8()?)),
        b'b' => {
            let v = cur.read_u32()?;
            match v {
                0 => Ok(DbusValue::Boolean(false)),
                1 => Ok(DbusValue::Boolean(true)),
                _ => Err(DbusError::Protocol(format!("invalid boolean value {v}"))),
            }
        }
        b'n' => Ok(DbusValue::Int16(cur.read_u16()? as i16)),
        b'q' => Ok(DbusValue::Uint16(cur.read_u16()?)),
        b'i' => Ok(DbusValue::Int32(cur.read_u32()? as i32)),
        b'u' => Ok(DbusValue::Uint32(cur.read_u32()?)),
        b'h' => Ok(DbusValue::UnixFd(cur.read_u32()?)),
        b'x' => Ok(DbusValue::Int64(cur.read_u64()? as i64)),
        b't' => Ok(DbusValue::Uint64(cur.read_u64()?)),
        b'd' => Ok(DbusValue::Double(f64::from_bits(cur.read_u64()?))),
        b's' => Ok(DbusValue::String(cur.read_string()?)),
        b'o' => {
            let p = cur.read_string()?;
            validate_object_path(&p)?;
            Ok(DbusValue::ObjectPath(p))
        }
        b'g' => Ok(DbusValue::Signature(cur.read_signature()?)),
        b'v' => Ok(DbusValue::Variant(Box::new(unmarshal_variant(
            cur,
            depth + 1,
            remaining,
        )?))),
        b'a' => {
            let elem_sig = &sig[1..];
            let elem_align = type_alignment(elem_sig)?;
            let byte_len = cur.read_u32()? as usize;
            if byte_len > MAX_MESSAGE_BYTES {
                return Err(DbusError::Protocol("array exceeds size limit".into()));
            }
            cur.align(elem_align)?;
            let end = cur
                .pos
                .checked_add(byte_len)
                .ok_or_else(|| DbusError::Protocol("array byte length overflow".into()))?;
            if end > cur.buf.len() {
                return Err(DbusError::Protocol("array extends past message end".into()));
            }
            // Store `ay` (byte arrays such as LinuxSecurityLabel) compactly and count
            // the entire byte array as 1 decoded value (already charged above) rather
            // than `byte_len` values.
            if elem_sig == "y" {
                let bytes = cur.read_bytes(byte_len)?;
                return Ok(DbusValue::ByteArray(bytes.to_vec()));
            }
            // Count arrays of fixed-size primitive scalar types (especially `au`
            // `UnixGroupIDs` in `GetConnectionCredentials`) as 1 decoded value
            // (already charged above), while still enforcing `MAX_ARRAY_ITEMS`
            // and `MAX_MESSAGE_BYTES`.
            let is_fixed_primitive = matches!(
                elem_sig,
                "b" | "n" | "q" | "i" | "u" | "x" | "t" | "d"
            );
            let mut items = Vec::new();
            let mut elem_budget = MAX_ARRAY_ITEMS;
            while cur.pos < end {
                if items.len() >= MAX_ARRAY_ITEMS {
                    return Err(DbusError::Protocol(
                        "array exceeds maximum item count".into(),
                    ));
                }
                let item = if is_fixed_primitive {
                    unmarshal_type(cur, elem_sig, depth + 1, &mut elem_budget)?
                } else {
                    unmarshal_type(cur, elem_sig, depth + 1, remaining)?
                };
                items.push(item);
            }
            if cur.pos != end {
                return Err(DbusError::Protocol("array element overran length".into()));
            }
            Ok(DbusValue::Array {
                elem_sig: elem_sig.to_string(),
                items,
            })
        }
        b'(' => {
            cur.align(8)?;
            let inner = &sig[1..sig.len() - 1];
            let field_sigs = split_signature(inner)?;
            let mut fields = Vec::with_capacity(field_sigs.len());
            for fs in field_sigs {
                fields.push(unmarshal_type(cur, &fs, depth + 1, remaining)?);
            }
            Ok(DbusValue::Struct(fields))
        }
        b'{' => {
            cur.align(8)?;
            let inner = &sig[1..sig.len() - 1];
            let kv = split_signature(inner)?;
            if kv.len() != 2 {
                return Err(DbusError::InvalidSignature(format!(
                    "dict entry must have 2 types: {sig}"
                )));
            }
            let k = unmarshal_type(cur, &kv[0], depth + 1, remaining)?;
            let v = unmarshal_type(cur, &kv[1], depth + 1, remaining)?;
            Ok(DbusValue::DictEntry(Box::new(k), Box::new(v)))
        }
        _ => Err(DbusError::InvalidSignature(sig.to_string())),
    }
}

trait FrameReader {
    fn read_exact_frame(
        &mut self,
        dst: &mut [u8],
        fds: Option<&mut Vec<OwnedFd>>,
        cmsg_err: &mut Option<DbusError>,
        shutdown: Option<&AtomicBool>,
        at_msg_start: bool,
    ) -> Result<(), DbusError>;

    fn drain_exact(&mut self, mut remaining: u64) -> Result<(), DbusError> {
        let mut scratch = [0u8; 4096];
        while remaining > 0 {
            let chunk = remaining.min(scratch.len() as u64) as usize;
            let mut ignored_err = None;
            self.read_exact_frame(&mut scratch[..chunk], None, &mut ignored_err, None, false)?;
            remaining -= chunk as u64;
        }
        Ok(())
    }
}

struct PlainReader<'a, R: Read>(&'a mut R);

impl<R: Read> FrameReader for PlainReader<'_, R> {
    fn read_exact_frame(
        &mut self,
        mut dst: &mut [u8],
        _fds: Option<&mut Vec<OwnedFd>>,
        _cmsg_err: &mut Option<DbusError>,
        shutdown: Option<&AtomicBool>,
        at_msg_start: bool,
    ) -> Result<(), DbusError> {
        let mut read_any = false;
        while !dst.is_empty() {
            match self.0.read(dst) {
                Ok(0) => {
                    return Err(DbusError::Io(io::Error::new(
                        io::ErrorKind::UnexpectedEof,
                        "unexpected EOF reading D-Bus message",
                    )));
                }
                Ok(n) => {
                    read_any = true;
                    dst = &mut dst[n..];
                }
                Err(e) if e.kind() == io::ErrorKind::Interrupted => {
                    if at_msg_start
                        && !read_any
                        && shutdown.map(|f| f.load(Ordering::SeqCst)).unwrap_or(false)
                    {
                        return Err(DbusError::Io(e));
                    }
                }
                Err(e) => return Err(DbusError::Io(e)),
            }
        }
        Ok(())
    }
}

fn read_frame_checked<R: FrameReader, F>(
    reader: &mut R,
    shutdown: Option<&AtomicBool>,
    mut precheck: F,
) -> Result<RecvOutcome, DbusError>
where
    F: FnMut(&ParsedHeader) -> BodyDecision,
{
    let mut fds: Vec<OwnedFd> = Vec::new();
    let mut cmsg_err: Option<DbusError> = None;

    let mut fixed = [0u8; 16];
    reader.read_exact_frame(&mut fixed, Some(&mut fds), &mut cmsg_err, shutdown, true)?;

    let endian = Endian::from_byte(fixed[0]).map_err(|e| DbusError::Framing(e.to_string()))?;
    let msg_type_byte = fixed[1];
    let flags = fixed[2];
    let version = fixed[3];
    if version != DBUS_PROTOCOL_VERSION {
        return Err(DbusError::Framing(format!(
            "unsupported protocol version {version}"
        )));
    }

    let body_len = read_u32_at(&fixed, 4, endian)? as u64;
    let serial = read_u32_at(&fixed, 8, endian)?;
    let fields_len = read_u32_at(&fixed, 12, endian)? as u64;

    let fields_end = 16u64 + fields_len;
    let header_padded = (fields_end + 7) & !7;
    let total = header_padded + body_len;

    if fields_len > MAX_HEADER_FIELDS_BYTES as u64 || header_padded > MAX_MESSAGE_BYTES as u64 {
        drop(fds);
        reader.drain_exact(total - 16)?;
        return Ok(RecvOutcome::Rejected {
            serial: (serial != 0).then_some(serial),
            sender: None,
            flags,
            error_name: "org.freedesktop.DBus.Error.LimitsExceeded",
            detail: format!("D-Bus header fields too large ({fields_len} bytes)"),
        });
    }

    let fields_end = fields_end as usize;
    let header_padded = header_padded as usize;

    let mut header_buf = vec![0u8; header_padded];
    header_buf[..16].copy_from_slice(&fixed);
    if header_padded > 16 {
        reader.read_exact_frame(
            &mut header_buf[16..],
            Some(&mut fds),
            &mut cmsg_err,
            None,
            false,
        )?;
    }

    let msg_type = match MessageType::from_byte(msg_type_byte) {
        Ok(mt) => mt,
        Err(e) => {
            drop(fds);
            reader.drain_exact(body_len)?;
            return Ok(RecvOutcome::Rejected {
                serial: (serial != 0).then_some(serial),
                sender: None,
                flags,
                error_name: "org.freedesktop.DBus.Error.InvalidArgs",
                detail: e.to_string(),
            });
        }
    };

    let mut remaining_values = MAX_DECODED_VALUES;
    let header = match parse_header_fields(
        &header_buf,
        fields_end,
        endian,
        msg_type,
        flags,
        serial,
        &mut remaining_values,
    ) {
        Ok(h) => h,
        Err(e) => {
            drop(fds);
            reader.drain_exact(body_len)?;
            return Ok(RecvOutcome::Rejected {
                serial: (serial != 0).then_some(serial),
                sender: None,
                flags,
                error_name: "org.freedesktop.DBus.Error.InvalidArgs",
                detail: e.to_string(),
            });
        }
    };

    match precheck(&header) {
        BodyDecision::DiscardSilent => {
            drop(fds);
            reader.drain_exact(body_len)?;
            return Ok(RecvOutcome::Discarded);
        }
        BodyDecision::Reject {
            error_name,
            message,
        } => {
            drop(fds);
            reader.drain_exact(body_len)?;
            return Ok(RecvOutcome::Rejected {
                serial: Some(header.serial),
                sender: header.sender,
                flags: header.flags,
                error_name,
                detail: message,
            });
        }
        BodyDecision::Decode => {}
    }

    if body_len > MAX_MESSAGE_BYTES as u64 || total > MAX_MESSAGE_BYTES as u64 {
        drop(fds);
        reader.drain_exact(body_len)?;
        return Ok(RecvOutcome::Rejected {
            serial: Some(header.serial),
            sender: header.sender,
            flags: header.flags,
            error_name: "org.freedesktop.DBus.Error.LimitsExceeded",
            detail: format!("incoming message exceeds size limit ({total} bytes)"),
        });
    }

    let body_len = body_len as usize;
    let mut body_buf = vec![0u8; body_len];
    if body_len > 0 {
        reader.read_exact_frame(&mut body_buf, Some(&mut fds), &mut cmsg_err, None, false)?;
    }

    if let Some(err) = cmsg_err {
        drop(fds);
        return Ok(RecvOutcome::Rejected {
            serial: Some(header.serial),
            sender: header.sender,
            flags: header.flags,
            error_name: "org.freedesktop.DBus.Error.LimitsExceeded",
            detail: err.to_string(),
        });
    }

    let hdr_serial = header.serial;
    let hdr_sender = header.sender.clone();
    let hdr_flags = header.flags;
    match decode_body(&body_buf, header, endian, fds, &mut remaining_values) {
        Ok(msg) => Ok(RecvOutcome::Message(msg)),
        Err(e) => Ok(RecvOutcome::Rejected {
            serial: Some(hdr_serial),
            sender: hdr_sender,
            flags: hdr_flags,
            error_name: "org.freedesktop.DBus.Error.InvalidArgs",
            detail: e.to_string(),
        }),
    }
}

fn outcome_into_message(outcome: RecvOutcome) -> Result<DbusMessage, DbusError> {
    match outcome {
        RecvOutcome::Message(msg) => Ok(msg),
        RecvOutcome::Discarded => Err(DbusError::Protocol("incoming message discarded".into())),
        RecvOutcome::Rejected {
            serial,
            sender,
            flags,
            error_name,
            detail,
        } => {
            if error_name == "org.freedesktop.DBus.Error.LimitsExceeded" {
                Err(DbusError::MessageTooLarge {
                    serial,
                    sender,
                    flags,
                    total_bytes: MAX_MESSAGE_BYTES + 1,
                })
            } else {
                Err(DbusError::Protocol(detail))
            }
        }
    }
}

/// Reads a single framed D-Bus message from any blocking stream through the
/// unified checked/draining reader so oversized messages remain stream-aligned.
pub fn read_message<R: Read>(r: &mut R) -> Result<DbusMessage, DbusError> {
    let mut reader = PlainReader(r);
    outcome_into_message(read_frame_checked(&mut reader, None, |_| BodyDecision::Decode)?)
}

/// Reads a single framed D-Bus message with a header pre-check before body decoding.
pub fn read_message_checked<R: Read, F>(r: &mut R, precheck: F) -> Result<RecvOutcome, DbusError>
where
    F: FnMut(&ParsedHeader) -> BodyDecision,
{
    let mut reader = PlainReader(r);
    read_frame_checked(&mut reader, None, precheck)
}

/// Writes a single framed D-Bus message to any stream.
pub fn write_message<W: Write>(w: &mut W, msg: &DbusMessage) -> Result<(), DbusError> {
    let bytes = msg.marshal()?;
    w.write_all(&bytes)?;
    w.flush()?;
    Ok(())
}

// ============================================================================
// Linux `recvmsg` / `sendmsg` `SCM_RIGHTS` UNIX FD Transport
// ============================================================================

#[cfg(all(target_os = "linux", target_pointer_width = "64"))]
mod unix_fd_io {
    use core::ffi::{c_int, c_void};
    use core::mem::{offset_of, size_of};
    use std::io;
    use std::os::unix::io::{AsRawFd, FromRawFd, OwnedFd};
    #[cfg(any(test, feature = "mock"))]
    use std::os::unix::io::RawFd;
    use std::os::unix::net::UnixStream;
    use std::sync::atomic::{AtomicBool, Ordering};

    use super::{
        outcome_into_message, read_frame_checked, BodyDecision, DbusError, DbusMessage,
        FrameReader, ParsedHeader, RecvOutcome, MAX_UNIX_FDS,
    };

    const SOL_SOCKET: c_int = 1;
    const SCM_RIGHTS: c_int = 1;
    const MSG_CTRUNC: c_int = 0x8;
    const MSG_CMSG_CLOEXEC: c_int = 0x4000_0000;
    const EINTR: i32 = 4;

    #[repr(C)]
    struct IoVec {
        iov_base: *mut c_void,
        iov_len: usize,
    }

    #[repr(C)]
    struct MsgHdr {
        msg_name: *mut c_void,
        msg_namelen: u32,
        msg_iov: *mut IoVec,
        msg_iovlen: usize,
        msg_control: *mut c_void,
        msg_controllen: usize,
        msg_flags: c_int,
    }

    #[repr(C)]
    struct CmsgHdr {
        cmsg_len: usize,
        cmsg_level: c_int,
        cmsg_type: c_int,
    }

    // Compile-time ABI checks for 64-bit Linux (aarch64 & x86_64).
    const _: () = {
        assert!(size_of::<IoVec>() == 16);
        assert!(offset_of!(IoVec, iov_base) == 0);
        assert!(offset_of!(IoVec, iov_len) == 8);

        assert!(size_of::<MsgHdr>() == 56);
        assert!(offset_of!(MsgHdr, msg_name) == 0);
        assert!(offset_of!(MsgHdr, msg_namelen) == 8);
        assert!(offset_of!(MsgHdr, msg_iov) == 16);
        assert!(offset_of!(MsgHdr, msg_iovlen) == 24);
        assert!(offset_of!(MsgHdr, msg_control) == 32);
        assert!(offset_of!(MsgHdr, msg_controllen) == 40);
        assert!(offset_of!(MsgHdr, msg_flags) == 48);

        assert!(size_of::<CmsgHdr>() == 16);
        assert!(offset_of!(CmsgHdr, cmsg_len) == 0);
        assert!(offset_of!(CmsgHdr, cmsg_level) == 8);
        assert!(offset_of!(CmsgHdr, cmsg_type) == 12);
    };

    #[inline]
    const fn cmsg_align(len: usize) -> usize {
        (len + size_of::<usize>() - 1) & !(size_of::<usize>() - 1)
    }

    #[cfg(any(test, feature = "mock"))]
    #[inline]
    const fn cmsg_len(data_len: usize) -> usize {
        cmsg_align(size_of::<CmsgHdr>()) + data_len
    }

    #[inline]
    const fn cmsg_space(data_len: usize) -> usize {
        cmsg_align(size_of::<CmsgHdr>()) + cmsg_align(data_len)
    }

    // Strictly bounded control buffer: room for MAX_UNIX_FDS + extra slots so
    // excess FDs are still received, wrapped in OwnedFd, closed, and rejected.
    const CMSG_BUF_WORDS: usize = (cmsg_space((MAX_UNIX_FDS + 8) * size_of::<c_int>()) + 7) / 8;

    extern "C" {
        fn recvmsg(sockfd: c_int, msg: *mut MsgHdr, flags: c_int) -> isize;
        #[cfg(any(test, feature = "mock"))]
        fn sendmsg(sockfd: c_int, msg: *const MsgHdr, flags: c_int) -> isize;
    }

    struct UnixFdReader<'a>(&'a mut UnixStream);

    impl FrameReader for UnixFdReader<'_> {
        fn read_exact_frame(
            &mut self,
            mut dst: &mut [u8],
            mut fds: Option<&mut Vec<OwnedFd>>,
            cmsg_err: &mut Option<DbusError>,
            shutdown: Option<&AtomicBool>,
            at_msg_start: bool,
        ) -> Result<(), DbusError> {
            let sock_fd = self.0.as_raw_fd();
            let mut read_any = false;
            while !dst.is_empty() {
                let mut iov = IoVec {
                    iov_base: dst.as_mut_ptr().cast(),
                    iov_len: dst.len(),
                };
                let mut cmsg_words = [0usize; CMSG_BUF_WORDS];
                let cmsg_bytes_len = cmsg_words.len() * size_of::<usize>();
                let mut hdr = MsgHdr {
                    msg_name: core::ptr::null_mut(),
                    msg_namelen: 0,
                    msg_iov: &mut iov,
                    msg_iovlen: 1,
                    msg_control: cmsg_words.as_mut_ptr().cast(),
                    msg_controllen: cmsg_bytes_len,
                    msg_flags: 0,
                };

                // SAFETY: `sock_fd` is a live UnixStream, `iov` points to `dst`,
                // `cmsg_words` is `usize`-aligned and sized `cmsg_bytes_len`.
                let n = unsafe { recvmsg(sock_fd, &mut hdr, MSG_CMSG_CLOEXEC) };
                if n < 0 {
                    let err = io::Error::last_os_error();
                    if err.raw_os_error() == Some(EINTR) {
                        if at_msg_start
                            && !read_any
                            && shutdown.map(|f| f.load(Ordering::SeqCst)).unwrap_or(false)
                        {
                            return Err(DbusError::Io(err));
                        }
                        continue;
                    }
                    return Err(DbusError::Io(err));
                }
                if n == 0 {
                    return Err(DbusError::Io(io::Error::new(
                        io::ErrorKind::UnexpectedEof,
                        "unexpected EOF reading D-Bus message",
                    )));
                }

                // Always harvest and wrap EVERY received FD in `OwnedFd` BEFORE
                // checking error flags so zero FDs can leak on error or discard!
                let cmsg_slice = unsafe {
                    core::slice::from_raw_parts(
                        cmsg_words.as_ptr().cast::<u8>(),
                        hdr.msg_controllen.min(cmsg_bytes_len),
                    )
                };
                let mut offset = 0usize;
                while offset + size_of::<CmsgHdr>() <= cmsg_slice.len() {
                    // SAFETY: `offset + size_of::<CmsgHdr>() <= cmsg_slice.len()`.
                    let chdr: CmsgHdr = unsafe {
                        core::ptr::read_unaligned(
                            cmsg_slice.as_ptr().add(offset).cast::<CmsgHdr>(),
                        )
                    };
                    if chdr.cmsg_len < size_of::<CmsgHdr>()
                        || offset + chdr.cmsg_len > cmsg_slice.len()
                    {
                        break;
                    }
                    if chdr.cmsg_level == SOL_SOCKET && chdr.cmsg_type == SCM_RIGHTS {
                        let data_start = offset + cmsg_align(size_of::<CmsgHdr>());
                        let data_end = offset + chdr.cmsg_len;
                        let mut pos = data_start;
                        while pos + size_of::<c_int>() <= data_end {
                            // SAFETY: `pos + size_of::<c_int>() <= data_end <= cmsg_slice.len()`.
                            let fd: c_int = unsafe {
                                core::ptr::read_unaligned(
                                    cmsg_slice.as_ptr().add(pos).cast::<c_int>(),
                                )
                            };
                            if fd >= 0 {
                                // SAFETY: Kernel transferred ownership of this freshly-received FD
                                // with `MSG_CMSG_CLOEXEC` atomically applied.
                                let owned = unsafe { OwnedFd::from_raw_fd(fd) };
                                if let Some(ref mut fd_vec) = fds {
                                    if fd_vec.len() < MAX_UNIX_FDS {
                                        fd_vec.push(owned);
                                    } else {
                                        // Drop excess FD immediately and record error after frame finishes.
                                        drop(owned);
                                        if cmsg_err.is_none() {
                                            *cmsg_err = Some(DbusError::Protocol(format!(
                                                "received UNIX FDs exceeding limit {MAX_UNIX_FDS}"
                                            )));
                                        }
                                    }
                                } else {
                                    drop(owned);
                                }
                            }
                            pos += size_of::<c_int>();
                        }
                    }
                    let step = cmsg_align(chdr.cmsg_len);
                    if step == 0 {
                        break;
                    }
                    offset = match offset.checked_add(step) {
                        Some(next) => next,
                        None => break,
                    };
                }

                if (hdr.msg_flags & MSG_CTRUNC) != 0 && fds.is_some() && cmsg_err.is_none() {
                    *cmsg_err = Some(DbusError::Protocol(
                        "SCM_RIGHTS control message truncated (MSG_CTRUNC)".into(),
                    ));
                }

                let read_len = n as usize;
                if read_len > dst.len() {
                    return Err(DbusError::Framing(
                        "recvmsg returned more bytes than buffer".into(),
                    ));
                }
                read_any = true;
                dst = &mut dst[read_len..];
            }
            Ok(())
        }
    }

    pub fn read_message_with_fds(stream: &mut UnixStream) -> Result<DbusMessage, DbusError> {
        let mut reader = UnixFdReader(stream);
        outcome_into_message(read_frame_checked(&mut reader, None, |_| BodyDecision::Decode)?)
    }

    pub fn read_message_with_fds_checked<F>(
        stream: &mut UnixStream,
        shutdown: Option<&AtomicBool>,
        precheck: F,
    ) -> Result<RecvOutcome, DbusError>
    where
        F: FnMut(&ParsedHeader) -> BodyDecision,
    {
        let mut reader = UnixFdReader(stream);
        read_frame_checked(&mut reader, shutdown, precheck)
    }

    /// Sends a framed D-Bus message together with `SCM_RIGHTS` file descriptors (tests/mock only).
    #[cfg(any(test, feature = "mock"))]
    pub fn write_message_with_fds(
        stream: &mut UnixStream,
        msg: &DbusMessage,
        raw_fds: &[RawFd],
    ) -> Result<(), DbusError> {
        use std::io::Write;
        if raw_fds.len() > MAX_UNIX_FDS {
            return Err(DbusError::Protocol("too many UNIX FDs to send".into()));
        }
        let bytes = msg.marshal()?;
        if raw_fds.is_empty() {
            stream.write_all(&bytes)?;
            stream.flush()?;
            return Ok(());
        }

        let data_len = raw_fds.len() * size_of::<c_int>();
        let space = cmsg_space(data_len);
        let mut cmsg_words = vec![0usize; (space + size_of::<usize>() - 1) / size_of::<usize>()];
        let cmsg_ptr = cmsg_words.as_mut_ptr().cast::<u8>();
        let chdr = CmsgHdr {
            cmsg_len: cmsg_len(data_len),
            cmsg_level: SOL_SOCKET,
            cmsg_type: SCM_RIGHTS,
        };
        // SAFETY: `cmsg_words` is `usize`-aligned and sized `>= cmsg_space(data_len)`.
        unsafe {
            core::ptr::write_unaligned(cmsg_ptr.cast::<CmsgHdr>(), chdr);
            let data_ptr = cmsg_ptr.add(cmsg_align(size_of::<CmsgHdr>()));
            for (i, &fd) in raw_fds.iter().enumerate() {
                core::ptr::write_unaligned(
                    data_ptr.add(i * size_of::<c_int>()).cast::<c_int>(),
                    fd as c_int,
                );
            }
        }

        let mut iov = IoVec {
            iov_base: bytes.as_ptr() as *mut c_void,
            iov_len: bytes.len(),
        };
        let hdr = MsgHdr {
            msg_name: core::ptr::null_mut(),
            msg_namelen: 0,
            msg_iov: &mut iov,
            msg_iovlen: 1,
            msg_control: cmsg_ptr.cast(),
            msg_controllen: space,
            msg_flags: 0,
        };

        let sock_fd = stream.as_raw_fd();
        let sent = loop {
            // SAFETY: valid socket fd, iovec pointing to `bytes`, and properly
            // formatted `SCM_RIGHTS` control message.
            let n = unsafe { sendmsg(sock_fd, &hdr, 0) };
            if n < 0 {
                let err = io::Error::last_os_error();
                if err.raw_os_error() == Some(EINTR) {
                    continue;
                }
                return Err(DbusError::Io(err));
            }
            break n as usize;
        };
        if sent < bytes.len() {
            stream.write_all(&bytes[sent..])?;
        }
        stream.flush()?;
        Ok(())
    }
}

/// Reads a framed D-Bus message from a `UnixStream`, using `recvmsg` + `SCM_RIGHTS`
/// (`MSG_CMSG_CLOEXEC`) on Linux when UNIX FD passing was negotiated.
pub fn read_message_unix(
    stream: &mut UnixStream,
    unix_fd_negotiated: bool,
) -> Result<DbusMessage, DbusError> {
    #[cfg(all(target_os = "linux", target_pointer_width = "64"))]
    if unix_fd_negotiated {
        return unix_fd_io::read_message_with_fds(stream);
    }
    #[cfg(not(all(target_os = "linux", target_pointer_width = "64")))]
    let _ = unix_fd_negotiated;
    read_message(stream)
}

/// Reads a framed D-Bus message from a `UnixStream` with header pre-checking and
/// stream-aligned draining of oversized/malformed/rejected frames.
pub fn read_message_unix_checked<F>(
    stream: &mut UnixStream,
    unix_fd_negotiated: bool,
    shutdown: Option<&AtomicBool>,
    precheck: F,
) -> Result<RecvOutcome, DbusError>
where
    F: FnMut(&ParsedHeader) -> BodyDecision,
{
    #[cfg(all(target_os = "linux", target_pointer_width = "64"))]
    if unix_fd_negotiated {
        return unix_fd_io::read_message_with_fds_checked(stream, shutdown, precheck);
    }
    #[cfg(not(all(target_os = "linux", target_pointer_width = "64")))]
    let _ = unix_fd_negotiated;
    let mut reader = PlainReader(stream);
    read_frame_checked(&mut reader, shutdown, precheck)
}

#[cfg(all(target_os = "linux", target_pointer_width = "64", any(test, feature = "mock")))]
pub use unix_fd_io::write_message_with_fds;

// ============================================================================
// SASL EXTERNAL Authentication & UNIX Socket Transport (path + abstract)
// ============================================================================

extern "C" {
    fn geteuid() -> u32;
}

/// Returns the current process effective UID.
pub fn effective_uid() -> u32 {
    // SAFETY: POSIX `geteuid()` is always safe and cannot fail.
    unsafe { geteuid() }
}

/// Hex-encodes the decimal ASCII representation of `uid` as required by D-Bus SASL `EXTERNAL`.
pub fn sasl_uid_hex(uid: u32) -> String {
    let dec = uid.to_string();
    let mut out = String::with_capacity(dec.len() * 2);
    for b in dec.as_bytes() {
        out.push_str(&format!("{b:02x}"));
    }
    out
}

/// Decodes a hex-encoded ASCII UID from SASL `EXTERNAL <hex>`.
pub fn decode_sasl_uid_hex(hex: &str) -> Result<u32, DbusError> {
    if hex.is_empty() || !hex.len().is_multiple_of(2) {
        return Err(DbusError::Auth(format!("invalid SASL hex UID: '{hex}'")));
    }
    let mut ascii = Vec::with_capacity(hex.len() / 2);
    let b = hex.as_bytes();
    for i in (0..b.len()).step_by(2) {
        let hi = hex_nibble(b[i])?;
        let lo = hex_nibble(b[i + 1])?;
        ascii.push((hi << 4) | lo);
    }
    let s = std::str::from_utf8(&ascii)
        .map_err(|_| DbusError::Auth("non-UTF8 SASL UID".into()))?;
    s.parse::<u32>()
        .map_err(|_| DbusError::Auth(format!("non-numeric SASL UID '{s}'")))
}

fn hex_nibble(c: u8) -> Result<u8, DbusError> {
    match c {
        b'0'..=b'9' => Ok(c - b'0'),
        b'a'..=b'f' => Ok(c - b'a' + 10),
        b'A'..=b'F' => Ok(c - b'A' + 10),
        _ => Err(DbusError::Auth(format!("invalid hex char 0x{c:02x}"))),
    }
}

fn read_crlf_line<R: Read>(r: &mut R) -> Result<String, DbusError> {
    let mut line = Vec::with_capacity(128);
    let mut b = [0u8; 1];
    loop {
        r.read_exact(&mut b)?;
        line.push(b[0]);
        if line.len() >= 2 && line[line.len() - 2] == b'\r' && line[line.len() - 1] == b'\n' {
            line.truncate(line.len() - 2);
            return String::from_utf8(line)
                .map_err(|_| DbusError::Auth("non-UTF8 SASL line".into()));
        }
        if line.len() > 4096 {
            return Err(DbusError::Auth("SASL line too long".into()));
        }
    }
}

/// Result of client-side SASL `EXTERNAL` handshake.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SaslClientResult {
    pub server_guid: String,
    pub unix_fd_negotiated: bool,
}

/// Client-side D-Bus SASL `EXTERNAL` handshake over a connected UNIX socket.
/// When `negotiate_unix_fd` is `true` (used by the control connection so
/// `org.freedesktop.DBus.GetConnectionCredentials` can return `ProcessFD` via
/// `SCM_RIGHTS`), sends `NEGOTIATE_UNIX_FD` and records whether the server
/// replied `AGREE_UNIX_FD`. When `false` (used by the main service connection),
/// omits `NEGOTIATE_UNIX_FD` so `dbus-daemon` itself rejects FD-bearing messages
/// before they ever reach the daemon.
pub fn sasl_client_authenticate<S: Read + Write>(
    stream: &mut S,
    uid: u32,
    negotiate_unix_fd: bool,
) -> Result<SaslClientResult, DbusError> {
    let hex_uid = sasl_uid_hex(uid);
    let auth_cmd = format!("\0AUTH EXTERNAL {hex_uid}\r\n");
    stream.write_all(auth_cmd.as_bytes())?;
    stream.flush()?;

    let resp = read_crlf_line(stream)?;
    let Some(guid) = resp.strip_prefix("OK ") else {
        return Err(DbusError::Auth(format!(
            "SASL EXTERNAL rejected by server: {resp}"
        )));
    };
    let server_guid = guid.trim().to_string();
    if server_guid.is_empty() {
        return Err(DbusError::Auth("empty server GUID in SASL OK".into()));
    }

    let unix_fd_negotiated = if negotiate_unix_fd {
        stream.write_all(b"NEGOTIATE_UNIX_FD\r\n")?;
        stream.flush()?;
        let fd_resp = read_crlf_line(stream)?;
        if fd_resp == "AGREE_UNIX_FD" {
            true
        } else if fd_resp.starts_with("ERROR") {
            false
        } else {
            return Err(DbusError::Auth(format!(
                "unexpected NEGOTIATE_UNIX_FD response: {fd_resp}"
            )));
        }
    } else {
        false
    };

    stream.write_all(b"BEGIN\r\n")?;
    stream.flush()?;
    Ok(SaslClientResult {
        server_guid,
        unix_fd_negotiated,
    })
}

/// Server-side D-Bus SASL `EXTERNAL` handshake (used by test broker).
#[cfg(any(test, feature = "mock"))]
pub fn sasl_server_authenticate<S: Read + Write>(
    stream: &mut S,
    server_guid: &str,
) -> Result<Option<u32>, DbusError> {
    let mut nul = [0u8; 1];
    stream.read_exact(&mut nul)?;
    if nul[0] != 0 {
        return Err(DbusError::Auth(format!(
            "expected leading NUL byte, got 0x{:02x}",
            nul[0]
        )));
    }

    let mut authed = false;
    let mut client_uid = None;
    let mut awaiting_data = false;

    loop {
        let line = read_crlf_line(stream)?;
        if awaiting_data {
            awaiting_data = false;
            if let Some(hex) = line.strip_prefix("DATA ") {
                client_uid = Some(decode_sasl_uid_hex(hex.trim())?);
                authed = true;
                stream.write_all(format!("OK {server_guid}\r\n").as_bytes())?;
                stream.flush()?;
            } else {
                stream.write_all(b"REJECTED EXTERNAL\r\n")?;
                stream.flush()?;
            }
            continue;
        }

        if let Some(rest) = line.strip_prefix("AUTH EXTERNAL") {
            let trimmed = rest.trim();
            if trimmed.is_empty() {
                awaiting_data = true;
                stream.write_all(b"DATA\r\n")?;
                stream.flush()?;
            } else {
                client_uid = Some(decode_sasl_uid_hex(trimmed)?);
                authed = true;
                stream.write_all(format!("OK {server_guid}\r\n").as_bytes())?;
                stream.flush()?;
            }
        } else if line == "NEGOTIATE_UNIX_FD" {
            stream.write_all(b"ERROR \"unix fd passing not negotiated\"\r\n")?;
            stream.flush()?;
        } else if line == "BEGIN" {
            if !authed {
                return Err(DbusError::Auth("BEGIN before authentication".into()));
            }
            return Ok(client_uid);
        } else if line == "CANCEL" {
            authed = false;
            stream.write_all(b"REJECTED EXTERNAL\r\n")?;
            stream.flush()?;
        } else {
            stream.write_all(b"ERROR \"unsupported SASL command\"\r\n")?;
            stream.flush()?;
        }
    }
}

/// Parsed D-Bus UNIX socket address (`unix:path=...` or `unix:abstract=...`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DbusAddress {
    UnixPath(PathBuf),
    UnixAbstract(String),
}

impl DbusAddress {
    /// Resolves the default system bus address from `DBUS_SYSTEM_BUS_ADDRESS`
    /// or falls back to `unix:path=/run/dbus/system_bus_socket`.
    pub fn system_default() -> Result<Self, DbusError> {
        if let Ok(addr) = std::env::var("DBUS_SYSTEM_BUS_ADDRESS") {
            if !addr.trim().is_empty() {
                return Self::parse(&addr);
            }
        }
        Ok(DbusAddress::UnixPath(PathBuf::from(DEFAULT_SYSTEM_BUS_PATH)))
    }

    /// Parses a standard D-Bus address string such as
    /// `unix:path=/run/dbus/system_bus_socket` or `unix:abstract=/tmp/dbus-abc,guid=1234`.
    pub fn parse(addr: &str) -> Result<Self, DbusError> {
        for entry in addr.split(';') {
            let entry = entry.trim();
            if entry.is_empty() {
                continue;
            }
            let Some(params) = entry.strip_prefix("unix:") else {
                continue;
            };
            for kv in params.split(',') {
                if let Some(p) = kv.strip_prefix("path=") {
                    return Ok(DbusAddress::UnixPath(PathBuf::from(percent_unescape(p)?)));
                }
                if let Some(a) = kv.strip_prefix("abstract=") {
                    return Ok(DbusAddress::UnixAbstract(percent_unescape(a)?));
                }
            }
        }
        if addr.starts_with('/') {
            return Ok(DbusAddress::UnixPath(PathBuf::from(addr)));
        }
        Err(DbusError::Protocol(format!(
            "unsupported D-Bus address: '{addr}'"
        )))
    }

    /// Connects a `UnixStream` to this D-Bus address (supports Linux abstract sockets).
    pub fn connect(&self) -> Result<UnixStream, DbusError> {
        match self {
            DbusAddress::UnixPath(p) => Ok(UnixStream::connect(p)?),
            DbusAddress::UnixAbstract(name) => connect_abstract_socket(name),
        }
    }

    /// Binds a `UnixListener` at this D-Bus address (supports Linux abstract sockets).
    #[cfg(any(test, feature = "mock"))]
    pub fn bind(&self) -> Result<UnixListener, DbusError> {
        match self {
            DbusAddress::UnixPath(p) => {
                let _ = std::fs::remove_file(p);
                Ok(UnixListener::bind(p)?)
            }
            DbusAddress::UnixAbstract(name) => bind_abstract_socket(name),
        }
    }
}

#[cfg(target_os = "linux")]
fn connect_abstract_socket(name: &str) -> Result<UnixStream, DbusError> {
    use std::os::linux::net::SocketAddrExt;
    use std::os::unix::net::SocketAddr;
    let addr = SocketAddr::from_abstract_name(name.as_bytes())
        .map_err(|e| DbusError::Protocol(format!("invalid abstract socket name: {e}")))?;
    Ok(UnixStream::connect_addr(&addr)?)
}

#[cfg(not(target_os = "linux"))]
fn connect_abstract_socket(name: &str) -> Result<UnixStream, DbusError> {
    Err(DbusError::Protocol(format!(
        "abstract UNIX sockets (unix:abstract={name}) are Linux-only"
    )))
}

#[cfg(all(target_os = "linux", any(test, feature = "mock")))]
fn bind_abstract_socket(name: &str) -> Result<UnixListener, DbusError> {
    use std::os::linux::net::SocketAddrExt;
    use std::os::unix::net::SocketAddr;
    let addr = SocketAddr::from_abstract_name(name.as_bytes())
        .map_err(|e| DbusError::Protocol(format!("invalid abstract socket name: {e}")))?;
    Ok(UnixListener::bind_addr(&addr)?)
}

#[cfg(all(not(target_os = "linux"), any(test, feature = "mock")))]
fn bind_abstract_socket(name: &str) -> Result<UnixListener, DbusError> {
    Err(DbusError::Protocol(format!(
        "abstract UNIX sockets (unix:abstract={name}) are Linux-only"
    )))
}

fn percent_unescape(s: &str) -> Result<String, DbusError> {
    let bytes = s.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' {
            if i + 2 >= bytes.len() {
                return Err(DbusError::Protocol(format!(
                    "truncated percent-escape in address '{s}'"
                )));
            }
            let hi = hex_nibble(bytes[i + 1])?;
            let lo = hex_nibble(bytes[i + 2])?;
            out.push((hi << 4) | lo);
            i += 3;
        } else {
            out.push(bytes[i]);
            i += 1;
        }
    }
    String::from_utf8(out).map_err(|_| DbusError::Protocol("invalid UTF-8 in address".into()))
}

/// Thread-safe D-Bus outgoing message writer with atomic non-zero serial allocation.
///
/// Once any socket write or flush fails (including after a partial write or timeout),
/// the writer latches `failed = true`, shuts down both halves of the socket so the
/// reader thread wakes immediately, and refuses all subsequent writes without touching
/// the socket (preventing mid-frame stream corruption).
#[derive(Clone)]
pub struct DbusWriter {
    stream: Arc<Mutex<UnixStream>>,
    next_serial: Arc<AtomicU32>,
    failed: Arc<AtomicBool>,
}

impl DbusWriter {
    pub fn new(stream: UnixStream, start_serial: u32) -> Self {
        Self {
            stream: Arc::new(Mutex::new(stream)),
            next_serial: Arc::new(AtomicU32::new(start_serial.max(1))),
            failed: Arc::new(AtomicBool::new(false)),
        }
    }

    pub fn is_failed(&self) -> bool {
        self.failed.load(Ordering::Acquire)
    }

    pub fn alloc_serial(&self) -> u32 {
        loop {
            let cur = self.next_serial.fetch_add(1, Ordering::SeqCst);
            if cur != 0 {
                return cur;
            }
        }
    }

    pub fn send(&self, msg: &DbusMessage) -> Result<(), DbusError> {
        if self.failed.load(Ordering::Acquire) {
            return Err(DbusError::Io(io::Error::new(
                io::ErrorKind::BrokenPipe,
                "D-Bus writer already failed",
            )));
        }
        let bytes = msg.marshal()?;
        let mut guard = self
            .stream
            .lock()
            .map_err(|_| DbusError::Protocol("D-Bus writer mutex poisoned".into()))?;
        if self.failed.load(Ordering::Acquire) {
            return Err(DbusError::Io(io::Error::new(
                io::ErrorKind::BrokenPipe,
                "D-Bus writer already failed",
            )));
        }
        if let Err(err) = guard.write_all(&bytes).and_then(|()| guard.flush()) {
            self.failed.store(true, Ordering::Release);
            let _ = guard.shutdown(std::net::Shutdown::Both);
            return Err(DbusError::Io(err));
        }
        Ok(())
    }
}

/// Internal classification for `call_control_once` failures.
enum ControlCallError {
    NonRetryable(DbusError),
    Retryable(DbusError),
}

impl ControlCallError {
    fn into_error(self) -> DbusError {
        match self {
            ControlCallError::NonRetryable(e) | ControlCallError::Retryable(e) => e,
        }
    }
}

/// High-level synchronous D-Bus client connection (handles SASL + `Hello` + serials).
pub struct DbusConnection {
    stream: UnixStream,
    next_serial: u32,
    pub unique_name: String,
    pub server_guid: String,
    pub unix_fd_negotiated: bool,
    buffered_signals: Vec<DbusMessage>,
    reconnect_target: Option<(DbusAddress, u32, bool)>,
    io_timeout: Option<Duration>,
}

impl DbusConnection {
    /// Connects to `addr`, performs SASL `EXTERNAL` as current effective UID,
    /// negotiates UNIX FD passing, and calls `org.freedesktop.DBus.Hello`.
    pub fn connect(addr: &DbusAddress) -> Result<Self, DbusError> {
        Self::connect_with_options(addr, effective_uid(), true)
    }

    /// Connects to `addr` as current effective UID WITHOUT negotiating UNIX FD
    /// passing (used by the main service connection so `dbus-daemon` rejects
    /// FD-bearing messages before they reach the daemon).
    pub fn connect_without_unix_fd(addr: &DbusAddress) -> Result<Self, DbusError> {
        Self::connect_with_options(addr, effective_uid(), false)
    }

    /// Connects to `addr` authenticating with `uid` (tests use this to simulate
    /// multiple UIDs against `MockDbusBroker`).
    pub fn connect_with_uid(addr: &DbusAddress, uid: u32) -> Result<Self, DbusError> {
        Self::connect_with_options(addr, uid, true)
    }

    /// Connects to `addr` authenticating with `uid` and explicit `negotiate_unix_fd`.
    pub fn connect_with_options(
        addr: &DbusAddress,
        uid: u32,
        negotiate_unix_fd: bool,
    ) -> Result<Self, DbusError> {
        let stream = addr.connect()?;
        let mut conn = Self::connect_stream_with_options(stream, uid, negotiate_unix_fd)?;
        conn.reconnect_target = Some((addr.clone(), uid, negotiate_unix_fd));
        Ok(conn)
    }

    /// Performs SASL `EXTERNAL` + `NEGOTIATE_UNIX_FD` + `Hello` over an already-connected `UnixStream`.
    pub fn connect_stream(stream: UnixStream, uid: u32) -> Result<Self, DbusError> {
        Self::connect_stream_with_options(stream, uid, true)
    }

    /// Performs SASL `EXTERNAL` + `Hello` WITHOUT `NEGOTIATE_UNIX_FD` over an already-connected `UnixStream`.
    pub fn connect_stream_without_unix_fd(
        stream: UnixStream,
        uid: u32,
    ) -> Result<Self, DbusError> {
        Self::connect_stream_with_options(stream, uid, false)
    }

    /// Performs SASL `EXTERNAL` (with optional `NEGOTIATE_UNIX_FD`) + `Hello` over an
    /// already-connected `UnixStream`.
    pub fn connect_stream_with_options(
        mut stream: UnixStream,
        uid: u32,
        negotiate_unix_fd: bool,
    ) -> Result<Self, DbusError> {
        let _ = stream.set_write_timeout(Some(Duration::from_secs(10)));
        let sasl = sasl_client_authenticate(&mut stream, uid, negotiate_unix_fd)?;
        let mut conn = Self {
            stream,
            next_serial: 1,
            unique_name: String::new(),
            server_guid: sasl.server_guid,
            unix_fd_negotiated: sasl.unix_fd_negotiated,
            buffered_signals: Vec::new(),
            reconnect_target: None,
            io_timeout: None,
        };
        let reply = conn
            .call_control_once(
                DBUS_SERVICE_DBUS,
                DBUS_PATH_DBUS,
                DBUS_INTERFACE_DBUS,
                "Hello",
                vec![],
            )
            .map_err(ControlCallError::into_error)?;
        let unique = reply
            .body
            .first()
            .and_then(DbusValue::as_str)
            .ok_or_else(|| DbusError::Protocol("Hello reply missing unique name string".into()))?
            .to_string();
        conn.unique_name = unique;
        Ok(conn)
    }

    pub fn set_io_timeouts(&mut self, timeout: Option<Duration>) -> io::Result<()> {
        self.io_timeout = timeout;
        self.stream.set_read_timeout(timeout)?;
        self.stream.set_write_timeout(timeout)
    }

    /// Drops the current socket and opens a fresh authenticated connection to
    /// the stored `DbusAddress` (re-applying configured I/O timeouts).
    pub fn reconnect(&mut self) -> Result<(), DbusError> {
        let Some((addr, uid, negotiate_unix_fd)) = self.reconnect_target.clone() else {
            return Err(DbusError::Protocol(
                "cannot reconnect stream-only D-Bus connection".into(),
            ));
        };
        let timeout = self.io_timeout;
        let mut fresh = Self::connect_with_options(&addr, uid, negotiate_unix_fd)?;
        if timeout.is_some() {
            let _ = fresh.set_io_timeouts(timeout);
        }
        *self = fresh;
        Ok(())
    }

    pub fn next_serial(&mut self) -> u32 {
        let s = self.next_serial;
        self.next_serial = self.next_serial.wrapping_add(1).max(1);
        s
    }

    pub fn split_writer(&self) -> Result<DbusWriter, DbusError> {
        let cloned = self.stream.try_clone()?;
        // Reserve a high starting serial space so writer serials cannot collide
        // with setup calls already sent on `self`.
        Ok(DbusWriter::new(cloned, self.next_serial.max(100)))
    }

    pub fn send(&mut self, msg: &DbusMessage) -> Result<(), DbusError> {
        write_message(&mut self.stream, msg)
    }

    pub fn recv(&mut self) -> Result<DbusMessage, DbusError> {
        if !self.buffered_signals.is_empty() {
            return Ok(self.buffered_signals.remove(0));
        }
        read_message_unix(&mut self.stream, self.unix_fd_negotiated)
    }

    /// Reads the next message with header pre-checking and stream-aligned draining.
    pub fn recv_checked<F>(&mut self, precheck: F) -> Result<RecvOutcome, DbusError>
    where
        F: FnMut(&ParsedHeader) -> BodyDecision,
    {
        self.recv_checked_internal(None, precheck)
    }

    /// Like [`Self::recv_checked`], returning `Err(DbusError::Io(Interrupted))` if
    /// `shutdown` becomes `true` while waiting for the first byte of a message.
    pub fn recv_checked_interruptible<F>(
        &mut self,
        shutdown: &AtomicBool,
        precheck: F,
    ) -> Result<RecvOutcome, DbusError>
    where
        F: FnMut(&ParsedHeader) -> BodyDecision,
    {
        self.recv_checked_internal(Some(shutdown), precheck)
    }

    fn recv_checked_internal<F>(
        &mut self,
        shutdown: Option<&AtomicBool>,
        mut precheck: F,
    ) -> Result<RecvOutcome, DbusError>
    where
        F: FnMut(&ParsedHeader) -> BodyDecision,
    {
        if !self.buffered_signals.is_empty() {
            let msg = self.buffered_signals.remove(0);
            let hdr = ParsedHeader {
                msg_type: msg.msg_type,
                flags: msg.flags,
                serial: msg.serial,
                path: msg.path.clone(),
                interface: msg.interface.clone(),
                member: msg.member.clone(),
                error_name: msg.error_name.clone(),
                reply_serial: msg.reply_serial,
                destination: msg.destination.clone(),
                sender: msg.sender.clone(),
                signature: {
                    let s = msg.body_signature();
                    if s.is_empty() { None } else { Some(s) }
                },
                unix_fds: msg.unix_fds,
            };
            return match precheck(&hdr) {
                BodyDecision::Decode => Ok(RecvOutcome::Message(msg)),
                BodyDecision::DiscardSilent => Ok(RecvOutcome::Discarded),
                BodyDecision::Reject {
                    error_name,
                    message,
                } => Ok(RecvOutcome::Rejected {
                    serial: Some(msg.serial),
                    sender: msg.sender,
                    flags: msg.flags,
                    error_name,
                    detail: message,
                }),
            };
        }
        read_message_unix_checked(&mut self.stream, self.unix_fd_negotiated, shutdown, precheck)
    }

    /// Sends a `METHOD_CALL` to `org.freedesktop.DBus` on a dedicated control
    /// connection, discarding every message that is NOT a `MethodReturn` or `Error`
    /// with `reply_serial == expected_serial` and `sender == Some("org.freedesktop.DBus")`.
    ///
    /// Never buffers signals, drains oversized/malformed frames cleanly while
    /// closing any attached FDs, returns `Err` immediately (without waiting or
    /// reconnecting) if the matched `org.freedesktop.DBus` reply fails to decode,
    /// enforces [`MAX_CONTROL_SKIP`], and automatically reconnects + retries once
    /// on transport/framing/skip-overflow errors when a reconnect address was recorded.
    pub fn call_control(
        &mut self,
        destination: &str,
        path: &str,
        interface: &str,
        member: &str,
        body: Vec<DbusValue>,
    ) -> Result<DbusMessage, DbusError> {
        match self.call_control_once(destination, path, interface, member, body.clone()) {
            Ok(reply) => Ok(reply),
            Err(ControlCallError::NonRetryable(err)) => Err(err),
            Err(ControlCallError::Retryable(err)) => {
                if self.reconnect_target.is_some() {
                    self.reconnect()?;
                    self.call_control_once(destination, path, interface, member, body)
                        .map_err(ControlCallError::into_error)
                } else {
                    Err(err)
                }
            }
        }
    }

    fn call_control_once(
        &mut self,
        destination: &str,
        path: &str,
        interface: &str,
        member: &str,
        body: Vec<DbusValue>,
    ) -> Result<DbusMessage, ControlCallError> {
        // Never keep stale buffered signals on the control connection.
        self.buffered_signals.clear();

        let serial = self.next_serial();
        let msg = DbusMessage::method_call(serial, destination, path, interface, member, body);
        write_message(&mut self.stream, &msg).map_err(ControlCallError::Retryable)?;

        let mut skipped = 0usize;
        loop {
            let mut matched_awaited_reply = false;
            let outcome = read_message_unix_checked(
                &mut self.stream,
                self.unix_fd_negotiated,
                None,
                |hdr| {
                    let is_reply_type = matches!(
                        hdr.msg_type,
                        MessageType::MethodReturn | MessageType::Error
                    );
                    if is_reply_type
                        && hdr.reply_serial == Some(serial)
                        && hdr.sender.as_deref() == Some(DBUS_SERVICE_DBUS)
                    {
                        matched_awaited_reply = true;
                        BodyDecision::Decode
                    } else {
                        BodyDecision::DiscardSilent
                    }
                },
            )
            .map_err(ControlCallError::Retryable)?;

            match outcome {
                RecvOutcome::Message(incoming) => match incoming.msg_type {
                    MessageType::MethodReturn => return Ok(incoming),
                    MessageType::Error => {
                        let name = incoming
                            .error_name
                            .unwrap_or_else(|| "org.freedesktop.DBus.Error.Failed".to_string());
                        let message = incoming
                            .body
                            .first()
                            .and_then(DbusValue::as_str)
                            .unwrap_or("")
                            .to_string();
                        return Err(ControlCallError::NonRetryable(DbusError::RemoteError {
                            name,
                            message,
                        }));
                    }
                    _ => {}
                },
                RecvOutcome::Rejected { detail, .. } if matched_awaited_reply => {
                    return Err(ControlCallError::NonRetryable(DbusError::Protocol(
                        format!("failed to decode org.freedesktop.DBus reply: {detail}"),
                    )));
                }
                RecvOutcome::Discarded | RecvOutcome::Rejected { .. } => {
                    skipped += 1;
                    if skipped > MAX_CONTROL_SKIP {
                        return Err(ControlCallError::Retryable(DbusError::Protocol(format!(
                            "control bus exceeded max skipped messages ({MAX_CONTROL_SKIP})"
                        ))));
                    }
                }
            }
        }
    }

    /// Sends a `METHOD_CALL` and blocks until the matching `METHOD_RETURN` or `ERROR`
    /// arrives (buffering up to `MAX_BUFFERED_SIGNALS` interleaved signals).
    /// Returns the decoded `DbusMessage` carrying any received `OwnedFd`s.
    pub fn call(
        &mut self,
        destination: &str,
        path: &str,
        interface: &str,
        member: &str,
        body: Vec<DbusValue>,
    ) -> Result<DbusMessage, DbusError> {
        let serial = self.next_serial();
        let msg = DbusMessage::method_call(serial, destination, path, interface, member, body);
        write_message(&mut self.stream, &msg)?;

        loop {
            let incoming = read_message_unix(&mut self.stream, self.unix_fd_negotiated)?;
            if incoming.reply_serial == Some(serial) {
                match incoming.msg_type {
                    MessageType::MethodReturn => return Ok(incoming),
                    MessageType::Error => {
                        let name = incoming
                            .error_name
                            .unwrap_or_else(|| "org.freedesktop.DBus.Error.Failed".to_string());
                        let message = incoming
                            .body
                            .first()
                            .and_then(DbusValue::as_str)
                            .unwrap_or("")
                            .to_string();
                        return Err(DbusError::RemoteError { name, message });
                    }
                    _ => {}
                }
            } else {
                if self.buffered_signals.len() >= MAX_BUFFERED_SIGNALS {
                    return Err(DbusError::Protocol(
                        "signal buffer overflow awaiting reply".into(),
                    ));
                }
                self.buffered_signals.push(incoming);
            }
        }
    }

    /// Sends `org.freedesktop.DBus.RequestName` asynchronously and returns its
    /// allocated request serial so the main checked service loop can handle the
    /// reply without buffering any interleaved traffic.
    pub fn send_request_name(&mut self, name: &str, flags: u32) -> Result<u32, DbusError> {
        let serial = self.next_serial();
        let msg = DbusMessage::method_call(
            serial,
            DBUS_SERVICE_DBUS,
            DBUS_PATH_DBUS,
            DBUS_INTERFACE_DBUS,
            "RequestName",
            vec![
                DbusValue::String(name.to_string()),
                DbusValue::Uint32(flags),
            ],
        );
        write_message(&mut self.stream, &msg)?;
        Ok(serial)
    }

    /// Requests a well-known bus name via `org.freedesktop.DBus.RequestName`
    /// using the checked/draining control reader.
    pub fn request_name(&mut self, name: &str, flags: u32) -> Result<u32, DbusError> {
        let reply = self
            .call_control_once(
                DBUS_SERVICE_DBUS,
                DBUS_PATH_DBUS,
                DBUS_INTERFACE_DBUS,
                "RequestName",
                vec![
                    DbusValue::String(name.to_string()),
                    DbusValue::Uint32(flags),
                ],
            )
            .map_err(ControlCallError::into_error)?;
        reply
            .body
            .first()
            .and_then(DbusValue::as_u32)
            .ok_or_else(|| DbusError::Protocol("RequestName reply missing uint32".into()))
    }

    /// Installs a D-Bus match rule via `org.freedesktop.DBus.AddMatch`
    /// using the checked/draining control reader.
    pub fn add_match(&mut self, rule: &str) -> Result<(), DbusError> {
        self.call_control_once(
            DBUS_SERVICE_DBUS,
            DBUS_PATH_DBUS,
            DBUS_INTERFACE_DBUS,
            "AddMatch",
            vec![DbusValue::String(rule.to_string())],
        )
        .map_err(ControlCallError::into_error)?;
        Ok(())
    }

    /// Reads the next signal (returning buffered signals first).
    pub fn next_signal(&mut self) -> Result<DbusMessage, DbusError> {
        loop {
            let m = self.recv()?;
            if m.msg_type == MessageType::Signal {
                return Ok(m);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrip_all_types_and_exact_alignment_padding() {
        let body = vec![
            DbusValue::Byte(0xAB),
            DbusValue::Uint16(0xBEEF),
            DbusValue::Int16(-1234),
            DbusValue::Uint32(0xDEAD_C0DE),
            DbusValue::Boolean(true),
            DbusValue::Int32(-42),
            DbusValue::Int64(-9_876_543_210),
            DbusValue::Uint64(0x0123_4567_89AB_CDEF),
            DbusValue::Double(3.141592653589793),
            DbusValue::String("Apple Touch ID".to_string()),
            DbusValue::ObjectPath("/io/rouge/Biometrics".to_string()),
            DbusValue::Signature("a{sv}ob".to_string()),
            DbusValue::dict_sv(vec![
                ("sensor-present".into(), DbusValue::Boolean(true)),
                ("capacity".into(), DbusValue::Uint32(3)),
            ]),
            DbusValue::Array {
                elem_sig: "(ssu)".into(),
                items: vec![DbusValue::Struct(vec![
                    DbusValue::String("0123456789abcdef0123456789abcdef".into()),
                    DbusValue::String("Right Index".into()),
                    DbusValue::Uint32(7),
                ])],
            },
            DbusValue::Byte(1),
            DbusValue::dict_sv(vec![]),
            DbusValue::Uint32(77),
        ];

        let mut msg = DbusMessage::method_call(
            42,
            "io.rouge.Biometrics",
            "/io/rouge/Biometrics",
            "io.rouge.Biometrics",
            "Status",
            body,
        );
        msg.sender = Some(":1.99".to_string());

        let wire = msg.marshal().expect("marshal failed");
        let decoded = DbusMessage::unmarshal(&wire).expect("unmarshal failed");
        assert_eq!(decoded.msg_type, msg.msg_type);
        assert_eq!(decoded.flags, msg.flags);
        assert_eq!(decoded.serial, msg.serial);
        assert_eq!(decoded.path, msg.path);
        assert_eq!(decoded.interface, msg.interface);
        assert_eq!(decoded.member, msg.member);
        assert_eq!(decoded.destination, msg.destination);
        assert_eq!(decoded.sender, msg.sender);
        assert_eq!(decoded.unix_fds, msg.unix_fds);
        assert_eq!(decoded.body, msg.body);
        assert!(decoded.fds.is_empty());
    }

    #[test]
    fn unix_fd_wire_encode_decode_and_bounds_checks() {
        let fd_a: OwnedFd = std::fs::File::open("/dev/null").unwrap().into();
        let fd_b: OwnedFd = std::fs::File::open("/dev/null").unwrap().into();

        let body = vec![
            DbusValue::Byte(7), // forces 4-byte alignment padding before `h`
            DbusValue::dict_sv(vec![
                ("UnixUserID".into(), DbusValue::Uint32(1000)),
                ("ProcessFD".into(), DbusValue::UnixFd(0)),
            ]),
            DbusValue::UnixFd(1),
        ];
        let mut msg = DbusMessage::method_return(5, 4, Some(":1.2"), body);
        msg.unix_fds = Some(2);
        let wire = msg.marshal().expect("marshal with UnixFd failed");
        assert_eq!(msg.body_signature(), "ya{sv}h");

        // Decoding without FDs must fail (FD count mismatch).
        assert!(DbusMessage::unmarshal(&wire).is_err());

        // Decoding with exact 2 FDs succeeds and preserves indices + OwnedFds.
        let decoded = DbusMessage::unmarshal_with_fds(&wire, vec![fd_a, fd_b]).unwrap();
        assert_eq!(decoded.unix_fds, Some(2));
        assert_eq!(decoded.fds.len(), 2);
        assert_eq!(decoded.body[2], DbusValue::UnixFd(1));
        assert_eq!(decoded.body[2].as_unix_fd(), Some(1));

        // Out-of-bounds UnixFd index must be rejected even if HDR_UNIX_FDS matches fds.len().
        let mut oob = DbusMessage::method_return(6, 5, Some(":1.2"), vec![DbusValue::UnixFd(1)]);
        oob.unix_fds = Some(1);
        let oob_wire = oob.marshal().unwrap();
        let fd_one: OwnedFd = std::fs::File::open("/dev/null").unwrap().into();
        assert!(DbusMessage::unmarshal_with_fds(&oob_wire, vec![fd_one]).is_err());
    }

    #[test]
    fn sasl_negotiates_unix_fd_when_agreed_and_falls_back_on_error() {
        let (mut c1, mut s1) = UnixStream::pair().unwrap();
        let h1 = std::thread::spawn(move || {
            let mut nul = [0u8; 1];
            s1.read_exact(&mut nul).unwrap();
            assert_eq!(nul[0], 0);
            let auth = read_crlf_line(&mut s1).unwrap();
            assert!(auth.starts_with("AUTH EXTERNAL "));
            s1.write_all(b"OK 0123456789abcdef\r\n").unwrap();
            assert_eq!(read_crlf_line(&mut s1).unwrap(), "NEGOTIATE_UNIX_FD");
            s1.write_all(b"AGREE_UNIX_FD\r\n").unwrap();
            assert_eq!(read_crlf_line(&mut s1).unwrap(), "BEGIN");
        });
        let res = sasl_client_authenticate(&mut c1, 851, true).unwrap();
        assert_eq!(res.server_guid, "0123456789abcdef");
        assert!(res.unix_fd_negotiated);
        h1.join().unwrap();

        let (mut c2, mut s2) = UnixStream::pair().unwrap();
        let h2 = std::thread::spawn(move || {
            let uid = sasl_server_authenticate(&mut s2, "fedcba9876543210").unwrap();
            assert_eq!(uid, Some(851));
        });
        let res2 = sasl_client_authenticate(&mut c2, 851, true).unwrap();
        assert_eq!(res2.server_guid, "fedcba9876543210");
        assert!(!res2.unix_fd_negotiated);
        h2.join().unwrap();
    }

    #[test]
    fn n7_connect_stream_without_unix_fd_skips_negotiate_unix_fd_while_control_negotiates() {
        // Main service connection: AUTH EXTERNAL -> OK -> BEGIN directly (NO NEGOTIATE_UNIX_FD).
        let (c_main, mut s_main) = UnixStream::pair().unwrap();
        let h_main = std::thread::spawn(move || {
            let mut nul = [0u8; 1];
            s_main.read_exact(&mut nul).unwrap();
            assert_eq!(nul[0], 0);
            assert!(read_crlf_line(&mut s_main).unwrap().starts_with("AUTH EXTERNAL "));
            s_main.write_all(b"OK 1111222233334444\r\n").unwrap();
            assert_eq!(
                read_crlf_line(&mut s_main).unwrap(),
                "BEGIN",
                "main connection must go straight from OK to BEGIN without NEGOTIATE_UNIX_FD"
            );
            let hello = read_message(&mut s_main).unwrap();
            assert_eq!(hello.member.as_deref(), Some("Hello"));
            let mut rep = DbusMessage::method_return(
                1,
                hello.serial,
                Some(":1.40"),
                vec![DbusValue::String(":1.40".into())],
            );
            rep.sender = Some(DBUS_SERVICE_DBUS.into());
            write_message(&mut s_main, &rep).unwrap();
        });
        let main_conn = DbusConnection::connect_stream_without_unix_fd(c_main, 851).unwrap();
        assert!(!main_conn.unix_fd_negotiated);
        assert_eq!(main_conn.unique_name, ":1.40");
        h_main.join().unwrap();

        // Control connection: AUTH EXTERNAL -> OK -> NEGOTIATE_UNIX_FD -> AGREE_UNIX_FD -> BEGIN.
        let (c_ctrl, mut s_ctrl) = UnixStream::pair().unwrap();
        let h_ctrl = std::thread::spawn(move || {
            let mut nul = [0u8; 1];
            s_ctrl.read_exact(&mut nul).unwrap();
            assert_eq!(nul[0], 0);
            assert!(read_crlf_line(&mut s_ctrl).unwrap().starts_with("AUTH EXTERNAL "));
            s_ctrl.write_all(b"OK 5555666677778888\r\n").unwrap();
            assert_eq!(read_crlf_line(&mut s_ctrl).unwrap(), "NEGOTIATE_UNIX_FD");
            s_ctrl.write_all(b"AGREE_UNIX_FD\r\n").unwrap();
            assert_eq!(read_crlf_line(&mut s_ctrl).unwrap(), "BEGIN");
            let hello = read_message(&mut s_ctrl).unwrap();
            assert_eq!(hello.member.as_deref(), Some("Hello"));
            let mut rep = DbusMessage::method_return(
                1,
                hello.serial,
                Some(":1.41"),
                vec![DbusValue::String(":1.41".into())],
            );
            rep.sender = Some(DBUS_SERVICE_DBUS.into());
            write_message(&mut s_ctrl, &rep).unwrap();
        });
        let ctrl_conn = DbusConnection::connect_stream(c_ctrl, 851).unwrap();
        assert!(ctrl_conn.unix_fd_negotiated);
        assert_eq!(ctrl_conn.unique_name, ":1.41");
        h_ctrl.join().unwrap();
    }

    #[test]
    fn n6_a3_dbus_writer_latches_failed_shuts_down_socket_and_refuses_subsequent_writes() {
        let (writer_sock, mut peer_sock) = UnixStream::pair().unwrap();
        let writer = DbusWriter::new(writer_sock, 1);
        assert!(!writer.is_failed());

        // Shut down peer read end so the writer's next write fails with EPIPE.
        peer_sock.shutdown(std::net::Shutdown::Read).unwrap();

        let msg = DbusMessage::signal(
            writer.alloc_serial(),
            "/io/rouge/Biometrics",
            "io.rouge.Biometrics",
            "EnrollDone",
            vec![DbusValue::String("completed".into()), DbusValue::String(String::new())],
        );
        let first_err = writer
            .send(&msg)
            .expect_err("write to closed peer read end must fail");
        assert!(matches!(first_err, DbusError::Io(_)));
        assert!(writer.is_failed(), "writer must latch failed=true after I/O error");

        // Subsequent writes are refused immediately without touching the socket.
        let second_err = writer
            .send(&msg)
            .expect_err("subsequent write after failure must be refused");
        assert!(
            matches!(second_err, DbusError::Io(ref e) if e.kind() == io::ErrorKind::BrokenPipe && e.to_string().contains("already failed")),
            "expected latched BrokenPipe error, got {second_err:?}"
        );

        // Peer write end also observes shutdown because DbusWriter called Shutdown::Both.
        assert!(peer_sock.write_all(b"x").is_err());
    }

    #[test]
    fn n11_fixed_size_integer_array_600_unix_group_ids_decodes_as_one_value() {
        let group_ids: Vec<DbusValue> = (1000..1600u32).map(DbusValue::Uint32).collect();
        let mut msg = DbusMessage::method_return(
            8,
            7,
            Some(":1.9"),
            vec![DbusValue::dict_sv(vec![
                ("UnixUserID".into(), DbusValue::Uint32(1000)),
                (
                    "UnixGroupIDs".into(),
                    DbusValue::Array {
                        elem_sig: "u".into(),
                        items: group_ids,
                    },
                ),
            ])],
        );
        msg.sender = Some(DBUS_SERVICE_DBUS.into());
        let wire = msg.marshal().unwrap();

        // 600 group IDs exceed MAX_DECODED_VALUES (512), but `au` must count as 1 value.
        let decoded = DbusMessage::unmarshal(&wire)
            .expect("GetConnectionCredentials reply with 600 UnixGroupIDs must decode cleanly");
        let entries = decoded.body[0].as_array().unwrap();
        let mut found_uid = None;
        let mut found_groups = None;
        for item in entries {
            if let DbusValue::DictEntry(k, v) = item {
                if let (Some(key), DbusValue::Variant(inner)) = (k.as_str(), v.as_ref()) {
                    match key {
                        "UnixUserID" => found_uid = inner.as_u32(),
                        "UnixGroupIDs" => {
                            found_groups = inner.as_array().map(|a| {
                                a.iter().filter_map(DbusValue::as_u32).collect::<Vec<_>>()
                            });
                        }
                        _ => {}
                    }
                }
            }
        }
        assert_eq!(found_uid, Some(1000));
        let groups = found_groups.expect("missing UnixGroupIDs");
        assert_eq!(groups.len(), 600);
        assert_eq!(groups[0], 1000);
        assert_eq!(groups[599], 1599);

        // MAX_ARRAY_ITEMS (4096) is still enforced on fixed-size scalar arrays during unmarshal.
        let template = DbusMessage::method_return(
            9,
            8,
            Some(":1.9"),
            vec![DbusValue::Array {
                elem_sig: "u".into(),
                items: vec![DbusValue::Uint32(0)],
            }],
        );
        let wire_tpl = template.marshal().unwrap();
        let old_len = u32::from_le_bytes([wire_tpl[4], wire_tpl[5], wire_tpl[6], wire_tpl[7]]) as usize;
        let mut too_many_wire = wire_tpl[..wire_tpl.len() - old_len].to_vec();
        let over_items = MAX_ARRAY_ITEMS + 1;
        let arr_byte_len = (over_items * 4) as u32;
        let mut body = arr_byte_len.to_le_bytes().to_vec();
        body.resize(4 + arr_byte_len as usize, 0u8);
        too_many_wire[4..8].copy_from_slice(&(body.len() as u32).to_le_bytes());
        too_many_wire.extend_from_slice(&body);
        assert!(
            matches!(
                DbusMessage::unmarshal(&too_many_wire),
                Err(DbusError::Protocol(ref m)) if m.contains("maximum item count")
            ),
            "4097-item `au` array must be rejected by MAX_ARRAY_ITEMS"
        );
    }

    #[cfg(all(target_os = "linux", target_pointer_width = "64"))]
    #[test]
    fn scm_rights_passes_fd_over_real_unix_stream_pair_with_cloexec() {
        use std::os::unix::io::AsRawFd;

        const F_GETFD: core::ffi::c_int = 1;
        const FD_CLOEXEC: core::ffi::c_int = 1;
        extern "C" {
            fn fcntl(fd: core::ffi::c_int, cmd: core::ffi::c_int, ...) -> core::ffi::c_int;
        }

        let (mut sender_sock, mut receiver_sock) = UnixStream::pair().unwrap();
        let (mut pipe_w, pipe_r) = UnixStream::pair().unwrap();
        pipe_w.write_all(b"ping-fd").unwrap();

        let mut msg = DbusMessage::method_return(
            11,
            10,
            Some(":1.7"),
            vec![DbusValue::dict_sv(vec![
                ("UnixUserID".into(), DbusValue::Uint32(1000)),
                ("ProcessFD".into(), DbusValue::UnixFd(0)),
            ])],
        );
        msg.unix_fds = Some(1);

        let send_handle = std::thread::spawn(move || {
            write_message_with_fds(&mut sender_sock, &msg, &[pipe_r.as_raw_fd()]).unwrap();
            // Also send a second message immediately after with 0 FDs to confirm framing boundary.
            let msg2 = DbusMessage::method_return(
                12,
                11,
                Some(":1.7"),
                vec![DbusValue::String("after-fd".into())],
            );
            write_message(&mut sender_sock, &msg2).unwrap();
        });

        let recvd = read_message_unix(&mut receiver_sock, true).unwrap();
        assert_eq!(recvd.serial, 11);
        assert_eq!(recvd.unix_fds, Some(1));
        assert_eq!(recvd.fds.len(), 1);

        // Verify MSG_CMSG_CLOEXEC atomically set FD_CLOEXEC on the received FD.
        let fd_flags = unsafe { fcntl(recvd.fds[0].as_raw_fd(), F_GETFD) };
        assert!(fd_flags >= 0);
        assert_ne!(fd_flags & FD_CLOEXEC, 0, "received FD must have FD_CLOEXEC");

        // Verify the received FD actually reads from the transferred socket!
        let mut transferred = UnixStream::from(recvd.fds.into_iter().next().unwrap());
        let mut payload = [0u8; 7];
        transferred.read_exact(&mut payload).unwrap();
        assert_eq!(&payload, b"ping-fd");

        // Verify the back-to-back second message framed cleanly with 0 FDs.
        let recvd2 = read_message_unix(&mut receiver_sock, true).unwrap();
        assert_eq!(recvd2.serial, 12);
        assert!(recvd2.fds.is_empty());
        assert_eq!(recvd2.body[0].as_str(), Some("after-fd"));

        send_handle.join().unwrap();
    }

    #[test]
    fn rejects_nonzero_padding_and_oversized_messages() {
        let msg = DbusMessage::method_call(
            1,
            "io.rouge.Biometrics",
            "/io/rouge/Biometrics",
            "io.rouge.Biometrics",
            "Status",
            vec![DbusValue::Byte(1), DbusValue::Uint32(2)],
        );
        let mut wire = msg.marshal().unwrap();
        // Body starts at 8-byte boundary; byte 0 is 1, bytes 1..4 are zero padding before u32.
        let body_len = u32::from_le_bytes([wire[4], wire[5], wire[6], wire[7]]) as usize;
        let body_start = wire.len() - body_len;
        wire[body_start + 1] = 0xFF;
        assert!(DbusMessage::unmarshal(&wire).is_err());

        // Reject unix fds > 0 on non-fd-passing connection
        let mut fd_msg = DbusMessage::method_call(
            2,
            "io.rouge.Biometrics",
            "/io/rouge/Biometrics",
            "io.rouge.Biometrics",
            "Status",
            vec![],
        );
        fd_msg.unix_fds = Some(1);
        let fd_wire = fd_msg.marshal().unwrap();
        assert!(DbusMessage::unmarshal(&fd_wire).is_err());
    }

    #[test]
    fn validates_object_paths_and_addresses() {
        assert!(validate_object_path("/io/rouge/Biometrics").is_ok());
        assert!(validate_object_path("/").is_ok());
        assert!(validate_object_path("io/rouge").is_err());
        assert!(validate_object_path("/io/rouge/").is_err());
        assert!(validate_object_path("/io//rouge").is_err());

        assert_eq!(
            DbusAddress::parse("unix:path=/run/dbus/system_bus_socket").unwrap(),
            DbusAddress::UnixPath(PathBuf::from("/run/dbus/system_bus_socket"))
        );
        assert_eq!(
            DbusAddress::parse("unix:abstract=/tmp/dbus-test,guid=1234").unwrap(),
            DbusAddress::UnixAbstract("/tmp/dbus-test".into())
        );
        assert!(DbusAddress::parse("tcp:host=127.0.0.1,port=1234").is_err());
    }

    #[test]
    fn byte_array_counts_as_one_value_and_roundtrips_4kib_security_label() {
        let label_bytes = vec![b's'; 4096];
        let mut msg = DbusMessage::method_return(
            7,
            6,
            Some(":1.9"),
            vec![DbusValue::dict_sv(vec![
                ("UnixUserID".into(), DbusValue::Uint32(1000)),
                (
                    "LinuxSecurityLabel".into(),
                    DbusValue::ByteArray(label_bytes.clone()),
                ),
            ])],
        );
        msg.sender = Some(DBUS_SERVICE_DBUS.into());
        let wire = msg.marshal().unwrap();
        let decoded = DbusMessage::unmarshal(&wire).expect("4 KiB ay must not hit MAX_DECODED_VALUES");
        let entries = decoded.body[0].as_array().unwrap();
        let mut found_uid = None;
        let mut found_label = None;
        for item in entries {
            if let DbusValue::DictEntry(k, v) = item {
                if let (Some(key), DbusValue::Variant(inner)) = (k.as_str(), v.as_ref()) {
                    match key {
                        "UnixUserID" => found_uid = inner.as_u32(),
                        "LinuxSecurityLabel" => found_label = inner.as_bytes().map(|b| b.to_vec()),
                        _ => {}
                    }
                }
            }
        }
        assert_eq!(found_uid, Some(1000));
        assert_eq!(found_label, Some(label_bytes));
    }

    #[test]
    fn call_control_ignores_spoofed_reply_with_different_body_and_fails_immediately_on_decode_error()
    {
        use std::time::{Instant, SystemTime, UNIX_EPOCH};

        fn broker_hello(s: &mut UnixStream) {
            let mut nul = [0u8; 1];
            s.read_exact(&mut nul).unwrap();
            assert!(read_crlf_line(s).unwrap().starts_with("AUTH EXTERNAL "));
            s.write_all(b"OK 00112233445566778899aabbccddeeff\r\n")
                .unwrap();
            assert_eq!(read_crlf_line(s).unwrap(), "NEGOTIATE_UNIX_FD");
            s.write_all(b"AGREE_UNIX_FD\r\n").unwrap();
            assert_eq!(read_crlf_line(s).unwrap(), "BEGIN");
            let hello = read_message(s).unwrap();
            let mut rep = DbusMessage::method_return(
                1,
                hello.serial,
                Some(":1.9"),
                vec![DbusValue::String(":1.9".into())],
            );
            rep.sender = Some(DBUS_SERVICE_DBUS.into());
            write_message(s, &rep).unwrap();
        }

        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let sock_path = std::env::temp_dir().join(format!(
            "rouge-bio-ctrl-decode-{}-{nanos}.sock",
            std::process::id()
        ));
        let _ = std::fs::remove_file(&sock_path);
        let listener = UnixListener::bind(&sock_path).unwrap();
        let addr = DbusAddress::UnixPath(sock_path.clone());
        let accept_count = Arc::new(AtomicU32::new(0));
        let th_accepts = Arc::clone(&accept_count);

        let server = std::thread::spawn(move || {
            let (mut s, _) = listener.accept().unwrap();
            th_accepts.fetch_add(1, Ordering::SeqCst);
            broker_hello(&mut s);

            // Call 1: Spoofed reply (wrong sender) carries "spoofed"; real reply carries "real-broker".
            let c1 = read_message(&mut s).unwrap();
            let mut spoof = DbusMessage::method_return(
                2,
                c1.serial,
                Some(":1.9"),
                vec![DbusValue::String("spoofed".into())],
            );
            spoof.sender = Some(":1.66".into());
            write_message(&mut s, &spoof).unwrap();

            let mut real = DbusMessage::method_return(
                3,
                c1.serial,
                Some(":1.9"),
                vec![DbusValue::String("real-broker".into())],
            );
            real.sender = Some(DBUS_SERVICE_DBUS.into());
            write_message(&mut s, &real).unwrap();

            // Call 2: Genuine org.freedesktop.DBus reply with 600 strings in `as` (> MAX_DECODED_VALUES).
            // Must return Err immediately without waiting for timeout or reconnecting!
            let c2 = read_message(&mut s).unwrap();
            let mut bad = DbusMessage::method_return(
                4,
                c2.serial,
                Some(":1.9"),
                vec![DbusValue::Array {
                    elem_sig: "s".into(),
                    items: (0..600u32)
                        .map(|i| DbusValue::String(format!("g{i}")))
                        .collect(),
                }],
            );
            bad.sender = Some(DBUS_SERVICE_DBUS.into());
            write_message(&mut s, &bad).unwrap();

            // Keep socket open briefly so a buggy client waiting on timeout would stall.
            std::thread::sleep(Duration::from_millis(600));
            drop(s);
        });

        let mut conn = DbusConnection::connect_with_uid(&addr, 851).unwrap();
        conn.set_io_timeouts(Some(Duration::from_secs(2))).unwrap();

        // Call 1: Must return the real org.freedesktop.DBus body, NOT "spoofed"!
        let rep = conn
            .call_control(
                DBUS_SERVICE_DBUS,
                DBUS_PATH_DBUS,
                DBUS_INTERFACE_DBUS,
                "GetNameOwner",
                vec![DbusValue::String("io.rouge.Biometrics".into())],
            )
            .unwrap();
        assert_eq!(rep.body[0].as_str(), Some("real-broker"));

        // Call 2: Genuine reply decode failure returns Err immediately (< 300 ms) with ZERO reconnect!
        let start = Instant::now();
        let err = conn
            .call_control(
                DBUS_SERVICE_DBUS,
                DBUS_PATH_DBUS,
                DBUS_INTERFACE_DBUS,
                "GetConnectionCredentials",
                vec![DbusValue::String(":1.10".into())],
            )
            .expect_err("over-cap genuine reply must fail immediately");
        let elapsed = start.elapsed();
        assert!(
            matches!(err, DbusError::Protocol(ref m) if m.contains("failed to decode org.freedesktop.DBus reply")),
            "expected immediate decode Protocol error, got {err:?}"
        );
        assert!(
            elapsed < Duration::from_millis(300),
            "control reply decode failure stalled for {elapsed:?}"
        );
        assert_eq!(
            accept_count.load(Ordering::SeqCst),
            1,
            "genuine reply decode failure must NOT trigger reconnect"
        );

        drop(conn);
        server.join().unwrap();
        let _ = std::fs::remove_file(&sock_path);
    }
}
