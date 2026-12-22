//! What a launch may carry to a running app, and who may send one (docs/proposals/app-lifetime.md,
//! section 4, "Who can call it, and what they can cause").
//!
//! A running app with an id owns that id as a name on the session bus and answers three calls:
//! activate (show the app), open (these files or folders) and activate an action (one the app's
//! declaration exports). Anything of the person's own session can make those calls. This file is
//! the whole of what decides whether one is acted on: plain functions from what is known of the
//! caller and of the call to an accepted launch or a refusal with its reason. It names no bus
//! library and does no input or output; the bus module (crates/backend-rune/src/launches.rs)
//! reads the caller's control group and the call's arguments, asks these functions, and answers
//! a refusal as an error with the refusal's name, before any of the app's code sees the call.
//!
//! The rules, in the order they are applied:
//!
//! 1. The caller is known: its process was read through a process descriptor the bus gave
//!    (`ProcessFD`), so a reused process number cannot pass. Else refused (`UnknownCaller`).
//! 2. The caller is the same user as the app. Else refused (`OtherUser`).
//! 3. The caller is not in a sandbox's control group (`app-flatpak-…`, the scope a sandboxed app
//!    and its bus proxy run in). Else refused (`Sandboxed`). The group is read, never the
//!    caller's executable: a sandboxed caller's bus connection is its proxy's.
//! 4. At most [`MAX_PER_SECOND`] calls in any second from one caller (its control group). Else
//!    refused (`TooFast`).
//! 5. The call's arguments are within bounds: an open carries at most [`MAX_URIS`] URIs of at
//!    most [`MAX_URI_BYTES`] bytes each, every one a local `file:` URI naming an absolute path,
//!    which is normalised (`.` and `..` resolved by text, nothing on disk read or followed); an
//!    action is one the app exports, with the input its declaration gives it. Else refused
//!    (`TooMany`, `TooLong`, `NotAFile`, `BadPath`, `UnknownAction`, `BadInput`).
//!
//! Identity only ever restricts here: nothing accepted grants the caller anything it could not
//! have had by starting the app itself.
//!
//! A second start of the app (`kit-react start`) that finds the name owned checks the owner
//! before it sends anything ([`check_owner`]): on a system whose image ships the app's unit, the
//! owner must run in that unit; elsewhere it must be the same user.

use std::collections::{HashMap, VecDeque};
use std::time::{Duration, Instant};

use serde::Serialize;

/// The most URIs one open may carry.
pub const MAX_URIS: usize = 64;
/// The longest URI an open may carry, in bytes, as sent (before its escapes are decoded).
pub const MAX_URI_BYTES: usize = 4096;
/// The longest text an action's input may be, in bytes.
pub const MAX_INPUT_BYTES: usize = 4096;
/// The most calls one caller may make in any second.
pub const MAX_PER_SECOND: usize = 10;
/// The longest an action's name may be, in bytes.
pub const MAX_ACTION_NAME_BYTES: usize = 255;

/// A launch the app is told of, once accepted: the `launch` event (docs/protocol.md).
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
pub enum Launch {
    /// Show the app: its window brought forward, or opened.
    Activate,
    /// Show these files or folders: absolute, normalised paths.
    Open { paths: Vec<String> },
    /// One of the actions the app exports, with its input when its declaration gives it one.
    Action {
        name: String,
        #[serde(skip_serializing_if = "Option::is_none")]
        input: Option<String>,
    },
}

/// Why a call is not acted on. Each is answered to the caller as an error named by [`Refusal::name`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Refusal {
    /// The caller's process could not be read through a process descriptor.
    UnknownCaller,
    /// The caller is another user.
    OtherUser,
    /// The caller runs in a sandbox's control group.
    Sandboxed,
    /// The caller made more than [`MAX_PER_SECOND`] calls in a second.
    TooFast,
    /// More than [`MAX_URIS`] URIs.
    TooMany,
    /// A URI longer than [`MAX_URI_BYTES`], an input longer than [`MAX_INPUT_BYTES`], or an
    /// action's name longer than [`MAX_ACTION_NAME_BYTES`].
    TooLong,
    /// A URI that is not a local `file:` URI.
    NotAFile,
    /// A `file:` URI whose path is not absolute, has a bad escape, a NUL or is not UTF-8.
    BadPath,
    /// An action the app does not export.
    UnknownAction,
    /// An action's input that is not the one its declaration gives.
    BadInput,
}

impl Refusal {
    /// The error's name on the bus: short, under the namespace of our apps' ids.
    pub fn name(&self) -> &'static str {
        match self {
            Refusal::UnknownCaller => "io.rouge.Launch.UnknownCaller",
            Refusal::OtherUser => "io.rouge.Launch.OtherUser",
            Refusal::Sandboxed => "io.rouge.Launch.Sandboxed",
            Refusal::TooFast => "io.rouge.Launch.TooFast",
            Refusal::TooMany => "io.rouge.Launch.TooMany",
            Refusal::TooLong => "io.rouge.Launch.TooLong",
            Refusal::NotAFile => "io.rouge.Launch.NotAFile",
            Refusal::BadPath => "io.rouge.Launch.BadPath",
            Refusal::UnknownAction => "io.rouge.Launch.UnknownAction",
            Refusal::BadInput => "io.rouge.Launch.BadInput",
        }
    }

    /// The error's text, for the caller and the app's log.
    pub fn message(&self) -> String {
        match self {
            Refusal::UnknownCaller => "the caller's process could not be read".into(),
            Refusal::OtherUser => "the caller is another user".into(),
            Refusal::Sandboxed => "a sandboxed app cannot launch another app this way; it opens files through the portal".into(),
            Refusal::TooFast => format!("more than {MAX_PER_SECOND} calls in a second"),
            Refusal::TooMany => format!("more than {MAX_URIS} URIs"),
            Refusal::TooLong => format!("a URI or an input longer than {MAX_URI_BYTES} bytes, or an action's name longer than {MAX_ACTION_NAME_BYTES}"),
            Refusal::NotAFile => "only local file: URIs are opened".into(),
            Refusal::BadPath => "a file: URI whose path is not absolute, or has a bad escape, a NUL or a byte that is not UTF-8".into(),
            Refusal::UnknownAction => "the app exports no such action".into(),
            Refusal::BadInput => "the action's input is not the one it takes".into(),
        }
    }
}

/// What is known of the caller's process, read through the process descriptor the bus gave.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Caller {
    /// Its user's id.
    pub uid: u32,
    /// Its control group's path, as `/proc/PID/cgroup`'s unified line gives it (`0::PATH`).
    pub cgroup: String,
}

/// Rules 1 to 3: whether calls from this caller may be acted on. `caller` is None when its
/// process could not be read through a descriptor.
pub fn check_caller(caller: Option<&Caller>, own_uid: u32) -> Result<(), Refusal> {
    let caller = caller.ok_or(Refusal::UnknownCaller)?;
    if caller.uid != own_uid {
        return Err(Refusal::OtherUser);
    }
    if is_sandboxed(&caller.cgroup) {
        return Err(Refusal::Sandboxed);
    }
    Ok(())
}

/// Whether a control group's path is in a sandbox's group: any of its parts names a Flatpak
/// app's scope (`app-flatpak-<id>-<n>.scope`). A part only, never a substring of a part: a host
/// app's own group can't hide behind a name that merely contains it.
pub fn is_sandboxed(cgroup: &str) -> bool {
    cgroup.split('/').any(|part| part.starts_with("app-flatpak-"))
}

/// The control group's path in the text of `/proc/PID/cgroup`: its unified line (`0::PATH`).
pub fn cgroup_of(proc_cgroup: &str) -> Option<String> {
    proc_cgroup.lines().find_map(|l| l.strip_prefix("0::")).map(|p| p.trim_end().to_string()).filter(|p| p.starts_with('/'))
}

/// Rule 4: at most [`MAX_PER_SECOND`] calls in any second from one caller, keyed by its control
/// group (a caller can't get past it by connecting again). Holds at most the callers of the last
/// second.
#[derive(Default)]
pub struct Rate {
    calls: HashMap<String, VecDeque<Instant>>,
}

impl Rate {
    pub fn allow(&mut self, caller: &str, now: Instant) -> Result<(), Refusal> {
        let second = Duration::from_secs(1);
        self.calls.retain(|_, times| {
            while times.front().is_some_and(|t| now.duration_since(*t) >= second) {
                times.pop_front();
            }
            !times.is_empty()
        });
        let times = self.calls.entry(caller.to_string()).or_default();
        if times.len() >= MAX_PER_SECOND {
            return Err(Refusal::TooFast);
        }
        times.push_back(now);
        Ok(())
    }
}

/// Rule 5 for an open: the paths of `uris`, each a local `file:` URI, decoded and normalised.
/// An open with no URI is an activate.
pub fn check_open(uris: &[String]) -> Result<Launch, Refusal> {
    if uris.is_empty() {
        return Ok(Launch::Activate);
    }
    if uris.len() > MAX_URIS {
        return Err(Refusal::TooMany);
    }
    let mut paths = Vec::with_capacity(uris.len());
    for uri in uris {
        if uri.len() > MAX_URI_BYTES {
            return Err(Refusal::TooLong);
        }
        paths.push(file_path(uri)?);
    }
    Ok(Launch::Open { paths })
}

/// This start's own open, from its command line (`kit-react start --open PATH`): the same bounds
/// as an open that comes on the bus, on paths the launcher has made absolute.
pub fn check_own_open(paths: &[String]) -> Result<Launch, Refusal> {
    if paths.len() > MAX_URIS {
        return Err(Refusal::TooMany);
    }
    if paths.iter().any(|p| p.len() > MAX_URI_BYTES) {
        return Err(Refusal::TooLong);
    }
    Ok(Launch::Open { paths: paths.iter().map(|p| normalise(p)).collect::<Result<_, _>>()? })
}

/// The absolute, normalised path a local `file:` URI names: `file:///PATH` or
/// `file://localhost/PATH`, its escapes decoded. A query or a fragment is refused, not dropped.
pub fn file_path(uri: &str) -> Result<String, Refusal> {
    let rest = uri.get(..7).filter(|s| s.eq_ignore_ascii_case("file://")).map(|_| &uri[7..]).ok_or(Refusal::NotAFile)?;
    let path = if rest.starts_with('/') {
        rest
    } else if rest.get(..10).is_some_and(|h| h.eq_ignore_ascii_case("localhost/")) {
        &rest[9..]
    } else {
        return Err(Refusal::NotAFile);
    };
    if path.contains(['?', '#']) {
        return Err(Refusal::NotAFile);
    }
    normalise(&String::from_utf8(decode_escapes(path)?).map_err(|_| Refusal::BadPath)?)
}

/// A URI's `%XX` escapes decoded; a bad escape or a NUL refused.
fn decode_escapes(s: &str) -> Result<Vec<u8>, Refusal> {
    let b = s.as_bytes();
    let mut out = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'%' {
            let hex = b.get(i + 1..i + 3).and_then(|h| std::str::from_utf8(h).ok()).and_then(|h| u8::from_str_radix(h, 16).ok());
            out.push(hex.ok_or(Refusal::BadPath)?);
            i += 3;
        } else {
            out.push(b[i]);
            i += 1;
        }
    }
    if out.contains(&0) {
        return Err(Refusal::BadPath);
    }
    Ok(out)
}

/// An absolute path with `.` and `..` resolved by text and repeated slashes made one; nothing on
/// disk is read. `..` at the root stays at the root.
pub fn normalise(path: &str) -> Result<String, Refusal> {
    if !path.starts_with('/') || path.contains('\0') {
        return Err(Refusal::BadPath);
    }
    let mut parts: Vec<&str> = Vec::new();
    for part in path.split('/') {
        match part {
            "" | "." => {}
            ".." => {
                parts.pop();
            }
            p => parts.push(p),
        }
    }
    Ok(format!("/{}", parts.join("/")))
}

/// What an exported action takes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ActionInput {
    /// Nothing.
    None,
    /// One text, at most [`MAX_INPUT_BYTES`].
    Text,
}

/// An action the app's declaration exports (`kit.actions`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Action {
    pub name: String,
    pub input: ActionInput,
}

/// One value of an action's parameter, as the bus module read it: a text, or anything else.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Param {
    Text(String),
    Other,
}

/// Rule 5 for an action: `name` is one of `exported`, and `parameter` is what it takes (no value
/// for an action that takes nothing, one text for one that takes a text).
pub fn check_action(name: &str, parameter: &[Param], exported: &[Action]) -> Result<Launch, Refusal> {
    if name.len() > MAX_ACTION_NAME_BYTES {
        return Err(Refusal::TooLong);
    }
    let action = exported.iter().find(|a| a.name == name).ok_or(Refusal::UnknownAction)?;
    let input = match (action.input, parameter) {
        (ActionInput::None, []) => None,
        (ActionInput::Text, [Param::Text(t)]) => {
            if t.len() > MAX_INPUT_BYTES {
                return Err(Refusal::TooLong);
            }
            if t.contains('\0') {
                return Err(Refusal::BadInput);
            }
            Some(t.clone())
        }
        _ => return Err(Refusal::BadInput),
    };
    Ok(Launch::Action { name: name.to_string(), input })
}

/// Whether `name` may be an exported action's name: what a bus action name may be (letters,
/// digits, `-` and `.`), not empty, at most [`MAX_ACTION_NAME_BYTES`].
pub fn is_action_name(name: &str) -> bool {
    !name.is_empty() && name.len() <= MAX_ACTION_NAME_BYTES && name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'.')
}

/// The exported actions as the launcher passes them (`KIT_ACTIONS`): `name` or `name:text`,
/// separated by commas. A malformed entry is an error, not skipped.
pub fn parse_actions(s: &str) -> Result<Vec<Action>, String> {
    s.split(',')
        .filter(|e| !e.is_empty())
        .map(|e| {
            let (name, input) = match e.split_once(':') {
                None => (e, ActionInput::None),
                Some((n, "text")) => (n, ActionInput::Text),
                Some((_, other)) => return Err(format!("an action's input is `text` or nothing, not {other:?}")),
            };
            if !is_action_name(name) {
                return Err(format!("{name:?} is not an action's name"));
            }
            Ok(Action { name: name.to_string(), input })
        })
        .collect()
}

/// The user unit the image ships for the app `id`: `app-<id>.service`, the id escaped as systemd
/// escapes a unit name (spec 32, section 1.1).
pub fn unit_name(id: &str) -> String {
    format!("app-{}.service", systemd_escape(id))
}

/// A string escaped as `systemd-escape` escapes it: ASCII letters, digits, `:`, `_` and `.` kept
/// (but a `.` first), `/` written `-`, every other byte `\xNN`.
pub fn systemd_escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for (i, b) in s.bytes().enumerate() {
        match b {
            b'/' => out.push('-'),
            b'.' if i == 0 => out.push_str("\\x2e"),
            b if b.is_ascii_alphanumeric() || matches!(b, b':' | b'_' | b'.') => out.push(b as char),
            b => out.push_str(&format!("\\x{b:02x}")),
        }
    }
    out
}

/// Why a second start does not hand its launch to the process that owns the app's name.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum OwnerRefusal {
    /// The owner's process could not be read through a process descriptor.
    Unknown,
    /// The owner is another user.
    OtherUser,
    /// The image ships the app's unit, and the owner does not run in it: its control group.
    NotTheUnit(String),
}

/// Whether a second start may hand its launch, its paths and its token to the owner of the app's
/// name. `unit`: the app's unit when the image ships it (the file is on the image's read-only
/// system: no caller can make it so); then the owner must run in `app.slice/<unit>`. Without it
/// (a development system, a test), the same user is enough.
pub fn check_owner(owner: Option<&Caller>, own_uid: u32, unit: Option<&str>) -> Result<(), OwnerRefusal> {
    let owner = owner.ok_or(OwnerRefusal::Unknown)?;
    if owner.uid != own_uid {
        return Err(OwnerRefusal::OtherUser);
    }
    if let Some(unit) = unit {
        let mut parts = owner.cgroup.rsplit('/');
        let (last, parent) = (parts.next(), parts.next());
        if last != Some(unit) || parent != Some("app.slice") {
            return Err(OwnerRefusal::NotTheUnit(owner.cgroup.clone()));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn caller(uid: u32, cgroup: &str) -> Caller {
        Caller { uid, cgroup: cgroup.into() }
    }

    const TERMINAL: &str = "/user.slice/user-1000.slice/user@1000.service/app.slice/app-org.gnome.Terminal-1234.scope";
    const FLATPAK: &str = "/user.slice/user-1000.slice/user@1000.service/app.slice/app-flatpak-org.example.App-5678.scope";

    #[test]
    fn a_caller_is_refused_unless_known_the_same_user_and_unsandboxed() {
        assert_eq!(check_caller(Some(&caller(1000, TERMINAL)), 1000), Ok(()));
        assert_eq!(check_caller(None, 1000), Err(Refusal::UnknownCaller));
        assert_eq!(check_caller(Some(&caller(1001, TERMINAL)), 1000), Err(Refusal::OtherUser));
        assert_eq!(check_caller(Some(&caller(1000, FLATPAK)), 1000), Err(Refusal::Sandboxed));
        // Below the scope too: a sandbox's helper in a group of its own under it.
        assert_eq!(check_caller(Some(&caller(1000, &format!("{FLATPAK}/helper"))), 1000), Err(Refusal::Sandboxed));
        // A name that only contains it is not a sandbox's.
        assert_eq!(check_caller(Some(&caller(1000, "/user.slice/app.slice/app-not-app-flatpak-x.scope")), 1000), Ok(()));
    }

    #[test]
    fn the_cgroup_is_the_unified_line() {
        assert_eq!(cgroup_of("0::/user.slice/a.scope\n").as_deref(), Some("/user.slice/a.scope"));
        assert_eq!(cgroup_of("1:name=systemd:/x\n0::/y\n").as_deref(), Some("/y"));
        assert_eq!(cgroup_of("1:cpu:/x\n"), None);
        assert_eq!(cgroup_of("0::relative\n"), None);
    }

    #[test]
    fn a_caller_gets_ten_calls_a_second() {
        let mut r = Rate::default();
        let t = Instant::now();
        for i in 0..MAX_PER_SECOND {
            assert_eq!(r.allow("/a", t + Duration::from_millis(i as u64)), Ok(()));
        }
        assert_eq!(r.allow("/a", t + Duration::from_millis(500)), Err(Refusal::TooFast));
        // Another caller has its own.
        assert_eq!(r.allow("/b", t + Duration::from_millis(500)), Ok(()));
        // A second after the first call, one more, and no other.
        assert_eq!(r.allow("/a", t + Duration::from_millis(1000)), Ok(()));
        assert_eq!(r.allow("/a", t + Duration::from_millis(1000)), Err(Refusal::TooFast));
        // The callers of the last second only are held.
        let _ = r.allow("/c", t + Duration::from_secs(10));
        assert_eq!(r.calls.len(), 1);
    }

    #[test]
    fn an_open_takes_local_file_uris_within_bounds() {
        let open = |u: &[&str]| check_open(&u.iter().map(|s| s.to_string()).collect::<Vec<_>>());
        assert_eq!(open(&[]), Ok(Launch::Activate));
        assert_eq!(open(&["file:///home/a/Documents"]), Ok(Launch::Open { paths: vec!["/home/a/Documents".into()] }));
        assert_eq!(open(&["FILE://localhost/home/a%20b/./c/../d"]), Ok(Launch::Open { paths: vec!["/home/a b/d".into()] }));
        assert_eq!(open(&["file:///../../etc"]), Ok(Launch::Open { paths: vec!["/etc".into()] }));
        assert_eq!(open(&["file:////a//b/"]), Ok(Launch::Open { paths: vec!["/a/b".into()] }));
        let many: Vec<String> = (0..=MAX_URIS).map(|i| format!("file:///f{i}")).collect();
        assert_eq!(check_open(&many), Err(Refusal::TooMany));
        assert!(check_open(&many[..MAX_URIS]).is_ok());
        let long = format!("file:///{}", "a".repeat(MAX_URI_BYTES));
        assert_eq!(open(&[&long]), Err(Refusal::TooLong));
        assert!(open(&[&long[..MAX_URI_BYTES]]).is_ok());
        for bad in ["https://example.com/", "file://otherhost/etc", "file:relative", "smb://h/s", "/home/a", "file://"] {
            assert_eq!(open(&[bad]), Err(Refusal::NotAFile), "{bad}");
        }
        for bad in ["file:///a%00b", "file:///a%zz", "file:///a%2", "file:///%ff%fe"] {
            assert_eq!(open(&[bad]), Err(Refusal::BadPath), "{bad}");
        }
        assert_eq!(open(&["file:///a?x=1"]), Err(Refusal::NotAFile));
        assert_eq!(open(&["file:///a#b"]), Err(Refusal::NotAFile));
        // One bad URI refuses the whole call.
        assert_eq!(open(&["file:///ok", "https://x"]), Err(Refusal::NotAFile));
    }

    #[test]
    fn a_starts_own_open_has_the_same_bounds() {
        let own = |p: &[&str]| check_own_open(&p.iter().map(|s| s.to_string()).collect::<Vec<_>>());
        assert_eq!(own(&["/a/./b/../c"]), Ok(Launch::Open { paths: vec!["/a/c".into()] }));
        assert_eq!(own(&["relative"]), Err(Refusal::BadPath));
        assert_eq!(own(&["/a\0b"]), Err(Refusal::BadPath));
        assert_eq!(check_own_open(&vec!["/a".to_string(); MAX_URIS + 1]), Err(Refusal::TooMany));
        assert_eq!(own(&[&format!("/{}", "a".repeat(MAX_URI_BYTES))]), Err(Refusal::TooLong));
    }

    #[test]
    fn an_action_is_exported_with_its_input() {
        let exported = parse_actions("new-window,go-to:text").unwrap();
        assert_eq!(check_action("new-window", &[], &exported), Ok(Launch::Action { name: "new-window".into(), input: None }));
        assert_eq!(check_action("go-to", &[Param::Text("/a".into())], &exported), Ok(Launch::Action { name: "go-to".into(), input: Some("/a".into()) }));
        assert_eq!(check_action("delete-all", &[], &exported), Err(Refusal::UnknownAction));
        assert_eq!(check_action("new-window", &[Param::Text("x".into())], &exported), Err(Refusal::BadInput));
        assert_eq!(check_action("go-to", &[], &exported), Err(Refusal::BadInput));
        assert_eq!(check_action("go-to", &[Param::Other], &exported), Err(Refusal::BadInput));
        assert_eq!(check_action("go-to", &[Param::Text("a".into()), Param::Text("b".into())], &exported), Err(Refusal::BadInput));
        assert_eq!(check_action("go-to", &[Param::Text("a\0b".into())], &exported), Err(Refusal::BadInput));
        assert_eq!(check_action("go-to", &[Param::Text("a".repeat(MAX_INPUT_BYTES + 1))], &exported), Err(Refusal::TooLong));
        assert_eq!(check_action(&"a".repeat(MAX_ACTION_NAME_BYTES + 1), &[], &exported), Err(Refusal::TooLong));
        assert!(parse_actions("bad name").is_err());
        assert!(parse_actions("a:number").is_err());
        assert_eq!(parse_actions("").unwrap(), vec![]);
    }

    #[test]
    fn the_unit_is_named_as_systemd_escapes() {
        assert_eq!(unit_name("io.rouge.Files"), "app-io.rouge.Files.service");
        assert_eq!(unit_name("io.rouge.my-app"), "app-io.rouge.my\\x2dapp.service");
        assert_eq!(systemd_escape(".x/y z"), "\\x2ex-y\\x20z");
    }

    #[test]
    fn a_second_start_hands_its_launch_only_to_the_apps_own_process() {
        let unit = unit_name("io.rouge.Files");
        let in_unit = format!("/user.slice/user-1000.slice/user@1000.service/app.slice/{unit}");
        assert_eq!(check_owner(Some(&caller(1000, &in_unit)), 1000, Some(&unit)), Ok(()));
        assert_eq!(check_owner(None, 1000, Some(&unit)), Err(OwnerRefusal::Unknown));
        assert_eq!(check_owner(Some(&caller(1001, &in_unit)), 1000, Some(&unit)), Err(OwnerRefusal::OtherUser));
        // A program that took the name first: a terminal's scope, a sandbox with the same id, a
        // unit of the same name in another slice.
        for other in [TERMINAL, "/user.slice/user-1000.slice/user@1000.service/app.slice/app-flatpak-io.rouge.Files-1.scope",
                      &format!("/user.slice/user-1000.slice/user@1000.service/session.slice/{unit}")] {
            assert_eq!(check_owner(Some(&caller(1000, other)), 1000, Some(&unit)), Err(OwnerRefusal::NotTheUnit(other.to_string())), "{other}");
        }
        // Off the image, the same user.
        assert_eq!(check_owner(Some(&caller(1000, TERMINAL)), 1000, None), Ok(()));
        assert_eq!(check_owner(Some(&caller(1001, TERMINAL)), 1000, None), Err(OwnerRefusal::OtherUser));
    }

    #[test]
    fn a_launch_is_encoded_as_the_app_reads_it() {
        let v = |l: Launch| serde_json::to_value(l).unwrap();
        assert_eq!(v(Launch::Activate), serde_json::json!({"kind": "activate"}));
        assert_eq!(v(Launch::Open { paths: vec!["/a".into()] }), serde_json::json!({"kind": "open", "paths": ["/a"]}));
        assert_eq!(v(Launch::Action { name: "n".into(), input: None }), serde_json::json!({"kind": "action", "name": "n"}));
    }
}
