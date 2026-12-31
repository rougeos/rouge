// SPDX-License-Identifier: GPL-3.0-only
//! Strictly typed Varlink wire protocol for `com.rougeos.Biometrics`.
//!
//! Modeled on `os/services/example/src/common.rs`:
//! - Objects only (no arrays, nulls, or primitive top-level values).
//! - Unknown fields, duplicate keys, `oneway`, and `upgrade` are rejected.
//! - `more: true` is permitted ONLY on `Verify` and `Enroll`.
//! - `uid == 0` and `uid == u32::MAX` are refused with `InvalidParameter` in every method.
//! - Zero generic `serde_json::Value` usage anywhere.
//! - Reply deserializers are compiled only under `test` / `feature = "mock"`.

use std::fmt;

use serde::de::{self, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};

/// Socket path for `rouge-apple-biometrics.socket` (mode 0600, root:root).
pub const SOCKET: &str = "/run/rouge-apple-biometrics/socket";

/// Varlink interface name.
pub const INTERFACE: &str = "com.rougeos.Biometrics";

/// Hard upper bound on any single Varlink call frame (bytes, excluding NUL).
pub const MESSAGE_MAX: usize = 4096;

/// Wire error name returned when `Verify` or `Enroll` is refused while the
/// laptop lid is closed or the lid state cannot be determined (fail-closed).
pub const LID_REFUSED_ERROR: &str = "Unavailable";

/// Parsed, validated incoming Varlink request.
#[derive(Debug, PartialEq, Eq)]
pub enum Request {
    Status,
    ListEnrolled { uid: u32 },
    Verify { uid: u32, more: bool },
    Enroll { uid: u32, label: String, more: bool },
    Delete { uid: u32, id: String },
    DeleteAll { uid: u32 },
}

/// Wire-level request parse/validation error.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProtocolError {
    InvalidParameter,
    MethodNotFound,
}

/// Empty parameter object `{}` (never `null`, never `[]`).
#[derive(Serialize, Debug, Default, PartialEq, Eq)]
pub struct NoParameters {}

#[cfg(any(test, feature = "mock"))]
impl<'de> Deserialize<'de> for NoParameters {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        struct V;
        impl<'de> Visitor<'de> for V {
            type Value = NoParameters;
            fn expecting(&self, f: &mut fmt::Formatter) -> fmt::Result {
                f.write_str("{}")
            }
            fn visit_map<A: MapAccess<'de>>(self, mut a: A) -> Result<NoParameters, A::Error> {
                match a.next_key::<String>()? {
                    None => Ok(NoParameters {}),
                    Some(k) => Err(de::Error::unknown_field(&k, &[])),
                }
            }
        }
        d.deserialize_map(V)
    }
}

/// Strict typed parameter object covering the scalar fields used across all
/// `com.rougeos.Biometrics` methods. Rejects arrays, nulls, duplicate keys,
/// and any unknown field immediately without walking nested attacker payloads.
#[derive(Default, Debug)]
struct RawParams {
    uid: Option<u32>,
    label: Option<String>,
    id: Option<String>,
}

impl<'de> Deserialize<'de> for RawParams {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        struct V;
        impl<'de> Visitor<'de> for V {
            type Value = RawParams;
            fn expecting(&self, f: &mut fmt::Formatter) -> fmt::Result {
                f.write_str("a parameter object")
            }
            fn visit_map<A: MapAccess<'de>>(self, mut a: A) -> Result<RawParams, A::Error> {
                let mut out = RawParams::default();
                while let Some(k) = a.next_key::<String>()? {
                    match k.as_str() {
                        "uid" if out.uid.is_none() => out.uid = Some(a.next_value::<u32>()?),
                        "label" if out.label.is_none() => {
                            out.label = Some(a.next_value::<String>()?)
                        }
                        "id" if out.id.is_none() => out.id = Some(a.next_value::<String>()?),
                        "uid" | "label" | "id" => {
                            return Err(de::Error::custom(format!("{k} twice")));
                        }
                        _ => return Err(de::Error::unknown_field(&k, &["uid", "label", "id"])),
                    }
                }
                Ok(out)
            }
        }
        d.deserialize_map(V)
    }
}

/// Top-level Varlink call object: `{"method": "...", "parameters": {...}, "more": bool}`.
/// Rejects `oneway`, `upgrade`, unknown keys, duplicate keys, arrays, and nulls.
#[derive(Debug)]
struct RawCall {
    method: String,
    parameters: RawParams,
    more: Option<bool>,
}

impl<'de> Deserialize<'de> for RawCall {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        struct V;
        impl<'de> Visitor<'de> for V {
            type Value = RawCall;
            fn expecting(&self, f: &mut fmt::Formatter) -> fmt::Result {
                f.write_str(r#"{"method": "...", "parameters": {...}}"#)
            }
            fn visit_map<A: MapAccess<'de>>(self, mut a: A) -> Result<RawCall, A::Error> {
                let mut method: Option<String> = None;
                let mut parameters: Option<RawParams> = None;
                let mut more: Option<bool> = None;
                while let Some(k) = a.next_key::<String>()? {
                    match k.as_str() {
                        "method" if method.is_none() => {
                            method = Some(a.next_value::<String>()?);
                        }
                        "parameters" if parameters.is_none() => {
                            parameters = Some(a.next_value::<RawParams>()?);
                        }
                        "more" if more.is_none() => {
                            more = Some(a.next_value::<bool>()?);
                        }
                        "method" | "parameters" | "more" => {
                            return Err(de::Error::custom(format!("{k} twice")));
                        }
                        _ => {
                            return Err(de::Error::unknown_field(
                                &k,
                                &["method", "parameters", "more"],
                            ));
                        }
                    }
                }
                Ok(RawCall {
                    method: method.ok_or_else(|| de::Error::missing_field("method"))?,
                    parameters: parameters.unwrap_or_default(),
                    more,
                })
            }
        }
        d.deserialize_map(V)
    }
}

/// Validates a required target user ID: `uid == 0` and `uid == u32::MAX` are
/// refused in every method.
fn require_user_uid(uid: Option<u32>) -> Result<u32, ProtocolError> {
    match uid {
        Some(u) if u != 0 && u != u32::MAX => Ok(u),
        _ => Err(ProtocolError::InvalidParameter),
    }
}

/// Parses and validates a raw JSON Varlink call frame into a typed [`Request`].
pub fn parse_call(bytes: &[u8]) -> Result<Request, ProtocolError> {
    let raw: RawCall = serde_json::from_slice(bytes).map_err(|_| ProtocolError::InvalidParameter)?;
    let more = raw.more.unwrap_or(false);
    let p = raw.parameters;

    match raw.method.as_str() {
        "com.rougeos.Biometrics.Status" => {
            if more || p.uid.is_some() || p.label.is_some() || p.id.is_some() {
                return Err(ProtocolError::InvalidParameter);
            }
            Ok(Request::Status)
        }
        "com.rougeos.Biometrics.ListEnrolled" => {
            if more || p.label.is_some() || p.id.is_some() {
                return Err(ProtocolError::InvalidParameter);
            }
            let uid = require_user_uid(p.uid)?;
            Ok(Request::ListEnrolled { uid })
        }
        "com.rougeos.Biometrics.Verify" => {
            if p.label.is_some() || p.id.is_some() {
                return Err(ProtocolError::InvalidParameter);
            }
            let uid = require_user_uid(p.uid)?;
            Ok(Request::Verify { uid, more })
        }
        "com.rougeos.Biometrics.Enroll" => {
            if p.id.is_some() {
                return Err(ProtocolError::InvalidParameter);
            }
            let uid = require_user_uid(p.uid)?;
            let label = p.label.ok_or(ProtocolError::InvalidParameter)?;
            Ok(Request::Enroll { uid, label, more })
        }
        "com.rougeos.Biometrics.Delete" => {
            if more || p.label.is_some() {
                return Err(ProtocolError::InvalidParameter);
            }
            let uid = require_user_uid(p.uid)?;
            let id = p.id.ok_or(ProtocolError::InvalidParameter)?;
            Ok(Request::Delete { uid, id })
        }
        "com.rougeos.Biometrics.DeleteAll" => {
            if more || p.label.is_some() || p.id.is_some() {
                return Err(ProtocolError::InvalidParameter);
            }
            let uid = require_user_uid(p.uid)?;
            Ok(Request::DeleteAll { uid })
        }
        _ => Err(ProtocolError::MethodNotFound),
    }
}

// ============================================================================
// Typed Varlink Reply Messages (Serialize; Deserialize under test/mock only)
// ============================================================================

#[derive(Serialize, Debug, PartialEq, Eq)]
#[cfg_attr(any(test, feature = "mock"), derive(Deserialize), serde(deny_unknown_fields))]
pub struct ErrorReply {
    pub error: String,
    pub parameters: NoParameters,
}

#[derive(Serialize, Debug, PartialEq, Eq)]
#[cfg_attr(any(test, feature = "mock"), derive(Deserialize), serde(deny_unknown_fields))]
pub struct EmptyReply {
    pub parameters: NoParameters,
}

#[derive(Serialize, Debug, PartialEq, Eq)]
#[cfg_attr(any(test, feature = "mock"), derive(Deserialize), serde(deny_unknown_fields))]
pub struct StatusParams {
    pub sensor_present: bool,
    pub enrolled_count: u32,
    pub busy: bool,
    pub locked_out: bool,
    pub lockout_after_boot: bool,
    pub lockout_failed_attempts: bool,
}

#[derive(Serialize, Debug, PartialEq, Eq)]
#[cfg_attr(any(test, feature = "mock"), derive(Deserialize), serde(deny_unknown_fields))]
pub struct StatusReply {
    pub parameters: StatusParams,
}

#[derive(Serialize, Debug, PartialEq, Eq)]
#[cfg_attr(any(test, feature = "mock"), derive(Deserialize), serde(deny_unknown_fields))]
pub struct FingerprintItem {
    pub id: String,
    pub label: String,
}

#[derive(Serialize, Debug, PartialEq, Eq)]
#[cfg_attr(any(test, feature = "mock"), derive(Deserialize), serde(deny_unknown_fields))]
pub struct ListEnrolledParams {
    pub uid: u32,
    pub fingerprints: Vec<FingerprintItem>,
}

#[derive(Serialize, Debug, PartialEq, Eq)]
#[cfg_attr(any(test, feature = "mock"), derive(Deserialize), serde(deny_unknown_fields))]
pub struct ListEnrolledReply {
    pub parameters: ListEnrolledParams,
}

#[derive(Serialize, Debug, PartialEq, Eq)]
#[cfg_attr(any(test, feature = "mock"), derive(Deserialize), serde(deny_unknown_fields))]
pub struct VerifyRetryParams {
    pub status: String,
    pub guidance: String,
}

#[derive(Serialize, Debug, PartialEq, Eq)]
#[cfg_attr(any(test, feature = "mock"), derive(Deserialize), serde(deny_unknown_fields))]
pub struct VerifyRetryReply {
    pub parameters: VerifyRetryParams,
    pub continues: bool,
}

#[derive(Serialize, Debug, PartialEq, Eq)]
#[cfg_attr(any(test, feature = "mock"), derive(Deserialize), serde(deny_unknown_fields))]
pub struct VerifyDoneParams {
    pub uid: u32,
    pub status: String,
    pub id: String,
    pub guidance: String,
}

#[derive(Serialize, Debug, PartialEq, Eq)]
#[cfg_attr(any(test, feature = "mock"), derive(Deserialize), serde(deny_unknown_fields))]
pub struct VerifyDoneReply {
    pub parameters: VerifyDoneParams,
}

#[derive(Serialize, Debug, PartialEq, Eq)]
#[cfg_attr(any(test, feature = "mock"), derive(Deserialize), serde(deny_unknown_fields))]
pub struct EnrollProgressParams {
    pub status: String,
    pub progress_percent: u32,
    pub stage: u32,
    pub stages_total: u32,
    pub guidance: String,
}

#[derive(Serialize, Debug, PartialEq, Eq)]
#[cfg_attr(any(test, feature = "mock"), derive(Deserialize), serde(deny_unknown_fields))]
pub struct EnrollProgressReply {
    pub parameters: EnrollProgressParams,
    pub continues: bool,
}

#[derive(Serialize, Debug, PartialEq, Eq)]
#[cfg_attr(any(test, feature = "mock"), derive(Deserialize), serde(deny_unknown_fields))]
pub struct EnrollDoneParams {
    pub uid: u32,
    pub status: String,
    pub id: String,
}

#[derive(Serialize, Debug, PartialEq, Eq)]
#[cfg_attr(any(test, feature = "mock"), derive(Deserialize), serde(deny_unknown_fields))]
pub struct EnrollDoneReply {
    pub parameters: EnrollDoneParams,
}

#[derive(Serialize, Debug, PartialEq, Eq)]
#[cfg_attr(any(test, feature = "mock"), derive(Deserialize), serde(deny_unknown_fields))]
pub struct DeleteAllParams {
    pub deleted: u32,
}

#[derive(Serialize, Debug, PartialEq, Eq)]
#[cfg_attr(any(test, feature = "mock"), derive(Deserialize), serde(deny_unknown_fields))]
pub struct DeleteAllReply {
    pub parameters: DeleteAllParams,
}

/// Formats a `com.rougeos.Biometrics.<name>` Varlink error reply.
pub fn error_json(name: &str) -> String {
    serde_json::to_string(&ErrorReply {
        error: format!("{INTERFACE}.{name}"),
        parameters: NoParameters {},
    })
    .expect("plain strings")
}

/// Formats a standard `org.varlink.service.MethodNotFound` error reply.
pub fn method_not_found_json() -> String {
    serde_json::to_string(&ErrorReply {
        error: "org.varlink.service.MethodNotFound".to_string(),
        parameters: NoParameters {},
    })
    .expect("plain strings")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn valid_calls_parse_strictly() {
        assert_eq!(
            parse_call(br#"{"method":"com.rougeos.Biometrics.Status"}"#),
            Ok(Request::Status)
        );
        assert_eq!(
            parse_call(br#"{"method":"com.rougeos.Biometrics.Status","parameters":{}}"#),
            Ok(Request::Status)
        );
        assert_eq!(
            parse_call(
                br#"{"parameters":{"uid":1000},"method":"com.rougeos.Biometrics.ListEnrolled"}"#
            ),
            Ok(Request::ListEnrolled { uid: 1000 })
        );
        assert_eq!(
            parse_call(
                br#"{"method":"com.rougeos.Biometrics.Verify","parameters":{"uid":1000},"more":true}"#
            ),
            Ok(Request::Verify {
                uid: 1000,
                more: true
            })
        );
        assert_eq!(
            parse_call(
                br#"{"method":"com.rougeos.Biometrics.Verify","parameters":{"uid":1000},"more":false}"#
            ),
            Ok(Request::Verify {
                uid: 1000,
                more: false
            })
        );
        assert_eq!(
            parse_call(
                br#"{"method":"com.rougeos.Biometrics.Enroll","parameters":{"uid":1000,"label":"Right Index"},"more":true}"#
            ),
            Ok(Request::Enroll {
                uid: 1000,
                label: "Right Index".into(),
                more: true
            })
        );
        assert_eq!(
            parse_call(
                br#"{"method":"com.rougeos.Biometrics.Delete","parameters":{"uid":1000,"id":"0123456789abcdef0123456789abcdef"}}"#
            ),
            Ok(Request::Delete {
                uid: 1000,
                id: "0123456789abcdef0123456789abcdef".into()
            })
        );
        assert_eq!(
            parse_call(
                br#"{"method":"com.rougeos.Biometrics.DeleteAll","parameters":{"uid":1000}}"#
            ),
            Ok(Request::DeleteAll { uid: 1000 })
        );
    }

    #[test]
    fn malformed_unknown_duplicate_uid_zero_and_disallowed_flags_are_rejected() {
        let invalid = [
            // Missing method / empty / non-object
            r#"{}"#,
            r#""#,
            r#"[]"#,
            r#"null"#,
            r#"["com.rougeos.Biometrics.Status",{}]"#,
            r#"{"method":7}"#,
            // uid == 0 and uid == u32::MAX refused in EVERY method
            r#"{"method":"com.rougeos.Biometrics.ListEnrolled","parameters":{"uid":0}}"#,
            r#"{"method":"com.rougeos.Biometrics.Verify","parameters":{"uid":0},"more":true}"#,
            r#"{"method":"com.rougeos.Biometrics.Enroll","parameters":{"uid":0,"label":"Index"},"more":true}"#,
            r#"{"method":"com.rougeos.Biometrics.Delete","parameters":{"uid":0,"id":"0123456789abcdef0123456789abcdef"}}"#,
            r#"{"method":"com.rougeos.Biometrics.DeleteAll","parameters":{"uid":0}}"#,
            r#"{"method":"com.rougeos.Biometrics.ListEnrolled","parameters":{"uid":4294967295}}"#,
            // Unknown fields & Varlink disallowed flags
            r#"{"error":"spoofed","parameters":{}}"#,
            r#"{"method":"com.rougeos.Biometrics.Status","parameters":{"extra":1}}"#,
            r#"{"method":"com.rougeos.Biometrics.Status","oneway":true}"#,
            r#"{"method":"com.rougeos.Biometrics.Status","upgrade":true}"#,
            r#"{"method":"com.rougeos.Biometrics.Verify","parameters":{"uid":1000},"oneway":true}"#,
            r#"{"method":"com.rougeos.Biometrics.Verify","parameters":{"uid":1000},"upgrade":true}"#,
            // `more: true` forbidden on non-streaming methods
            r#"{"method":"com.rougeos.Biometrics.Status","more":true}"#,
            r#"{"method":"com.rougeos.Biometrics.ListEnrolled","parameters":{"uid":1000},"more":true}"#,
            r#"{"method":"com.rougeos.Biometrics.Delete","parameters":{"uid":1000,"id":"00"},"more":true}"#,
            r#"{"method":"com.rougeos.Biometrics.DeleteAll","parameters":{"uid":1000},"more":true}"#,
            // Nulls and arrays for fields
            r#"{"method":"com.rougeos.Biometrics.Status","parameters":null}"#,
            r#"{"method":"com.rougeos.Biometrics.Status","parameters":[]}"#,
            r#"{"method":"com.rougeos.Biometrics.Verify","parameters":{"uid":1000},"more":null}"#,
            r#"{"method":"com.rougeos.Biometrics.Verify","parameters":{"uid":null}}"#,
            r#"{"method":"com.rougeos.Biometrics.Verify","parameters":{"uid":-1}}"#,
            r#"{"method":"com.rougeos.Biometrics.Verify","parameters":{"uid":4294967296}}"#,
            r#"{"method":"com.rougeos.Biometrics.Verify","parameters":{"uid":"1000"}}"#,
            // Duplicate keys (top-level & nested)
            r#"{"method":"com.rougeos.Biometrics.Status","method":"com.rougeos.Biometrics.Status"}"#,
            r#"{"method":"com.rougeos.Biometrics.Status","parameters":{},"parameters":{}}"#,
            r#"{"method":"com.rougeos.Biometrics.Verify","parameters":{"uid":1000},"more":true,"more":false}"#,
            r#"{"method":"com.rougeos.Biometrics.Verify","parameters":{"uid":1000,"uid":1001}}"#,
            r#"{"method":"com.rougeos.Biometrics.Enroll","parameters":{"uid":1000,"label":"a","label":"b"}}"#,
            r#"{"method":"com.rougeos.Biometrics.Delete","parameters":{"uid":1000,"id":"a","id":"b"}}"#,
            // Cross-method parameter bleed / missing required params
            r#"{"method":"com.rougeos.Biometrics.Status","parameters":{"uid":1000}}"#,
            r#"{"method":"com.rougeos.Biometrics.Verify","parameters":{}}"#,
            r#"{"method":"com.rougeos.Biometrics.Verify","parameters":{"uid":1000,"label":"x"}}"#,
            r#"{"method":"com.rougeos.Biometrics.Enroll","parameters":{"uid":1000}}"#,
            r#"{"method":"com.rougeos.Biometrics.Enroll","parameters":{"uid":1000,"label":"x","id":"y"}}"#,
            r#"{"method":"com.rougeos.Biometrics.Delete","parameters":{"uid":1000}}"#,
            r#"{"method":"com.rougeos.Biometrics.DeleteAll","parameters":{}}"#,
            // Trailing garbage
            r#"{"method":"com.rougeos.Biometrics.Status"} trailing"#,
        ];

        for case in invalid {
            assert_eq!(
                parse_call(case.as_bytes()),
                Err(ProtocolError::InvalidParameter),
                "case must fail with InvalidParameter: {case}"
            );
        }

        // Deeply nested attacker payloads fail immediately without recursion overflow.
        let deep_obj = format!(
            r#"{{"method":"com.rougeos.Biometrics.Status","parameters":{}1{}}}"#,
            r#"{"a":"#.repeat(2000),
            "}".repeat(2000)
        );
        assert_eq!(
            parse_call(deep_obj.as_bytes()),
            Err(ProtocolError::InvalidParameter)
        );
        let deep_arr = format!(
            r#"{{"x":{}1{}}}"#,
            "[".repeat(100_000),
            "]".repeat(100_000)
        );
        assert_eq!(
            parse_call(deep_arr.as_bytes()),
            Err(ProtocolError::InvalidParameter)
        );

        // Unknown method with well-formed envelope -> MethodNotFound.
        assert_eq!(
            parse_call(br#"{"method":"com.rougeos.Biometrics.DoesNotExist","parameters":{}}"#),
            Err(ProtocolError::MethodNotFound)
        );
        assert_eq!(
            parse_call(br#"{"method":"io.rouge.Biometrics.Status","parameters":{}}"#),
            Err(ProtocolError::MethodNotFound)
        );
    }

    #[test]
    fn verify_done_reply_has_no_redundant_matched_or_continues_field() {
        let done = VerifyDoneReply {
            parameters: VerifyDoneParams {
                uid: 1000,
                status: "matched".into(),
                id: "00000000000000000000000000000001".into(),
                guidance: "none".into(),
            },
        };
        let wire = serde_json::to_string(&done).unwrap();
        assert!(
            !wire.contains("\"matched\":"),
            "unexpected matched field: {wire}"
        );
        assert!(
            !wire.contains("\"continues\":"),
            "terminal reply must omit continues: {wire}"
        );
        assert!(
            !wire.contains("\"more\":"),
            "terminal reply must omit more: {wire}"
        );

        let retry = VerifyRetryReply {
            parameters: VerifyRetryParams {
                status: "retry".into(),
                guidance: "center".into(),
            },
            continues: true,
        };
        let retry_wire = serde_json::to_string(&retry).unwrap();
        assert!(retry_wire.contains("\"continues\":true"));
        assert!(!retry_wire.contains("\"matched\":"));
    }
}
