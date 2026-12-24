//! The calls and answers. Their names and types are those of the interface
//! file, com.rougeos.Apps.varlink, which a test below holds this code to; what
//! they mean is in os/docs/apps-service.md. The App Store codes against both:
//! a change here is a change there first.

use serde::{Deserialize, Serialize};
use serde_json::value::RawValue;

pub const INTERFACE: &str = "com.rougeos.Apps";
/// Its first name, answered as well: Kit's package at the image's pin asks by
/// it. It goes when that pin holds Kit's move (T534), and `named` with it.
const FIRST_NAME: &str = "io.rouge.Apps";

/// The name of ours that a call was made by. Its errors go back under it.
fn named(interface: &str) -> Option<&'static str> {
    [INTERFACE, FIRST_NAME].into_iter().find(|n| *n == interface)
}

/// The longest call, without its zero byte.
pub const CALL_MAX: usize = 4096;
/// The longest answer, the same way.
pub const ANSWER_MAX: usize = 1 << 20;

macro_rules! reasons {
    ($($name:ident),+ $(,)?) => {
        /// Why a call is not answered. The names are the interface file's.
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
        pub enum Reason { $($name),+ }

        #[cfg(test)]
        impl Reason {
            const ALL: &[Reason] = &[$(Reason::$name),+];
        }
    };
}

reasons! {
    NotAllowed, BadRequest, Offline, SourceDown, BadSignature, UnknownSource,
    SourceOff, UnknownApp, InImage, NoCatalogue, NoRoom, Failed,
}

/// A call: `{"method": …, "parameters": {…}, "more": true}`. Its parameters
/// are read by the method's own type; nothing else is taken.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Frame<'a> {
    method: String,
    #[serde(borrow)]
    parameters: Option<&'a RawValue>,
    more: Option<bool>,
}

#[derive(Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Call {
    List,
    Look { id: String, source: String },
    Access { id: String },
    Refresh { source: String, more: bool },
}

impl Call {
    pub fn asks_a_source(&self) -> bool {
        matches!(self, Call::Look { .. } | Call::Refresh { .. })
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum BadCall {
    /// Not a call, or not this method's parameters.
    Malformed,
    NoSuchInterface(String),
    NoSuchMethod,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Nothing {}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct OneApp {
    id: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct OneSource {
    source: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct AppOfSource {
    id: String,
    source: String,
}

/// serde's derived readers also take a struct written as an array.
fn object<'a, T: Deserialize<'a>>(json: &'a str) -> Result<T, BadCall> {
    if !json.trim_start().starts_with('{') {
        return Err(BadCall::Malformed);
    }
    serde_json::from_str(json).map_err(|_| BadCall::Malformed)
}

/// The name of a source, as Flatpak allows one.
pub fn is_source_name(s: &str) -> bool {
    !s.is_empty() && s.len() <= 255 && !s.starts_with(['.', '-']) && s.bytes().all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-' | b'.'))
}

/// An app's id, as Flatpak allows one: three parts or more, none of which
/// starts with a digit, a hyphen only in the last.
pub fn is_app_id(s: &str) -> bool {
    let parts: Vec<&str> = s.split('.').collect();
    let is_part = |(i, p): (usize, &&str)| {
        let is_last = i + 1 == parts.len();
        !p.is_empty()
            && !p.starts_with(|c: char| c.is_ascii_digit())
            && p.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_' || (is_last && b == b'-'))
    };
    s.len() <= 255 && parts.len() >= 3 && parts.iter().enumerate().all(is_part)
}

/// The call, and the name of ours it was made by.
pub fn parse(message: &[u8]) -> (&'static str, Result<Call, BadCall>) {
    let frame = std::str::from_utf8(message).map_err(|_| BadCall::Malformed).and_then(object::<Frame>);
    let frame = match frame {
        Ok(frame) => frame,
        Err(bad) => return (INTERFACE, Err(bad)),
    };
    let Some((interface, method)) = frame.method.rsplit_once('.') else {
        return (INTERFACE, Err(BadCall::Malformed));
    };
    match named(interface) {
        Some(name) => (name, call(method, &frame)),
        None => (INTERFACE, Err(BadCall::NoSuchInterface(interface.into()))),
    }
}

fn call(method: &str, frame: &Frame) -> Result<Call, BadCall> {
    let parameters = frame.parameters.map_or("{}", |p| p.get());
    let id = |id: String| if is_app_id(&id) { Ok(id) } else { Err(BadCall::Malformed) };
    let source = |source: String| if is_source_name(&source) { Ok(source) } else { Err(BadCall::Malformed) };
    match method {
        "List" => object::<Nothing>(parameters).map(|_| Call::List),
        "Look" => object::<AppOfSource>(parameters).and_then(|p| Ok(Call::Look { id: id(p.id)?, source: source(p.source)? })),
        "Access" => object::<OneApp>(parameters).and_then(|p| Ok(Call::Access { id: id(p.id)? })),
        "Refresh" => object::<OneSource>(parameters).and_then(|p| Ok(Call::Refresh { source: source(p.source)?, more: frame.more == Some(true) })),
        _ => Err(BadCall::NoSuchMethod),
    }
}

/// A field, or beside it why there is none: `name`, or `name_missing`.
pub type Or<T> = Result<T, &'static str>;

macro_rules! or_missing {
    ($map:ident, $($key:literal => $value:expr),+ $(,)?) => {
        $(match &$value {
            Ok(v) => $map.serialize_entry($key, v)?,
            Err(why) => $map.serialize_entry(concat!($key, "_missing"), why)?,
        })+
    };
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Place {
    Account,
    Image,
}

#[derive(Debug, PartialEq, Eq)]
pub struct App {
    pub id: String,
    pub name: Or<String>,
    pub version: Or<String>,
    pub source: String,
    pub commit: String,
    pub disk: u64,
    pub place: Place,
    pub in_image: bool,
    pub running: bool,
    pub update: Or<bool>,
}

impl Serialize for App {
    fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        use serde::ser::SerializeMap;
        let mut m = s.serialize_map(None)?;
        m.serialize_entry("id", &self.id)?;
        or_missing!(m, "name" => self.name, "version" => self.version);
        m.serialize_entry("source", &self.source)?;
        m.serialize_entry("commit", &self.commit)?;
        m.serialize_entry("disk", &self.disk)?;
        m.serialize_entry("place", &self.place)?;
        m.serialize_entry("in_image", &self.in_image)?;
        m.serialize_entry("running", &self.running)?;
        or_missing!(m, "update" => self.update);
        m.end()
    }
}

#[derive(Debug, PartialEq, Eq, Serialize)]
pub struct Catalogue {
    pub path: String,
    /// Seconds since 1970.
    pub asked: u64,
}

#[derive(Debug, PartialEq, Eq)]
pub struct SourceState {
    pub name: String,
    pub title: String,
    pub ours: bool,
    pub is_on: bool,
    /// Its default one.
    pub branch: Or<String>,
    pub catalogue: Or<Catalogue>,
}

impl Serialize for SourceState {
    fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        use serde::ser::SerializeMap;
        let mut m = s.serialize_map(None)?;
        m.serialize_entry("name", &self.name)?;
        m.serialize_entry("title", &self.title)?;
        m.serialize_entry("ours", &self.ours)?;
        m.serialize_entry("state", if self.is_on { "on" } else { "off" })?;
        or_missing!(m, "branch" => self.branch, "catalogue" => self.catalogue);
        m.end()
    }
}

#[derive(Debug, PartialEq, Eq)]
pub struct ListAnswer {
    pub apps: Vec<App>,
    /// Whether the image's apps could be read: `known`, or `not-known`.
    pub image_apps: &'static str,
    pub shared_disk: Or<u64>,
    pub sources: Vec<SourceState>,
}

impl Serialize for ListAnswer {
    fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        use serde::ser::SerializeMap;
        let mut m = s.serialize_map(None)?;
        m.serialize_entry("apps", &self.apps)?;
        m.serialize_entry("image_apps", &self.image_apps)?;
        or_missing!(m, "shared_disk" => self.shared_disk);
        m.serialize_entry("sources", &self.sources)?;
        m.end()
    }
}

#[derive(Debug, PartialEq, Eq, Serialize)]
pub struct Brought {
    pub id: String,
    pub branch: String,
    pub download: u64,
    pub disk: u64,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub partial: bool,
}

/// Whether an install would be taken, or why not: `yes`, or a name that is
/// also the name of `Install`'s error.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum Can {
    #[serde(rename = "yes")]
    Yes,
    AlreadyInstalled,
    OtherSource,
    Reserved,
    NoRuntime,
}

/// What a permission is for. Flatpak's own groups, by a name each.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PermissionKind {
    Share,
    Socket,
    Device,
    Feature,
    Folder,
    SessionName,
    SystemName,
    AccessibilityName,
    Policy,
    Usb,
    Unknown,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Permission {
    pub kind: PermissionKind,
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub level: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub only_if: Vec<String>,
}

/// Why an app has a permission.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum From {
    App,
    Image,
    Account,
}

#[derive(Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Given {
    pub what: Permission,
    pub from: From,
    pub asked: bool,
}

#[derive(Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Refused {
    pub what: Permission,
    pub part: Vec<Permission>,
}

#[derive(Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Permissions {
    pub gets: Vec<Given>,
    pub refused: Vec<Refused>,
}

#[derive(Debug, PartialEq, Eq)]
pub struct LookAnswer {
    pub id: String,
    pub source: String,
    pub branch: String,
    pub name: Or<String>,
    pub developer: Or<String>,
    pub version: Or<String>,
    pub commit: String,
    pub download: u64,
    pub disk: u64,
    pub brings: Vec<Brought>,
    pub can: Or<Can>,
    pub permissions: Or<Permissions>,
}

impl Serialize for LookAnswer {
    fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        use serde::ser::SerializeMap;
        let mut m = s.serialize_map(None)?;
        m.serialize_entry("id", &self.id)?;
        m.serialize_entry("source", &self.source)?;
        m.serialize_entry("branch", &self.branch)?;
        or_missing!(m, "name" => self.name, "developer" => self.developer, "version" => self.version);
        m.serialize_entry("commit", &self.commit)?;
        m.serialize_entry("download", &self.download)?;
        m.serialize_entry("disk", &self.disk)?;
        m.serialize_entry("brings", &self.brings)?;
        or_missing!(m, "can" => self.can, "permissions" => self.permissions);
        m.end()
    }
}

#[derive(Debug, PartialEq, Eq)]
pub struct AccessAnswer {
    pub id: String,
    pub place: Place,
    pub source: String,
    pub branch: String,
    pub commit: String,
    pub access: Or<Permissions>,
}

impl Serialize for AccessAnswer {
    fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        use serde::ser::SerializeMap;
        let mut m = s.serialize_map(None)?;
        m.serialize_entry("id", &self.id)?;
        m.serialize_entry("place", &self.place)?;
        m.serialize_entry("source", &self.source)?;
        m.serialize_entry("branch", &self.branch)?;
        m.serialize_entry("commit", &self.commit)?;
        or_missing!(m, "access" => self.access);
        m.end()
    }
}

/// How far a refresh is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(tag = "step", rename_all = "lowercase")]
pub enum Step {
    Waiting,
    Asking,
    Fetching { percent: u32 },
    Done { changed: bool },
}

#[derive(Serialize)]
struct Answer<'a, T> {
    parameters: &'a T,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    continues: bool,
}

/// An answer's bytes; `Failed` for one over the bound.
pub fn answer<T: Serialize>(parameters: &T, continues: bool) -> Result<Vec<u8>, Reason> {
    match serde_json::to_vec(&Answer { parameters, continues }) {
        Ok(b) if b.len() <= ANSWER_MAX => Ok(b),
        Ok(b) => {
            eprintln!("rouge-apps: an answer of {} bytes is over the bound", b.len());
            Err(Reason::Failed)
        }
        Err(e) => {
            eprintln!("rouge-apps: an answer could not be written: {e}");
            Err(Reason::Failed)
        }
    }
}

/// `name`: the one the call was made by.
pub fn error(name: &str, reason: Reason) -> Vec<u8> {
    format!(r#"{{"error":"{name}.{reason:?}","parameters":{{}}}}"#).into_bytes()
}

pub fn no_such_interface(interface: &str) -> Vec<u8> {
    serde_json::json!({"error": "org.varlink.service.InterfaceNotFound", "parameters": {"interface": interface}}).to_string().into_bytes()
}

pub fn no_such_method() -> Vec<u8> {
    br#"{"error":"org.varlink.service.MethodNotFound","parameters":{}}"#.to_vec()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::{BTreeMap, BTreeSet};

    fn p(s: &str) -> Result<Call, BadCall> {
        parse(s.as_bytes()).1
    }

    #[test]
    fn calls_are_typed() {
        assert_eq!(p(r#"{"method":"com.rougeos.Apps.List"}"#), Ok(Call::List));
        assert_eq!(p(r#"{"method":"com.rougeos.Apps.List","parameters":{}}"#), Ok(Call::List));
        assert_eq!(
            p(r#"{"method":"com.rougeos.Apps.Look","parameters":{"id":"org.example.Editor","source":"flathub"}}"#),
            Ok(Call::Look { id: "org.example.Editor".into(), source: "flathub".into() })
        );
        assert_eq!(p(r#"{"method":"com.rougeos.Apps.Access","parameters":{"id":"org.example.Editor"}}"#), Ok(Call::Access { id: "org.example.Editor".into() }));
        for (more, is) in [("", false), (r#","more":true"#, true), (r#","more":false"#, false)] {
            let call = format!(r#"{{"method":"com.rougeos.Apps.Refresh","parameters":{{"source":"flathub"}}{more}}}"#);
            assert_eq!(p(&call), Ok(Call::Refresh { source: "flathub".into(), more: is }));
        }
        for bad in [
            "",
            "{}",
            "[]",
            r#"["com.rougeos.Apps.List"]"#,
            r#"{"method":7}"#,
            r#"{"method":"com.rougeos.Apps.List","oneway":true}"#,
            r#"{"method":"com.rougeos.Apps.List","parameters":[]}"#,
            r#"{"method":"com.rougeos.Apps.List","parameters":{"id":"a"}}"#,
            r#"{"method":"com.rougeos.Apps.List","method":"com.rougeos.Apps.List"}"#,
            r#"{"method":"com.rougeos.Apps.Look","parameters":["org.example.Editor","flathub"]}"#,
            r#"{"method":"com.rougeos.Apps.Look","parameters":{"id":"org.example.Editor"}}"#,
            r#"{"method":"com.rougeos.Apps.Look","parameters":{"id":"org.example.Editor","source":"flathub","branch":"beta"}}"#,
            r#"{"method":"com.rougeos.Apps.Look","parameters":{"id":"--user","source":"flathub"}}"#,
            r#"{"method":"com.rougeos.Apps.Look","parameters":{"id":"org.example.Editor","source":"file:///tmp/x"}}"#,
            r#"{"method":"com.rougeos.Apps.Refresh","parameters":{"source":"--help"}}"#,
        ] {
            assert_eq!(p(bad), Err(BadCall::Malformed), "{bad}");
        }
        for no_name in ["", "List"] {
            assert_eq!(p(&format!(r#"{{"method":"{no_name}"}}"#)), Err(BadCall::Malformed), "{no_name}");
        }
        let deep = format!(r#"{{"method":"com.rougeos.Apps.List","parameters":{}1{}}}"#, r#"{"a":"#.repeat(500), "}".repeat(500));
        assert_eq!(p(&deep), Err(BadCall::Malformed));
    }

    /// The name a call is made by, and its errors.
    fn errors_under(name: &str) {
        let list = format!(r#"{{"method":"{name}.List"}}"#);
        assert_eq!(parse(list.as_bytes()), (named(name).unwrap(), Ok(Call::List)));
        let (asked, bad) = parse(format!(r#"{{"method":"{name}.Look"}}"#).as_bytes());
        assert_eq!((asked, bad), (named(name).unwrap(), Err(BadCall::Malformed)));
        assert_eq!(error(asked, Reason::BadRequest), format!(r#"{{"error":"{name}.BadRequest","parameters":{{}}}}"#).into_bytes());
    }

    #[test]
    fn it_answers_its_name() {
        errors_under("com.rougeos.Apps");
    }

    #[test]
    fn it_answers_its_first_name_too() {
        errors_under("io.rouge.Apps");
    }

    #[test]
    fn a_method_it_does_not_have() {
        for name in [INTERFACE, FIRST_NAME] {
            for method in ["Install", "list", ""] {
                assert_eq!(p(&format!(r#"{{"method":"{name}.{method}"}}"#)), Err(BadCall::NoSuchMethod), "{name}.{method}");
            }
        }
    }

    #[test]
    fn an_interface_it_does_not_have() {
        for (method, interface) in [
            ("com.rougeos.Apps", "com.rougeos"),
            ("com.rougeos.AppsList", "com.rougeos"),
            ("com.rougeos.Apps.List.More", "com.rougeos.Apps.List"),
            ("org.varlink.service.GetInfo", "org.varlink.service"),
            (r#"a\"b.List"#, "a\"b"),
        ] {
            assert_eq!(p(&format!(r#"{{"method":"{method}"}}"#)), Err(BadCall::NoSuchInterface(interface.into())), "{method}");
            let answer: serde_json::Value = serde_json::from_slice(&no_such_interface(interface)).unwrap();
            assert_eq!(answer, serde_json::json!({"error": "org.varlink.service.InterfaceNotFound", "parameters": {"interface": interface}}));
        }
    }

    #[test]
    fn ids_and_sources() {
        for ok in ["org.example.Editor", "com.rougeos.Files", "org.example.Hy-Phen", "org.example.sub.App_2"] {
            assert!(is_app_id(ok), "{ok}");
        }
        for bad in ["", "Editor", "org.Editor", "org..Editor", "org.example.", "org.exa-mple.Editor", "org.example.2048", "org.example.Ed/itor", "org.example.Ed itor", "org.example.É"] {
            assert!(!is_app_id(bad), "{bad}");
        }
        assert!(!is_app_id(&format!("org.example.{}", "a".repeat(250))));
        assert!(["flathub", "our_source-2", "a.b"].iter().all(|s| is_source_name(s)));
        assert!(!["", "../x", ".x", "-x", "a/b", "a b", "a\"]"].iter().any(|s| is_source_name(s)));
    }

    // The page's own examples, field by field: what is missing says why.
    #[test]
    fn answers_are_as_the_page_says() {
        let text = |b: Vec<u8>| String::from_utf8(b).unwrap();
        let app = App {
            id: "org.example.Editor".into(),
            name: Ok("Editor".into()),
            version: Err("not-given"),
            source: "flathub".into(),
            commit: "c".into(),
            disk: 5,
            place: Place::Account,
            in_image: false,
            running: true,
            update: Err("never-asked"),
        };
        let source = SourceState { name: "flathub".into(), title: "Flathub".into(), ours: false, is_on: true, branch: Err("not-given"), catalogue: Err("never-fetched") };
        assert_eq!(
            text(answer(&ListAnswer { apps: vec![app], image_apps: "known", shared_disk: Ok(7), sources: vec![source] }, false).unwrap()),
            concat!(
                r#"{"parameters":{"apps":[{"id":"org.example.Editor","name":"Editor","version_missing":"not-given","source":"flathub","commit":"c","#,
                r#""disk":5,"place":"account","in_image":false,"running":true,"update_missing":"never-asked"}],"image_apps":"known","shared_disk":7,"#,
                r#""sources":[{"name":"flathub","title":"Flathub","ours":false,"state":"on","branch_missing":"not-given","catalogue_missing":"never-fetched"}]}}"#
            )
        );
        let look = LookAnswer {
            id: "org.example.Editor".into(),
            source: "flathub".into(),
            branch: "stable".into(),
            name: Err("no-catalogue"),
            developer: Err("no-catalogue"),
            version: Err("no-catalogue"),
            commit: "c".into(),
            download: 1,
            disk: 2,
            brings: vec![Brought { id: "org.example.Platform".into(), branch: "1".into(), download: 3, disk: 4, partial: false }],
            can: Ok(Can::Yes),
            permissions: Err("rules-not-readable"),
        };
        assert_eq!(
            text(answer(&look, false).unwrap()),
            concat!(
                r#"{"parameters":{"id":"org.example.Editor","source":"flathub","branch":"stable","name_missing":"no-catalogue","developer_missing":"no-catalogue","#,
                r#""version_missing":"no-catalogue","commit":"c","download":1,"disk":2,"brings":[{"id":"org.example.Platform","branch":"1","download":3,"disk":4}],"#,
                r#""can":"yes","permissions_missing":"rules-not-readable"}}"#
            )
        );
        let what = |name: &str| Permission { kind: PermissionKind::Device, name: name.into(), level: None, only_if: vec![] };
        let folder = Permission { kind: PermissionKind::Folder, level: Some("read".into()), only_if: vec!["has-wayland".into()], ..what("~/x") };
        let gets = vec![Given { what: folder, from: From::Image, asked: false }];
        let access = AccessAnswer {
            id: "a".into(),
            place: Place::Image,
            source: "s".into(),
            branch: "stable".into(),
            commit: "c".into(),
            access: Ok(Permissions { gets, refused: vec![Refused { what: what("all"), part: vec![what("dri")] }] }),
        };
        assert_eq!(
            text(answer(&access, false).unwrap()),
            concat!(
                r#"{"parameters":{"id":"a","place":"image","source":"s","branch":"stable","commit":"c","access":{"gets":[{"what":{"kind":"folder","name":"~/x","level":"read","#,
                r#""only_if":["has-wayland"]},"from":"image","asked":false}],"refused":[{"what":{"kind":"device","name":"all"},"part":[{"kind":"device","name":"dri"}]}]}}}"#
            )
        );
        assert_eq!(text(answer(&Step::Asking, true).unwrap()), r#"{"parameters":{"step":"asking"},"continues":true}"#);
        assert_eq!(text(answer(&Step::Fetching { percent: 12 }, true).unwrap()), r#"{"parameters":{"step":"fetching","percent":12},"continues":true}"#);
        assert_eq!(text(answer(&Step::Done { changed: true }, false).unwrap()), r#"{"parameters":{"step":"done","changed":true}}"#);
        assert_eq!(text(error(INTERFACE, Reason::SourceDown)), r#"{"error":"com.rougeos.Apps.SourceDown","parameters":{}}"#);
        assert_eq!(serde_json::to_string(&Can::OtherSource).unwrap(), r#""OtherSource""#);
    }

    #[test]
    fn an_answer_over_the_bound_is_an_error() {
        assert_eq!(answer(&"x".repeat(ANSWER_MAX), false), Err(Reason::Failed));
    }

    /// What the interface file says, read as simply as it is written: for
    /// each `type`, and each method's two halves (`List<` in, `List>` out),
    /// its fields and whether each can be left out; and the errors.
    fn interface() -> (BTreeMap<String, BTreeMap<String, bool>>, BTreeSet<String>) {
        let file = include_str!("../com.rougeos.Apps.varlink");
        let bare: String = file.lines().map(|l| l.split('#').next().unwrap()).collect::<Vec<_>>().join(" ");
        // The text of the bracket that `s` starts with, and what follows it.
        fn bracket(s: &str) -> (&str, &str) {
            let mut depth = 0;
            for (i, c) in s.char_indices() {
                depth += match c {
                    '(' => 1,
                    ')' => -1,
                    _ => 0,
                };
                if depth == 0 {
                    return (&s[1..i], &s[i + 1..]);
                }
            }
            panic!("a bracket without its end: {s}")
        }
        let fields = |inside: &str| -> BTreeMap<String, bool> {
            let (mut depth, mut parts) = (0, vec![String::new()]);
            for c in inside.chars() {
                match c {
                    '(' => depth += 1,
                    ')' => depth -= 1,
                    ',' if depth == 0 => {
                        parts.push(String::new());
                        continue;
                    }
                    _ => {}
                }
                parts.last_mut().unwrap().push(c);
            }
            // An enumeration has no colon, and no fields.
            parts.iter().filter_map(|p| p.split_once(':')).map(|(n, t)| (n.trim().into(), t.trim().starts_with('?'))).collect()
        };
        let (mut types, mut errors) = (BTreeMap::new(), BTreeSet::new());
        let mut rest = bare.split_once(INTERFACE).unwrap().1.trim_start();
        while let Some((word, after)) = rest.split_once(' ') {
            let open = after.find('(').unwrap();
            let name = after[..open].trim().to_string();
            let (first, after) = bracket(&after[open..]);
            rest = after.trim_start();
            match word {
                "type" => drop(types.insert(name, fields(first))),
                "error" => drop(errors.insert(name)),
                "method" => {
                    let (second, after) = bracket(rest.strip_prefix("->").unwrap().trim_start());
                    rest = after.trim_start();
                    types.insert(format!("{name}<"), fields(first));
                    types.insert(format!("{name}>"), fields(second));
                }
                other => panic!("neither a type, a method nor an error: {other}"),
            }
        }
        (types, errors)
    }

    fn json<T: Serialize>(v: &T) -> serde_json::Value {
        serde_json::to_value(v).unwrap()
    }

    /// The fields of some answers of one kind: one that not all of them have
    /// can be left out.
    fn seen(answers: &[serde_json::Value]) -> BTreeMap<String, bool> {
        let all: BTreeSet<&String> = answers.iter().flat_map(|a| a.as_object().unwrap().keys()).collect();
        all.into_iter().map(|k| (k.clone(), answers.iter().any(|a| a.get(k).is_none()))).collect()
    }

    // The code and the interface file name the same calls, fields and errors.
    #[test]
    fn the_code_is_as_the_interface_file_says() {
        let (file, errors) = interface();

        let app = |is_given: bool| App {
            id: "a".into(),
            name: if is_given { Ok("A".into()) } else { Err("not-given") },
            version: if is_given { Ok("1".into()) } else { Err("not-given") },
            source: "s".into(),
            commit: "c".into(),
            disk: 1,
            place: Place::Account,
            in_image: false,
            running: false,
            update: if is_given { Ok(true) } else { Err("not-known") },
        };
        let catalogue = || Catalogue { path: "/p".into(), asked: 1 };
        let source = |is_given: bool| SourceState {
            name: "s".into(),
            title: "S".into(),
            ours: true,
            is_on: true,
            branch: if is_given { Ok("stable".into()) } else { Err("not-given") },
            catalogue: if is_given { Ok(catalogue()) } else { Err("never-fetched") },
        };
        let brought = |partial: bool| Brought { id: "b".into(), branch: "1".into(), download: 1, disk: 1, partial };
        let list = |is_given: bool| ListAnswer { apps: vec![], image_apps: "known", shared_disk: if is_given { Ok(1) } else { Err("not-measured") }, sources: vec![] };
        let permission = |is_full: bool| Permission {
            kind: PermissionKind::Folder,
            name: "~/x".into(),
            level: is_full.then(|| "read".into()),
            only_if: if is_full { vec!["true".into()] } else { vec![] },
        };
        let given = || Given { what: permission(true), from: From::App, asked: true };
        let refused = || Refused { what: permission(true), part: vec![] };
        let permissions = || Permissions { gets: vec![given()], refused: vec![refused()] };
        let look = |is_given: bool| LookAnswer {
            id: "a".into(),
            source: "s".into(),
            branch: "stable".into(),
            name: if is_given { Ok("A".into()) } else { Err("not-listed") },
            developer: if is_given { Ok("D".into()) } else { Err("not-listed") },
            version: if is_given { Ok("1".into()) } else { Err("not-given") },
            commit: "c".into(),
            download: 1,
            disk: 1,
            brings: vec![],
            can: if is_given { Ok(Can::Yes) } else { Err("not-known") },
            permissions: if is_given { Ok(permissions()) } else { Err("not-given") },
        };
        let access = |is_given: bool| AccessAnswer {
            id: "a".into(),
            place: Place::Image,
            source: "s".into(),
            branch: "stable".into(),
            commit: "c".into(),
            access: if is_given { Ok(permissions()) } else { Err("not-readable") },
        };
        let steps = [Step::Waiting, Step::Asking, Step::Fetching { percent: 1 }, Step::Done { changed: true }];

        let mut code: BTreeMap<String, BTreeMap<String, bool>> = BTreeMap::new();
        code.insert("Place".into(), BTreeMap::new());
        code.insert("App".into(), seen(&[json(&app(true)), json(&app(false))]));
        code.insert("Catalogue".into(), seen(&[json(&catalogue())]));
        code.insert("Source".into(), seen(&[json(&source(true)), json(&source(false))]));
        code.insert("Brought".into(), seen(&[json(&brought(true)), json(&brought(false))]));
        code.insert("Permission".into(), seen(&[json(&permission(true)), json(&permission(false))]));
        code.insert("Given".into(), seen(&[json(&given())]));
        code.insert("Refused".into(), seen(&[json(&refused())]));
        code.insert("Permissions".into(), seen(&[json(&permissions())]));
        code.insert("List>".into(), seen(&[json(&list(true)), json(&list(false))]));
        code.insert("Look>".into(), seen(&[json(&look(true)), json(&look(false))]));
        code.insert("Access>".into(), seen(&[json(&access(true)), json(&access(false))]));
        code.insert("Refresh>".into(), seen(&steps.map(|s| json(&s))));
        for (call, parameters) in [("List", &[][..]), ("Look", &["id", "source"]), ("Access", &["id"]), ("Refresh", &["source"])] {
            code.insert(format!("{call}<"), parameters.iter().map(|p| (p.to_string(), false)).collect());
        }
        assert_eq!(code, file);

        // Each call of the file is taken with exactly its parameters.
        for (call, parameters) in file.iter().filter_map(|(n, f)| Some((n.strip_suffix('<')?, f))) {
            let with = |leave: Option<&str>| {
                let given: Vec<String> = parameters.keys().filter(|k| Some(k.as_str()) != leave).map(|k| format!(r#""{k}":"org.example.App""#)).collect();
                p(&format!(r#"{{"method":"{INTERFACE}.{call}","parameters":{{{}}}}}"#, given.join(",")))
            };
            let name = match with(None).unwrap_or_else(|e| panic!("{call}: {e:?}")) {
                Call::List => "List",
                Call::Look { .. } => "Look",
                Call::Access { .. } => "Access",
                Call::Refresh { .. } => "Refresh",
            };
            assert_eq!(name, call);
            for leave in parameters.keys() {
                assert_eq!(with(Some(leave)), Err(BadCall::Malformed), "{call} without {leave}");
            }
        }

        let reasons = Reason::ALL.iter().map(|r| format!("{r:?}")).collect::<BTreeSet<_>>();
        assert_eq!(reasons, errors);
    }
}
