//! What both halves of the skeleton use: the socket's path, the messages
//! as types, and the MAC.

use hmac::{KeyInit, Mac};
use serde::{Deserialize, Serialize};

#[allow(dead_code)] // the system half is given its socket by systemd
pub const SOCKET: &str = "/run/rouge-example/socket";
pub const INTERFACE: &str = "org.rouge.Example";
/// A call or a reply: a call is under a hundred bytes, a reply about two
/// hundred (a 64-character MAC and its fields).
pub const MESSAGE_MAX: usize = 4096;
pub const SECRET_LEN: usize = 32;

/// A call, as Varlink writes it: `{"method": "...", "parameters": {}}`.
/// Nothing else is taken: no `oneway`, `more` or `upgrade` (one call per
/// connection, one reply), and no field this service does not know. Parsed
/// straight into this type, never into a generic JSON value, so nothing a
/// caller nests is walked.
#[derive(Deserialize, Debug)]
#[serde(deny_unknown_fields)]
#[allow(dead_code)] // the per-user half only makes calls
pub struct Call {
    pub method: String,
    #[serde(default)]
    #[allow(dead_code)]
    pub parameters: Option<NoParameters>,
}

/// The parameters of a call or a reply that has none: `{}` and only that.
#[derive(Deserialize, Serialize, Debug, Default, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct NoParameters {}

/// What `Count()` returns. `mac` is HMAC-SHA256, in hex, of the text
/// `"<uid>:<count>"` (decimal, no spaces) under the service's secret: proof
/// to whoever holds the secret that the service gave this count. A MAC, not
/// a signature: checking it needs the same secret.
#[derive(Deserialize, Serialize, Debug, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Counted {
    pub uid: u32,
    pub count: u64,
    pub class: String,
    pub mac: String,
}

#[derive(Deserialize, Serialize, Debug, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct CountReply {
    pub parameters: Counted,
}

#[derive(Deserialize, Serialize, Debug, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
#[allow(dead_code)] // the per-user half never gets one
pub struct EmptyReply {
    pub parameters: NoParameters,
}

/// An error, as Varlink writes it. The service names its errors; it never
/// puts what a caller sent into one.
#[derive(Deserialize, Serialize, Debug, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct ErrorReply {
    pub error: String,
    pub parameters: NoParameters,
}

/// The text a MAC is made over.
pub fn mac_text(uid: u32, count: u64) -> String {
    format!("{uid}:{count}")
}

pub fn mac(key: &[u8], text: &str) -> String {
    let mut m = <hmac::Hmac<sha2::Sha256> as KeyInit>::new_from_slice(key).expect("any key length");
    m.update(text.as_bytes());
    m.finalize().into_bytes().iter().map(|b| format!("{b:02x}")).collect()
}
