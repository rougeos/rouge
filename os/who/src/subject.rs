//! The shapes the service answers with (spec 32 section 1.2), shared by the
//! service and its clients. On the wire they are JSON objects with these
//! field names.
//!
//! Names are English and come with the id. When the system's messages are
//! localized (kit/docs/proposals/localization.md, sections 9.3 and 9.4), a
//! service sends a message id with values rather than prose: the place for
//! it is `Subject::name` for the fixed names this service makes up itself
//! ("Another person on this computer", "The system"), which would become a
//! message id such as `who.other-user`; an app's name comes from its desktop
//! file, which carries its own translations.

use serde_json::{json, Value};

/// What kind of thing a subject is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Kind {
    App,
    Environment,
    Desktop,
    System,
    OtherUser,
    Kernel,
    Gone,
    Unknown,
}

impl Kind {
    pub fn as_str(self) -> &'static str {
        match self {
            Kind::App => "app",
            Kind::Environment => "environment",
            Kind::Desktop => "desktop",
            Kind::System => "system",
            Kind::OtherUser => "other-user",
            Kind::Kernel => "kernel",
            Kind::Gone => "gone",
            Kind::Unknown => "unknown",
        }
    }
    pub fn parse(s: &str) -> Option<Kind> {
        Some(match s {
            "app" => Kind::App,
            "environment" => Kind::Environment,
            "desktop" => Kind::Desktop,
            "system" => Kind::System,
            "other-user" => Kind::OtherUser,
            "kernel" => Kind::Kernel,
            "gone" => Kind::Gone,
            "unknown" => Kind::Unknown,
            _ => return None,
        })
    }
}

/// A subject the user knows.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Subject {
    pub kind: Kind,
    /// The app id, the environment's id or the unit's name; None for another
    /// person, the kernel, a process that is gone, or one the rule does not know.
    pub id: Option<String>,
    /// A display name, in English (see the module's note on localization).
    pub name: String,
    /// An icon name (from the app's desktop file), or None.
    pub icon: Option<String>,
    /// One plain line for "more information": unit, executable, PIDs, as far
    /// as the caller may see them. Empty only for another person's process.
    pub detail: String,
}

impl Subject {
    pub fn to_json(&self) -> Value {
        json!({"kind": self.kind.as_str(), "id": self.id, "name": self.name, "icon": self.icon, "detail": self.detail})
    }
    /// Strict: every field is there with its type (`id` and `icon` a
    /// string or null).
    pub fn from_json(v: &Value) -> Option<Subject> {
        let s = |k: &str| v.get(k)?.as_str().map(str::to_string);
        let opt = |k: &str| -> Option<Option<String>> {
            match v.get(k) {
                None | Some(Value::Null) => Some(None),
                Some(Value::String(x)) => Some(Some(x.clone())),
                _ => None,
            }
        };
        Some(Subject { kind: Kind::parse(v.get("kind")?.as_str()?)?, id: opt("id")?, name: s("name")?, icon: opt("icon")?, detail: s("detail")? })
    }
}

/// One holder of a target: a subject, how it holds the target, and its
/// processes (only those of the caller's own user, or every one for a
/// system service; none for another person's).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Holder {
    pub subject: Subject,
    /// "open", "mapped", "working folder", "root folder", "listening",
    /// "connected", "lock (shared)", "lock (exclusive)", "mounted",
    /// "inhibits sleep", "delays sleep" (and so for shutdown, idle, ...),
    /// or "unexamined": the process may hold it, but could not be examined
    /// within its budget, or holds something of which it cannot be told
    /// whether it is the target or beneath it (spec 32 section 1.2).
    pub how: String,
    pub pids: Vec<i32>,
}

impl Holder {
    pub fn to_json(&self) -> Value {
        json!({"subject": self.subject.to_json(), "how": self.how, "pids": self.pids})
    }
    pub fn from_json(v: &Value) -> Option<Holder> {
        Some(Holder {
            subject: Subject::from_json(v.get("subject")?)?,
            how: v.get("how")?.as_str()?.to_string(),
            pids: v.get("pids")?.as_array()?.iter().map(|p| p.as_i64().filter(|p| *p > 0 && *p <= i32::MAX as i64).map(|p| p as i32)).collect::<Option<Vec<i32>>>()?,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn replies_are_read_strictly() {
        let good = json!({"subject": {"kind": "app", "id": "a.b", "name": "A", "icon": null, "detail": "x"}, "how": "open", "pids": [5]});
        assert!(Holder::from_json(&good).is_some());
        for bad in [
            json!({"subject": {"kind": "app", "id": "a.b", "name": "A", "icon": null, "detail": "x"}, "how": "open"}),
            json!({"subject": {"kind": "app", "id": 3, "name": "A", "icon": null, "detail": "x"}, "how": "open", "pids": []}),
            json!({"subject": {"kind": "nope", "name": "A", "detail": "x"}, "how": "open", "pids": []}),
            json!({"subject": {"kind": "app", "name": "A", "detail": "x"}, "how": "open", "pids": ["5"]}),
        ] {
            assert!(Holder::from_json(&bad).is_none(), "{bad}");
        }
        assert!(crate::client::parse_holders(&json!({})).is_err());
        assert!(crate::client::parse_holders(&json!({"holders": [{"how": "open"}]})).is_err());
        assert_eq!(crate::client::parse_holders(&json!({"holders": []})).unwrap(), vec![]);
    }
}

/// The transport protocol of a port.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Protocol {
    Tcp,
    Udp,
}

impl Protocol {
    pub fn as_str(self) -> &'static str {
        match self {
            Protocol::Tcp => "tcp",
            Protocol::Udp => "udp",
        }
    }
}
