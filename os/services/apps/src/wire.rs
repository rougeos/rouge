//! The calls and answers. Their names and types are those of the interface
//! file, com.rougeos.Apps.varlink, which a test below holds this code to; what
//! they mean is in os/docs/apps-service.md. The App Store codes against both:
//! a change here is a change there first.

use crate::framework::TooOld;
use crate::reasons::Why;
use serde::{Deserialize, Serialize};
use serde_json::value::RawValue;
use std::collections::BTreeSet;

pub const INTERFACE: &str = "com.rougeos.Apps";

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
    SourceOff, UnknownApp, InImage, NoCatalogue, NoRoom, Failed, Reserved,
    AlreadyInstalled, OtherSource, NotInstalled, Changed, Busy, UnknownJob,
    TooLate, NoRuntime, NoFramework, Interrupted,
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
    /// `is_bare`: without what the person allowed the app. Never read from a
    /// caller: the service says it for Software.
    Access { id: String, is_bare: bool },
    About { id: String },
    Read { id: String },
    Links { scheme: String },
    Refresh { source: String, more: bool },
    Change(Ask),
    Cancel { job: String },
    Watch { more: bool },
    Settings,
    SetUpdates { on: bool },
    SettingsPages,
    FileKinds { languages: Vec<String> },
    Text(Marked),
    Art { size: u32, of: Pictures },
    /// The service's own, for `UpdateAll`: no caller can send it.
    Newer,
    /// The service's own: the ids of all that is installed.
    Installed,
    /// The service's own: the languages to fetch besides the session's.
    Speak { before: Vec<String>, now: Vec<String> },
}

impl Call {
    pub fn asks_a_source(&self) -> bool {
        matches!(self, Call::Look { .. } | Call::Refresh { .. } | Call::Newer)
    }
}

/// The catalogue of a source, by the marks that `List` gave.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Marked {
    pub source: String,
    pub source_mark: String,
    pub catalogue_mark: String,
}

/// The build of an installed app, as `List` gave it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct InstalledIcon {
    pub id: String,
    pub place: Place,
    pub commit: String,
}

/// Which pictures are asked for.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Pictures {
    /// Of a catalogue, each by its file's name.
    Catalogue(Marked, Vec<String>),
    Installed(Vec<InstalledIcon>),
}

impl Pictures {
    pub fn count(&self) -> usize {
        match self {
            Pictures::Catalogue(_, names) => names.len(),
            Pictures::Installed(all) => all.len(),
        }
    }
}

/// A call that changes something: what its job is to do. The same call again
/// is an equal one.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Ask {
    Install { id: String, source: String, commit: String },
    Update { id: String, installations: Option<BTreeSet<String>> },
    /// What several apps share. The service's own, part of `All`.
    Shared,
    All,
    Remove { id: String, installations: BTreeSet<String> },
}

impl Ask {
    /// The one app that it is about.
    pub fn id(&self) -> Option<&str> {
        match self {
            Ask::Install { id, .. } | Ask::Update { id, .. } | Ask::Remove { id, .. } => Some(id),
            Ask::Shared | Ask::All => None,
        }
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
struct Languages {
    languages: Vec<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct OneApp {
    id: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct OneScheme {
    scheme: String,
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

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct OneBuild {
    id: String,
    source: String,
    commit: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Installations {
    id: String,
    installations: Option<Vec<String>>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct OneJob {
    job: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Switch {
    on: bool,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct CatalogueIcons {
    source: String,
    source_mark: String,
    catalogue_mark: String,
    names: Vec<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct OneSize<'a> {
    size: u32,
    #[serde(borrow)]
    catalogue: Option<&'a RawValue>,
    #[serde(borrow)]
    installed: Option<Vec<&'a RawValue>>,
}

/// The sides of the pictures of a catalogue.
const SIZES: [u32; 2] = [64, 128];
/// How many pictures one call may ask for.
const NAMES_MAX: usize = 24;
const INSTALLED_MAX: usize = 16;
/// The most languages that `FileKinds` is asked names in.
const LANGUAGES_MAX: usize = 8;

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

/// A build, as `Look` gives it.
fn is_commit(s: &str) -> bool {
    s.len() == 64 && s.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

/// A name that this service made: a job's, or an installation's.
fn is_ours(s: &str) -> bool {
    !s.is_empty() && s.len() <= 64 && s.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')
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
    match interface {
        INTERFACE => (INTERFACE, call(method, &frame)),
        _ => (INTERFACE, Err(BadCall::NoSuchInterface(interface.into()))),
    }
}

fn call(method: &str, frame: &Frame) -> Result<Call, BadCall> {
    let parameters = frame.parameters.map_or("{}", |p| p.get());
    let id = |id: String| if is_app_id(&id) { Ok(id) } else { Err(BadCall::Malformed) };
    let source = |source: String| if is_source_name(&source) { Ok(source) } else { Err(BadCall::Malformed) };
    match method {
        "List" => object::<Nothing>(parameters).map(|_| Call::List),
        "Read" => object::<OneApp>(parameters).and_then(|p| Ok(Call::Read { id: id(p.id)? })),
        "Look" => object::<AppOfSource>(parameters).and_then(|p| Ok(Call::Look { id: id(p.id)?, source: source(p.source)? })),
        "Access" => object::<OneApp>(parameters).and_then(|p| Ok(Call::Access { id: id(p.id)?, is_bare: false })),
        "About" => object::<OneApp>(parameters).and_then(|p| Ok(Call::About { id: id(p.id)? })),
        "Links" => object::<OneScheme>(parameters).and_then(|p| if crate::links::is_scheme(&p.scheme) { Ok(Call::Links { scheme: p.scheme }) } else { Err(BadCall::Malformed) }),
        "Refresh" => object::<OneSource>(parameters).and_then(|p| Ok(Call::Refresh { source: source(p.source)?, more: frame.more == Some(true) })),
        "Install" => object::<OneBuild>(parameters).and_then(|p| {
            let commit = if is_commit(&p.commit) { Ok(p.commit) } else { Err(BadCall::Malformed) };
            Ok(Call::Change(Ask::Install { id: id(p.id)?, source: source(p.source)?, commit: commit? }))
        }),
        "Update" => object::<Installations>(parameters).and_then(|p| Ok(Call::Change(Ask::Update { id: id(p.id)?, installations: p.installations.map(installations).transpose()? }))),
        "UpdateAll" => object::<Nothing>(parameters).map(|_| Call::Change(Ask::All)),
        "Remove" => object::<Installations>(parameters)
            .and_then(|p| Ok(Call::Change(Ask::Remove { id: id(p.id)?, installations: installations(p.installations.ok_or(BadCall::Malformed)?)? }))),
        "Cancel" => object::<OneJob>(parameters).and_then(|p| if is_ours(&p.job) { Ok(Call::Cancel { job: p.job }) } else { Err(BadCall::Malformed) }),
        "Watch" => object::<Nothing>(parameters).map(|_| Call::Watch { more: frame.more == Some(true) }),
        "Settings" => object::<Nothing>(parameters).map(|_| Call::Settings),
        "SettingsPages" => object::<Nothing>(parameters).map(|_| Call::SettingsPages),
        "FileKinds" => object::<Languages>(parameters).and_then(|p| {
            let is_right = p.languages.len() <= LANGUAGES_MAX && p.languages.iter().all(|t| crate::description::is_tag(t));
            if is_right { Ok(Call::FileKinds { languages: p.languages }) } else { Err(BadCall::Malformed) }
        }),
        "SetUpdates" => object::<Switch>(parameters).map(|p| Call::SetUpdates { on: p.on }),
        // Both answer in parts, and what cannot take those cannot be answered.
        "Text" | "Art" if frame.more != Some(true) => Err(BadCall::Malformed),
        "Text" => object::<Marked>(parameters).and_then(|of| Ok(Call::Text(Marked { source: source(of.source)?, ..of }))),
        "Art" => object::<OneSize>(parameters).and_then(|p| Ok(Call::Art { size: p.size, of: pictures(p)? })),
        _ => Err(BadCall::NoSuchMethod),
    }
}

/// A name in a catalogue is a stranger's, and may be anything: one that no file can
/// have is a picture that is not there.
fn pictures(asked: OneSize) -> Result<Pictures, BadCall> {
    if !SIZES.contains(&asked.size) {
        return Err(BadCall::Malformed);
    }
    let of = match (asked.catalogue, asked.installed) {
        (Some(of), None) => {
            let CatalogueIcons { source, source_mark, catalogue_mark, names } = object(of.get())?;
            Pictures::Catalogue(Marked { source, source_mark, catalogue_mark }, names)
        }
        (None, Some(all)) => Pictures::Installed(all.iter().map(|i| object(i.get())).collect::<Result<_, _>>()?),
        _ => return Err(BadCall::Malformed),
    };
    let is_right = match &of {
        Pictures::Catalogue(of, names) => is_source_name(&of.source) && (1..=NAMES_MAX).contains(&names.len()),
        Pictures::Installed(all) => (1..=INSTALLED_MAX).contains(&all.len()) && all.iter().all(|i| is_app_id(&i.id) && is_commit(&i.commit)),
    };
    if is_right { Ok(of) } else { Err(BadCall::Malformed) }
}

/// The set of an app's installations, as `List` gave them. An empty one is
/// none: a guard that says nothing.
fn installations(all: Vec<String>) -> Result<BTreeSet<String>, BadCall> {
    if all.is_empty() || !all.iter().all(|i| is_ours(i)) {
        return Err(BadCall::Malformed);
    }
    Ok(all.into_iter().collect())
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

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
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
    /// When the installed build was made. Seconds since 1970, here and below.
    pub date: Or<u64>,
    /// Told from any other install of the app.
    pub installation: Or<String>,
    pub installed: Or<u64>,
    /// The app's other branches in the account.
    pub others: Vec<Other>,
    /// The builds that are open.
    pub open: Vec<Open>,
    /// Whether one of them is not the installed one.
    pub restart: Or<bool>,
    /// Whether its folder has data: `yes`, `no`, or `not-known`.
    pub has_data: &'static str,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Other {
    pub branch: String,
    pub source: String,
    pub installation: Or<String>,
}

impl Serialize for Other {
    fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        use serde::ser::SerializeMap;
        let mut m = s.serialize_map(None)?;
        m.serialize_entry("branch", &self.branch)?;
        m.serialize_entry("source", &self.source)?;
        or_missing!(m, "installation" => self.installation);
        m.end()
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Open {
    pub commit: Or<String>,
    pub version: Or<String>,
    pub date: Or<u64>,
    /// How many times it is open.
    pub count: u64,
}

impl Serialize for Open {
    fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        use serde::ser::SerializeMap;
        let mut m = s.serialize_map(None)?;
        or_missing!(m, "commit" => self.commit, "version" => self.version, "date" => self.date);
        m.serialize_entry("count", &self.count)?;
        m.end()
    }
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
        or_missing!(m, "update" => self.update, "date" => self.date, "installation" => self.installation, "installed" => self.installed);
        m.serialize_entry("others", &self.others)?;
        m.serialize_entry("open", &self.open)?;
        or_missing!(m, "restart" => self.restart);
        m.serialize_entry("has_data", &self.has_data)?;
        m.end()
    }
}

#[derive(Debug, PartialEq, Eq)]
pub struct Catalogue {
    pub path: String,
    /// Seconds since 1970.
    pub asked: u64,
    pub mark: Or<String>,
    /// The mark of the source that supplied it.
    pub source_mark: Or<String>,
}

impl Serialize for Catalogue {
    fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        use serde::ser::SerializeMap;
        let mut m = s.serialize_map(None)?;
        m.serialize_entry("path", &self.path)?;
        m.serialize_entry("asked", &self.asked)?;
        or_missing!(m, "mark" => self.mark, "source_mark" => self.source_mark);
        m.end()
    }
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
    /// Why the catalogue is missing or old: `fetching`, `offline`, `failed` or
    /// `metered`.
    pub fetch: Option<String>,
    pub mark: Or<String>,
}

impl Serialize for SourceState {
    fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        use serde::ser::SerializeMap;
        let mut m = s.serialize_map(None)?;
        m.serialize_entry("name", &self.name)?;
        m.serialize_entry("title", &self.title)?;
        m.serialize_entry("ours", &self.ours)?;
        m.serialize_entry("state", if self.is_on { "on" } else { "off" })?;
        or_missing!(m, "branch" => self.branch, "catalogue" => self.catalogue, "mark" => self.mark);
        if let Some(fetch) = &self.fetch {
            m.serialize_entry("catalogue_fetch", fetch)?;
        }
        m.end()
    }
}

/// One app, as `Read` answers: in one of the two, with `List`'s words on how
/// whole the reading was.
#[derive(Debug, PartialEq, Eq)]
pub struct ReadAnswer {
    pub app: Option<App>,
    pub kept: Option<KeptApp>,
    pub image_apps: &'static str,
    pub kept_apps: &'static str,
    pub open_mark: Or<String>,
}

impl Serialize for ReadAnswer {
    fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        use serde::ser::SerializeMap;
        let mut m = s.serialize_map(None)?;
        if let Some(app) = &self.app {
            m.serialize_entry("app", app)?;
        }
        if let Some(kept) = &self.kept {
            m.serialize_entry("kept", kept)?;
        }
        m.serialize_entry("image_apps", &self.image_apps)?;
        m.serialize_entry("kept_apps", &self.kept_apps)?;
        or_missing!(m, "open_mark" => self.open_mark);
        m.end()
    }
}

/// An app that was removed and whose data is kept.
#[derive(Debug, PartialEq, Eq)]
pub struct KeptApp {
    pub id: String,
    pub name: Or<String>,
    /// The file of its picture.
    pub icon: Or<String>,
    pub removed: u64,
    pub branches: Vec<KeptBranch>,
    /// Whether a build of it is still open. False counts only with `open_mark`.
    pub running: bool,
    /// `yes`, `no`, or `not-known`.
    pub has_data: &'static str,
}

impl Serialize for KeptApp {
    fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        use serde::ser::SerializeMap;
        let mut m = s.serialize_map(None)?;
        m.serialize_entry("id", &self.id)?;
        or_missing!(m, "name" => self.name, "icon" => self.icon);
        m.serialize_entry("removed", &self.removed)?;
        m.serialize_entry("branches", &self.branches)?;
        m.serialize_entry("running", &self.running)?;
        m.serialize_entry("has_data", &self.has_data)?;
        m.end()
    }
}

#[derive(Debug, PartialEq, Eq, Serialize)]
pub struct KeptBranch {
    pub branch: String,
    pub source: String,
    pub installation: String,
}

#[derive(Debug, PartialEq, Eq)]
pub struct ListAnswer {
    pub apps: Vec<App>,
    pub kept: Vec<KeptApp>,
    /// How many more are kept than `kept` has.
    pub kept_left_out: u64,
    /// Whether the index of the kept apps could be read: `known`, or `not-known`.
    pub kept_apps: &'static str,
    /// Whether the image's apps could be read: `known`, or `not-known`.
    pub image_apps: &'static str,
    pub shared_disk: Or<u64>,
    pub sources: Vec<SourceState>,
    pub open_mark: Or<String>,
    pub sources_mark: Or<String>,
}

impl Serialize for ListAnswer {
    fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        use serde::ser::SerializeMap;
        let mut m = s.serialize_map(None)?;
        m.serialize_entry("apps", &self.apps)?;
        m.serialize_entry("kept", &self.kept)?;
        m.serialize_entry("kept_left_out", &self.kept_left_out)?;
        m.serialize_entry("kept_apps", &self.kept_apps)?;
        m.serialize_entry("image_apps", &self.image_apps)?;
        or_missing!(m, "shared_disk" => self.shared_disk);
        m.serialize_entry("sources", &self.sources)?;
        or_missing!(m, "open_mark" => self.open_mark, "sources_mark" => self.sources_mark);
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

/// A folder of the person's that an app is asked about by itself.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Folder {
    pub name: String,
    pub level: FolderLevel,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub missing: Option<bool>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum FolderLevel {
    Read,
    Write,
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
    /// The words that its first start would ask about on this image.
    pub asks: Or<Vec<String>>,
    /// Which folders `files` is about, where it is not all of them. Never says
    /// which of them the person has.
    pub folders: Option<Vec<Folder>>,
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
        or_missing!(m, "can" => self.can, "permissions" => self.permissions, "asks" => self.asks);
        if let Some(folders) = &self.folders {
            m.serialize_entry("folders", folders)?;
        }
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
    /// The person was not asked about this install yet.
    pub first_start: Or<bool>,
    /// The words that the app declares.
    pub asks: Or<Vec<String>>,
    /// Which folders `files` is about, where it is not all of them.
    pub folders: Option<Vec<Folder>>,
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
        or_missing!(m, "access" => self.access, "first_start" => self.first_start, "asks" => self.asks);
        if let Some(folders) = &self.folders {
            m.serialize_entry("folders", folders)?;
        }
        m.end()
    }
}

/// Whether it is known who publishes an app.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Maker {
    Ours,
    Confirmed,
    NotConfirmed,
}

/// Whose a kind of link is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum KindOf {
    App,
    System,
}

#[derive(Debug, PartialEq, Eq, Serialize)]
pub struct LinksAnswer {
    pub scheme: String,
    pub kind: KindOf,
    pub apps: Vec<Claimant>,
}

/// An installed app that declares a kind of link.
#[derive(Debug, PartialEq, Eq)]
pub struct Claimant {
    pub id: String,
    pub name: Or<String>,
    pub source: String,
    pub place: Place,
    /// As `App`'s.
    pub installation: Or<String>,
    /// The desktop entries that declare it, without `.desktop`.
    pub entries: Vec<String>,
}

impl Serialize for Claimant {
    fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        use serde::ser::SerializeMap;
        let mut m = s.serialize_map(None)?;
        m.serialize_entry("id", &self.id)?;
        or_missing!(m, "name" => self.name);
        m.serialize_entry("source", &self.source)?;
        m.serialize_entry("place", &self.place)?;
        or_missing!(m, "installation" => self.installation);
        m.serialize_entry("entries", &self.entries)?;
        m.end()
    }
}

#[derive(Debug, PartialEq, Eq)]
pub struct AboutAnswer {
    pub id: String,
    pub name: Or<String>,
    /// The name is the catalogue's, not the app's own.
    pub is_listed: bool,
    pub source: String,
    /// The source's, if the image has it.
    pub title: Or<String>,
    pub maker: Maker,
    pub publisher: Option<String>,
    /// For an app of a source that the image confirms as a whole, and whose
    /// list names this build: the source made the package, not the app's maker.
    pub is_packaged_by_source: Option<bool>,
    pub running: bool,
    /// Why it wants what it wants, in its own words.
    pub reasons: Vec<Why>,
}

impl Serialize for AboutAnswer {
    fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        use serde::ser::SerializeMap;
        let mut m = s.serialize_map(None)?;
        m.serialize_entry("id", &self.id)?;
        or_missing!(m, "name" => self.name);
        if self.name.is_ok() {
            m.serialize_entry("name_from", if self.is_listed { "source" } else { "app" })?;
        }
        m.serialize_entry("source", &self.source)?;
        or_missing!(m, "title" => self.title);
        m.serialize_entry("maker", &self.maker)?;
        if let Some(publisher) = &self.publisher {
            m.serialize_entry("publisher", publisher)?;
        }
        if let Some(is_packaged) = &self.is_packaged_by_source {
            m.serialize_entry("is_packaged_by_source", is_packaged)?;
        }
        m.serialize_entry("running", &self.running)?;
        if !self.reasons.is_empty() {
            m.serialize_entry("reasons", &self.reasons)?;
        }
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

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum JobKind {
    Install,
    Update,
    UpdateAll,
    Remove,
}

/// Who asked for a job: the person, by a program of theirs, or the service.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum By {
    Person,
    Itself,
}

/// Where a job is. The last three are ends.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum JobStep {
    Waiting,
    Preparing,
    Downloading { percent: u32 },
    Installing,
    Removing,
    Done { changed: bool, restart: bool },
    Failed { error: Reason, too_old: Option<TooOld> },
    Cancelled,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Job {
    pub job: String,
    pub kind: JobKind,
    /// The app; `many`, or `shared` for what several apps need.
    pub id: Or<String>,
    pub source: Option<String>,
    pub by: By,
    pub step: JobStep,
    /// While it prepares: a source other than the app's own that is asked for
    /// the runtime.
    pub waits_for: Option<String>,
}

impl Serialize for Job {
    fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        use serde::ser::SerializeMap;
        let mut m = s.serialize_map(None)?;
        m.serialize_entry("job", &self.job)?;
        m.serialize_entry("kind", &self.kind)?;
        or_missing!(m, "id" => self.id);
        if let Some(source) = &self.source {
            m.serialize_entry("source", source)?;
        }
        m.serialize_entry("by", &self.by)?;
        let step = match self.step {
            JobStep::Waiting => "waiting",
            JobStep::Preparing => "preparing",
            JobStep::Downloading { .. } => "downloading",
            JobStep::Installing => "installing",
            JobStep::Removing => "removing",
            JobStep::Done { .. } => "done",
            JobStep::Failed { .. } => "failed",
            JobStep::Cancelled => "cancelled",
        };
        m.serialize_entry("step", step)?;
        if let Some(waits_for) = &self.waits_for {
            m.serialize_entry("waits_for", waits_for)?;
        }
        match self.step {
            JobStep::Downloading { percent } => m.serialize_entry("percent", &percent)?,
            JobStep::Done { changed, restart } => {
                m.serialize_entry("changed", &changed)?;
                m.serialize_entry("restart", &restart)?;
            }
            JobStep::Failed { error, too_old } => {
                m.serialize_entry("error", &error)?;
                if let Some(too_old) = too_old {
                    m.serialize_entry("too_old", &too_old)?;
                }
            }
            _ => {}
        }
        m.end()
    }
}

#[derive(Debug, PartialEq, Eq, Serialize)]
pub struct Started {
    pub job: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Updates {
    On,
    Off,
}

/// Whether the service makes updates by itself.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Setting(pub Or<Updates>);

impl Serialize for Setting {
    fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        use serde::ser::SerializeMap;
        let mut m = s.serialize_map(None)?;
        or_missing!(m, "updates" => self.0);
        m.end()
    }
}

#[derive(Debug, PartialEq, Eq)]
pub struct WatchAnswer {
    /// The newest first.
    pub jobs: Vec<Job>,
    pub updates: Setting,
    pub open_mark: Or<String>,
    pub sources_mark: Or<String>,
}

impl Serialize for WatchAnswer {
    fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        use serde::ser::SerializeMap;
        let mut m = s.serialize_map(None)?;
        m.serialize_entry("jobs", &self.jobs)?;
        or_missing!(m, "updates" => self.updates.0, "open_mark" => self.open_mark, "sources_mark" => self.sources_mark);
        m.end()
    }
}

/// What one of our apps says of its settings (description.rs).
#[derive(Debug, Serialize)]
pub struct SettingsPage {
    pub id: String,
    pub commit: String,
    pub place: Place,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<serde_json::Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unusable: Option<&'static str>,
}

#[derive(Debug, Serialize)]
pub struct PagesAnswer {
    pub pages: Vec<SettingsPage>,
}

/// A kind of file that an installed app brings (kinds.rs).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct FileKind {
    pub app: String,
    pub kind: String,
    pub extensions: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<std::collections::BTreeMap<String, String>>,
}

#[derive(Debug, Serialize)]
pub struct FileKindsAnswer {
    pub kinds: Vec<FileKind>,
}

/// An answer that says only that it is done.
#[derive(Debug, PartialEq, Eq, Serialize)]
pub struct Empty {}

#[derive(Serialize)]
struct Answer<'a, T> {
    parameters: &'a T,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    continues: bool,
}

/// How an answer in parts ends.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum End {
    Done,
    Changed,
}

/// One of the answers of `Text` or `Art`.
#[derive(Debug, Serialize)]
#[serde(untagged)]
pub enum Part {
    Text { size: u64, bytes: String },
    Picture { picture: Picture },
    End { end: End },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum PictureKind {
    Png,
    Svg,
}

#[derive(Debug, Serialize)]
#[serde(untagged)]
pub enum Picture {
    There { item: usize, kind: PictureKind, bytes: String },
    Missing { item: usize, bytes_missing: &'static str },
}

/// An answer's bytes; `Failed` for one over the bound.
pub fn answer<T: Serialize>(parameters: &T, continues: bool) -> Result<Vec<u8>, Reason> {
    match serde_json::to_vec(&Answer { parameters, continues }) {
        Ok(b) if b.len() <= ANSWER_MAX => Ok(b),
        Ok(b) => {
            rouge_peer::log!("rouge-apps: an answer of {} bytes is over the bound", b.len());
            Err(Reason::Failed)
        }
        Err(e) => {
            rouge_peer::log!("rouge-apps: an answer could not be written: {e}");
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
    fn the_kinds_of_file_are_asked_in_eight_languages_at_most() {
        let ask = |languages: &str| p(&format!(r#"{{"method":"{INTERFACE}.FileKinds","parameters":{{"languages":{languages}}}}}"#));
        let eight = r#"["de","en-GB","es","fr","it","ja","pt-BR","zh-Hant-TW"]"#;
        assert!(ask("[]").is_ok() && ask(eight).is_ok());
        for bad in [eight.replace(']', r#","nl"]"#), r#"["pt_BR"]"#.into(), r#"[""]"#.into(), r#"["e"]"#.into(), r#""fr""#.into()] {
            assert_eq!(ask(&bad), Err(BadCall::Malformed), "{bad}");
        }
    }

    #[test]
    fn calls_are_typed() {
        assert_eq!(p(r#"{"method":"com.rougeos.Apps.List"}"#), Ok(Call::List));
        assert_eq!(p(r#"{"method":"com.rougeos.Apps.List","parameters":{}}"#), Ok(Call::List));
        assert_eq!(
            p(r#"{"method":"com.rougeos.Apps.Look","parameters":{"id":"org.example.Editor","source":"flathub"}}"#),
            Ok(Call::Look { id: "org.example.Editor".into(), source: "flathub".into() })
        );
        assert_eq!(p(r#"{"method":"com.rougeos.Apps.Access","parameters":{"id":"org.example.Editor"}}"#), Ok(Call::Access { id: "org.example.Editor".into(), is_bare: false }));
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

    #[test]
    fn what_changes_an_app_is_held_to_its_form() {
        let commit = "0f".repeat(32);
        let call = |method: &str, parameters: &str| p(&format!(r#"{{"method":"com.rougeos.Apps.{method}","parameters":{parameters}}}"#));
        let set = |all: &[&str]| all.iter().map(|i| i.to_string()).collect::<BTreeSet<_>>();
        assert_eq!(
            call("Install", &format!(r#"{{"id":"a.b.C","source":"s","commit":"{commit}"}}"#)),
            Ok(Call::Change(Ask::Install { id: "a.b.C".into(), source: "s".into(), commit: commit.clone() }))
        );
        assert_eq!(call("Update", r#"{"id":"a.b.C"}"#), Ok(Call::Change(Ask::Update { id: "a.b.C".into(), installations: None })));
        // A set: the order means nothing, so it is the same call.
        for order in [r#"["1-a","2-b"]"#, r#"["2-b","1-a","1-a"]"#] {
            let parameters = format!(r#"{{"id":"a.b.C","installations":{order}}}"#);
            assert_eq!(call("Remove", &parameters), Ok(Call::Change(Ask::Remove { id: "a.b.C".into(), installations: set(&["1-a", "2-b"]) })));
            assert_eq!(call("Update", &parameters), Ok(Call::Change(Ask::Update { id: "a.b.C".into(), installations: Some(set(&["1-a", "2-b"])) })));
        }
        for (method, bad) in [
            ("Install", r#"{"id":"a.b.C","source":"s"}"#.to_string()),
            ("Install", format!(r#"{{"id":"a.b.C","source":"s","commit":"{}"}}"#, &commit[1..])),
            ("Install", format!(r#"{{"id":"a.b.C","source":"s","commit":"{}"}}"#, commit.to_uppercase())),
            ("Remove", r#"{"id":"a.b.C"}"#.into()),
            ("Remove", r#"{"id":"a.b.C","installations":[]}"#.into()),
            ("Update", r#"{"id":"a.b.C","installations":[]}"#.into()),
            ("Remove", r#"{"id":"a.b.C","installations":["../x"]}"#.into()),
            ("Cancel", r#"{"job":""}"#.into()),
            ("SetUpdates", r#"{"on":"yes"}"#.into()),
        ] {
            assert_eq!(call(method, &bad), Err(BadCall::Malformed), "{method} {bad}");
        }
    }

    #[test]
    fn pictures_are_asked_for_in_one_way() {
        let asks = |parameters: &str| p(&format!(r#"{{"method":"com.rougeos.Apps.Art","parameters":{parameters},"more":true}}"#));
        let commit = "0f".repeat(32);
        let names = |n: usize| format!(r#"{{"source":"s","source_mark":"a","catalogue_mark":"b","names":[{}]}}"#, vec![r#""../x""#; n].join(","));
        let icon = |id: &str, place: &str, commit: &str| format!(r#"{{"id":"{id}","place":"{place}","commit":"{commit}"}}"#);
        let icons = |n: usize| vec![icon("a.b.C", "image", &commit); n].join(",");
        let of = Marked { source: "s".into(), source_mark: "a".into(), catalogue_mark: "b".into() };
        // No name is refused here: a stranger wrote it.
        assert_eq!(asks(&format!(r#"{{"size":64,"catalogue":{}}}"#, names(24))), Ok(Call::Art { size: 64, of: Pictures::Catalogue(of, vec!["../x".into(); 24]) }));
        let one = InstalledIcon { id: "a.b.C".into(), place: Place::Image, commit: commit.clone() };
        assert_eq!(asks(&format!(r#"{{"size":128,"installed":[{}]}}"#, icons(16))), Ok(Call::Art { size: 128, of: Pictures::Installed(vec![one; 16]) }));
        for bad in [
            r#"{"size":64}"#.into(),
            format!(r#"{{"catalogue":{}}}"#, names(1)),
            format!(r#"{{"size":48,"catalogue":{}}}"#, names(1)),
            format!(r#"{{"size":"64","catalogue":{}}}"#, names(1)),
            format!(r#"{{"size":64,"catalogue":{},"installed":[{}]}}"#, names(1), icons(1)),
            format!(r#"{{"size":64,"catalogue":{}}}"#, names(0)),
            format!(r#"{{"size":64,"catalogue":{}}}"#, names(25)),
            format!(r#"{{"size":64,"catalogue":{}}}"#, names(1).replace(r#""s""#, r#""../s""#)),
            r#"{"size":64,"catalogue":["s","a","b",["x.png"]]}"#.into(),
            r#"{"size":64,"catalogue":{"source":"s","names":["x.png"]}}"#.into(),
            r#"{"size":64,"installed":[]}"#.into(),
            format!(r#"{{"size":64,"installed":[{}]}}"#, icons(17)),
            format!(r#"{{"size":64,"installed":[{}]}}"#, icon("../C", "image", &commit)),
            format!(r#"{{"size":64,"installed":[{}]}}"#, icon("a.b.C", "elsewhere", &commit)),
            format!(r#"{{"size":64,"installed":[{}]}}"#, icon("a.b.C", "account", "../..")),
        ] {
            assert_eq!(asks(&bad), Err(BadCall::Malformed), "{bad}");
        }
    }

    // What the readers of this interface test themselves with: each request is one
    // here, and each answer is written as here.
    #[test]
    fn the_examples_are_exchanges_of_this_code() {
        let mut names = BTreeSet::new();
        for line in include_str!("../examples.jsonl").lines() {
            let example: serde_json::Value = serde_json::from_str(line).unwrap();
            let name = example["name"].as_str().unwrap();
            assert!(names.insert(name.to_string()), "{name}: twice");
            let answers = example["answers"].as_array().unwrap();
            let error = |a: &serde_json::Value| a["error"].as_str().map(|e| e.strip_prefix("com.rougeos.Apps.").unwrap().to_string());
            let first = answers.first().and_then(error);

            let request = example["request"].to_string();
            assert!(request.len() <= CALL_MAX, "{name}");
            match p(&request) {
                Err(BadCall::Malformed) => assert_eq!(first.as_deref(), Some("BadRequest"), "{name}"),
                Err(other) => panic!("{name}: {other:?}"),
                Ok(call) => {
                    let is_read_only = matches!(call, Call::Text(_) | Call::Art { .. });
                    assert_eq!((is_read_only, first.as_deref() == Some("NotAllowed"), first.as_deref() == Some("BadRequest")), (is_read_only, !is_read_only, false), "{name}");
                }
            }

            let ends = answers.last().is_some_and(|last| last.get("continues").is_none());
            assert_eq!(ends, example.get("closed_by").is_none(), "{name}");
            for given in answers {
                let text = |v: &serde_json::Value| v.as_str().unwrap().to_string();
                let is = |v: &serde_json::Value| v.get("continues").is_some();
                let (parameters, picture) = (&given["parameters"], &given["parameters"]["picture"]);
                let ours = if let Some(reason) = error(given) {
                    super::error(INTERFACE, *Reason::ALL.iter().find(|r| format!("{r:?}") == reason).unwrap())
                } else if let Some(end) = parameters.get("end") {
                    let end = if end == "done" { End::Done } else { End::Changed };
                    answer(&Part::End { end }, is(given)).unwrap()
                } else if picture.is_object() {
                    let item = picture["item"].as_u64().unwrap() as usize;
                    let picture = match picture.get("kind") {
                        Some(kind) => Picture::There { item, kind: if kind == "png" { PictureKind::Png } else { PictureKind::Svg }, bytes: text(&picture["bytes"]) },
                        None => Picture::Missing { item, bytes_missing: "unavailable" },
                    };
                    answer(&Part::Picture { picture }, is(given)).unwrap()
                } else {
                    answer(&Part::Text { size: parameters["size"].as_u64().unwrap(), bytes: text(&parameters["bytes"]) }, is(given)).unwrap()
                };
                assert_eq!(serde_json::from_slice::<serde_json::Value>(&ours).unwrap(), *given, "{name}");
            }
        }
        assert!(names.len() > 20, "{names:?}");
    }

    #[test]
    fn it_answers_its_name() {
        assert_eq!(parse(br#"{"method":"com.rougeos.Apps.List"}"#), (INTERFACE, Ok(Call::List)));
        let (asked, bad) = parse(br#"{"method":"com.rougeos.Apps.Look"}"#);
        assert_eq!((asked, bad), (INTERFACE, Err(BadCall::Malformed)));
        assert_eq!(error(asked, Reason::BadRequest), br#"{"error":"com.rougeos.Apps.BadRequest","parameters":{}}"#);
    }

    #[test]
    fn a_method_it_does_not_have() {
        for method in ["Newer", "Installed", "Speak", "Erase", "list", ""] {
            assert_eq!(p(&format!(r#"{{"method":"com.rougeos.Apps.{method}"}}"#)), Err(BadCall::NoSuchMethod), "{method}");
        }
    }

    #[test]
    fn an_interface_it_does_not_have() {
        for (method, interface) in [
            ("com.rougeos.Apps", "com.rougeos"),
            ("com.rougeos.AppsList", "com.rougeos"),
            ("com.rougeos.Apps.List.More", "com.rougeos.Apps.List"),
            // Its first name, until T1159.
            ("io.rouge.Apps.List", "io.rouge.Apps"),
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

    #[test]
    fn a_kind_of_link_is_asked_by_its_scheme() {
        let ask = |scheme: &str| p(&format!(r#"{{"method":"com.rougeos.Apps.Links","parameters":{{"scheme":"{scheme}"}}}}"#));
        assert!(matches!(ask("example"), Ok(Call::Links { .. })) && matches!(ask("mailto"), Ok(Call::Links { .. })));
        for bad in ["", "x", "Example", "example:", "example://x", "a b"] {
            assert_eq!(ask(bad).err(), Some(BadCall::Malformed), "{bad:?}");
        }
    }

    // The exchanges that the page gives the desktop (os/docs/apps-service.md,
    // "Links()"), each request and answer a line.
    #[test]
    fn the_pages_examples_of_links_are_of_this_code() {
        let page = include_str!("../../../docs/apps-service.md");
        let part = page.split_once("## Links(scheme)").unwrap().1;
        let lines: Vec<serde_json::Value> = part.split_once("```jsonl\n").unwrap().1.split_once("```").unwrap().0.lines().map(|l| serde_json::from_str(l).unwrap()).collect();
        assert_eq!(lines.len(), 3);
        for line in lines {
            let (request, given) = (line["request"].to_string(), &line["answer"]);
            let ours: serde_json::Value = match p(&request) {
                Ok(Call::Links { scheme }) => {
                    let text = |v: &serde_json::Value| v.as_str().unwrap().to_string();
                    let apps: Vec<Claimant> = given["parameters"]["apps"].as_array().unwrap().iter().map(|a| Claimant {
                        id: text(&a["id"]),
                        name: Ok(text(&a["name"])),
                        source: text(&a["source"]),
                        place: if a["place"] == "account" { Place::Account } else { Place::Image },
                        installation: a["installation"].as_str().map(String::from).ok_or("not-recorded"),
                        entries: a["entries"].as_array().unwrap().iter().map(text).collect(),
                    }).collect();
                    let kind = if crate::links::is_system(&scheme) { KindOf::System } else { KindOf::App };
                    serde_json::from_slice(&answer(&LinksAnswer { scheme, kind, apps }, false).unwrap()).unwrap()
                }
                other => panic!("{request}: {other:?}"),
            };
            assert_eq!(&ours, given);
        }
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
            date: Ok(9),
            installation: Ok("1f-2".into()),
            installed: Ok(8),
            others: vec![Other { branch: "beta".into(), source: "flathub".into(), installation: Ok("1f-3".into()) }],
            open: vec![Open { commit: Ok("b".into()), version: Err("not-known"), date: Ok(7), count: 2 }],
            restart: Ok(true),
            has_data: "yes",
        };
        let source = SourceState { name: "flathub".into(), title: "Flathub".into(), ours: false, is_on: true, branch: Err("not-given"), catalogue: Err("never-fetched"), fetch: None, mark: Ok("0c".into()) };
        let kept = KeptApp { id: "org.example.Old".into(), name: Ok("Old".into()), icon: Err("not-given"), removed: 9, branches: vec![KeptBranch { branch: "stable".into(), source: "flathub".into(), installation: "ab".into() }], running: true, has_data: "not-known" };
        assert_eq!(
            text(answer(&ListAnswer { apps: vec![app], kept: vec![kept], kept_left_out: 2, kept_apps: "known", image_apps: "known", shared_disk: Ok(7), sources: vec![source], open_mark: Ok("0a".into()), sources_mark: Ok("0b".into()) }, false).unwrap()),
            concat!(
                r#"{"parameters":{"apps":[{"id":"org.example.Editor","name":"Editor","version_missing":"not-given","source":"flathub","commit":"c","#,
                r#""disk":5,"place":"account","in_image":false,"running":true,"update_missing":"never-asked","date":9,"installation":"1f-2","installed":8,"#,
                r#""others":[{"branch":"beta","source":"flathub","installation":"1f-3"}],"open":[{"commit":"b","version_missing":"not-known","date":7,"count":2}],"#,
                r#""restart":true,"has_data":"yes"}],"kept":[{"id":"org.example.Old","name":"Old","icon_missing":"not-given","removed":9,"#,
                r#""branches":[{"branch":"stable","source":"flathub","installation":"ab"}],"running":true,"has_data":"not-known"}],"kept_left_out":2,"kept_apps":"known","image_apps":"known","shared_disk":7,"#,
                r#""sources":[{"name":"flathub","title":"Flathub","ours":false,"state":"on","branch_missing":"not-given","catalogue_missing":"never-fetched","mark":"0c"}],"open_mark":"0a","sources_mark":"0b"}}"#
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
            asks: Ok(vec!["files".into()]),
            folders: Some(vec![Folder { name: "xdg-download".into(), level: FolderLevel::Write, missing: None }]),
        };
        assert_eq!(
            text(answer(&look, false).unwrap()),
            concat!(
                r#"{"parameters":{"id":"org.example.Editor","source":"flathub","branch":"stable","name_missing":"no-catalogue","developer_missing":"no-catalogue","#,
                r#""version_missing":"no-catalogue","commit":"c","download":1,"disk":2,"brings":[{"id":"org.example.Platform","branch":"1","download":3,"disk":4}],"#,
                r#""can":"yes","permissions_missing":"rules-not-readable","asks":["files"],"folders":[{"name":"xdg-download","level":"write"}]}}"#
            )
        );
        let what = |name: &str| Permission { kind: PermissionKind::Device, name: name.into(), level: None, only_if: vec![] };
        let folder = Permission { kind: PermissionKind::Folder, level: Some("read".into()), only_if: vec!["has-wayland".into()], ..what("~/x") };
        let gets = vec![Given { what: folder, from: From::Image, asked: false }];
        let about = AboutAnswer { id: "a".into(), name: Ok("A".into()), is_listed: false, source: "s".into(), title: Err("unknown-source"), maker: Maker::NotConfirmed, publisher: None, is_packaged_by_source: None, running: false, reasons: vec![] };
        assert_eq!(
            text(answer(&about, false).unwrap()),
            r#"{"parameters":{"id":"a","name":"A","name_from":"app","source":"s","title_missing":"unknown-source","maker":"not_confirmed","running":false}}"#
        );
        let access = AccessAnswer {
            id: "a".into(),
            place: Place::Image,
            source: "s".into(),
            branch: "stable".into(),
            commit: "c".into(),
            access: Ok(Permissions { gets, refused: vec![Refused { what: what("all"), part: vec![what("dri")] }] }),
            first_start: Err("answers-not-readable"),
            asks: Ok(vec![]),
            folders: Some(vec![Folder { name: "~/files/Projects".into(), level: FolderLevel::Read, missing: Some(true) }]),
        };
        assert_eq!(
            text(answer(&access, false).unwrap()),
            concat!(
                r#"{"parameters":{"id":"a","place":"image","source":"s","branch":"stable","commit":"c","access":{"gets":[{"what":{"kind":"folder","name":"~/x","level":"read","#,
                r#""only_if":["has-wayland"]},"from":"image","asked":false}],"refused":[{"what":{"kind":"device","name":"all"},"part":[{"kind":"device","name":"dri"}]}]},"first_start_missing":"answers-not-readable","asks":[],"folders":[{"name":"~/files/Projects","level":"read","missing":true}]}}"#
            )
        );
        assert_eq!(text(answer(&Step::Asking, true).unwrap()), r#"{"parameters":{"step":"asking"},"continues":true}"#);
        assert_eq!(text(answer(&Step::Fetching { percent: 12 }, true).unwrap()), r#"{"parameters":{"step":"fetching","percent":12},"continues":true}"#);
        assert_eq!(text(answer(&Step::Done { changed: true }, false).unwrap()), r#"{"parameters":{"step":"done","changed":true}}"#);
        assert_eq!(text(error(INTERFACE, Reason::SourceDown)), r#"{"error":"com.rougeos.Apps.SourceDown","parameters":{}}"#);
        let job = |step| Job { job: "17".into(), kind: JobKind::Install, id: Ok("a.b.C".into()), source: Some("s".into()), by: By::Person, step, waits_for: None };
        let shared = Job { kind: JobKind::UpdateAll, id: Err("many"), source: None, by: By::Itself, ..job(JobStep::Done { changed: true, restart: false }) };
        let jobs = vec![job(JobStep::Downloading { percent: 41 }), job(JobStep::Failed { error: Reason::NoFramework, too_old: Some(TooOld::App) }), shared];
        assert_eq!(
            text(answer(&WatchAnswer { jobs, updates: Setting(Ok(Updates::On)), open_mark: Err("not-known"), sources_mark: Err("not-known") }, true).unwrap()),
            concat!(
                r#"{"parameters":{"jobs":[{"job":"17","kind":"install","id":"a.b.C","source":"s","by":"person","step":"downloading","percent":41},"#,
                r#"{"job":"17","kind":"install","id":"a.b.C","source":"s","by":"person","step":"failed","error":"NoFramework","too_old":"app"},"#,
                r#"{"job":"17","kind":"update_all","id_missing":"many","by":"itself","step":"done","changed":true,"restart":false}],"updates":"on","open_mark_missing":"not-known","sources_mark_missing":"not-known"},"continues":true}"#
            )
        );
        assert_eq!(text(answer(&Setting(Err("not-readable")), false).unwrap()), r#"{"parameters":{"updates_missing":"not-readable"}}"#);
        assert_eq!(text(answer(&Empty {}, false).unwrap()), r#"{"parameters":{}}"#);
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
            date: if is_given { Ok(1) } else { Err("not-given") },
            installation: if is_given { Ok("1-1".into()) } else { Err("not-recorded") },
            installed: if is_given { Ok(1) } else { Err("not-recorded") },
            others: vec![],
            open: vec![],
            restart: if is_given { Ok(false) } else { Err("not-known") },
            has_data: "yes",
        };
        let other = |is_given: bool| Other { branch: "beta".into(), source: "s".into(), installation: if is_given { Ok("1-1".into()) } else { Err("not-recorded") } };
        let open = |is_given: bool| {
            let given = |text: &str| if is_given { Ok(text.to_string()) } else { Err("not-known") };
            Open { commit: given("c"), version: given("1"), date: if is_given { Ok(1) } else { Err("not-known") }, count: 1 }
        };
        let job = |id: Or<String>, source: Option<String>, step| Job { job: "1".into(), kind: JobKind::Update, id, source, by: By::Itself, step, waits_for: None };
        let jobs = [
            job(Ok("a".into()), Some("s".into()), JobStep::Downloading { percent: 1 }),
            Job { waits_for: Some("t".into()), ..job(Ok("a".into()), Some("s".into()), JobStep::Preparing) },
            job(Err("shared"), None, JobStep::Done { changed: true, restart: false }),
            job(Err("many"), None, JobStep::Failed { error: Reason::NoFramework, too_old: Some(TooOld::Framework) }),
        ];
        let setting = |is_given: bool| Setting(if is_given { Ok(Updates::On) } else { Err("not-readable") });
        let mark = |is_given: bool| if is_given { Ok("0a".to_string()) } else { Err("not-known") };
        let watch = |is_given: bool| WatchAnswer { jobs: vec![], updates: setting(is_given), open_mark: mark(is_given), sources_mark: mark(is_given) };
        let catalogue = |is_given: bool| Catalogue { path: "/p".into(), asked: 1, mark: mark(is_given), source_mark: mark(is_given) };
        let source = |is_given: bool| SourceState {
            name: "s".into(),
            title: "S".into(),
            ours: true,
            is_on: true,
            branch: if is_given { Ok("stable".into()) } else { Err("not-given") },
            catalogue: if is_given { Ok(catalogue(true)) } else { Err("never-fetched") },
            fetch: is_given.then(|| "fetching".into()),
            mark: mark(is_given),
        };
        let brought = |partial: bool| Brought { id: "b".into(), branch: "1".into(), download: 1, disk: 1, partial };
        let list = |is_given: bool| ListAnswer { apps: vec![], kept: vec![], kept_left_out: 0, kept_apps: "known", image_apps: "known", shared_disk: if is_given { Ok(1) } else { Err("not-measured") }, sources: vec![], open_mark: mark(is_given), sources_mark: mark(is_given) };
        let permission = |is_full: bool| Permission {
            kind: PermissionKind::Folder,
            name: "~/x".into(),
            level: is_full.then(|| "read".into()),
            only_if: if is_full { vec!["true".into()] } else { vec![] },
        };
        let given = || Given { what: permission(true), from: From::App, asked: true };
        let refused = || Refused { what: permission(true), part: vec![] };
        let permissions = || Permissions { gets: vec![given()], refused: vec![refused()] };
        let folder = |is_full: bool| Folder { name: "~/files/x".into(), level: FolderLevel::Read, missing: is_full.then_some(true) };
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
            asks: if is_given { Ok(vec!["files".into()]) } else { Err("not-given") },
            folders: is_given.then(|| vec![folder(true)]),
        };
        let access = |is_given: bool| AccessAnswer {
            id: "a".into(),
            place: Place::Image,
            source: "s".into(),
            branch: "stable".into(),
            commit: "c".into(),
            access: if is_given { Ok(permissions()) } else { Err("not-readable") },
            first_start: if is_given { Ok(true) } else { Err("answers-not-readable") },
            asks: if is_given { Ok(vec!["files".into()]) } else { Err("not-readable") },
            folders: is_given.then(|| vec![folder(true)]),
        };
        let why = || Why { word: "camera".into(), text: "To film".into() };
        let about = |is_given: bool| AboutAnswer {
            id: "a".into(),
            name: if is_given { Ok("A".into()) } else { Err("not-given") },
            is_listed: is_given,
            source: "s".into(),
            title: if is_given { Ok("S".into()) } else { Err("unknown-source") },
            maker: Maker::Confirmed,
            publisher: is_given.then(|| "a.b".into()),
            is_packaged_by_source: is_given.then_some(false),
            running: true,
            reasons: is_given.then(why).into_iter().collect(),
        };
        let steps = [Step::Waiting, Step::Asking, Step::Fetching { percent: 1 }, Step::Done { changed: true }];

        let mut code: BTreeMap<String, BTreeMap<String, bool>> = BTreeMap::new();
        code.insert("Place".into(), BTreeMap::new());
        code.insert("App".into(), seen(&[json(&app(true)), json(&app(false))]));
        code.insert("Catalogue".into(), seen(&[json(&catalogue(true)), json(&catalogue(false))]));
        code.insert("Source".into(), seen(&[json(&source(true)), json(&source(false))]));
        code.insert("Brought".into(), seen(&[json(&brought(true)), json(&brought(false))]));
        code.insert("Folder".into(), seen(&[json(&folder(true)), json(&folder(false))]));
        code.insert("Permission".into(), seen(&[json(&permission(true)), json(&permission(false))]));
        code.insert("Given".into(), seen(&[json(&given())]));
        code.insert("Refused".into(), seen(&[json(&refused())]));
        code.insert("Permissions".into(), seen(&[json(&permissions())]));
        code.insert("List>".into(), seen(&[json(&list(true)), json(&list(false))]));
        code.insert("Look>".into(), seen(&[json(&look(true)), json(&look(false))]));
        code.insert("Access>".into(), seen(&[json(&access(true)), json(&access(false))]));
        code.insert("Why".into(), seen(&[json(&why())]));
        code.insert("About>".into(), seen(&[json(&about(true)), json(&about(false))]));
        let claimant = |is_given: bool| Claimant {
            id: "a".into(),
            name: if is_given { Ok("A".into()) } else { Err("not-given") },
            source: "s".into(),
            place: Place::Account,
            installation: if is_given { Ok("1-1".into()) } else { Err("not-recorded") },
            entries: vec!["a".into()],
        };
        code.insert("Claimant".into(), seen(&[json(&claimant(true)), json(&claimant(false))]));
        code.insert("Links>".into(), seen(&[json(&LinksAnswer { scheme: "x2".into(), kind: KindOf::App, apps: vec![] })]));
        code.insert("Refresh>".into(), seen(&steps.map(|s| json(&s))));
        code.insert("Other".into(), seen(&[json(&other(true)), json(&other(false))]));
        code.insert("Open".into(), seen(&[json(&open(true)), json(&open(false))]));
        let kept = |is_given: bool| KeptApp {
            id: "a".into(),
            name: if is_given { Ok("A".into()) } else { Err("not-given") },
            icon: if is_given { Ok("/i".into()) } else { Err("not-given") },
            removed: 1,
            branches: vec![],
            running: false,
            has_data: "no",
        };
        code.insert("Kept".into(), seen(&[json(&kept(true)), json(&kept(false))]));
        code.insert("KeptBranch".into(), seen(&[json(&KeptBranch { branch: "b".into(), source: "s".into(), installation: "i".into() })]));
        let read = |is_given: bool| ReadAnswer { app: is_given.then(|| app(true)), kept: (!is_given).then(|| kept(true)), image_apps: "known", kept_apps: "known", open_mark: mark(is_given) };
        code.insert("Read>".into(), seen(&[json(&read(true)), json(&read(false))]));
        code.insert("Job".into(), seen(&jobs.map(|j| json(&j))));
        code.insert("Watch>".into(), seen(&[json(&watch(true)), json(&watch(false))]));
        for method in ["Settings>", "SetUpdates>"] {
            code.insert(method.into(), seen(&[json(&setting(true)), json(&setting(false))]));
        }
        for method in ["Install>", "Update>", "UpdateAll>", "Remove>"] {
            code.insert(method.into(), seen(&[json(&Started { job: "1".into() })]));
        }
        code.insert("Cancel>".into(), seen(&[json(&Empty {})]));
        let page = |is_given: bool| SettingsPage { id: "a".into(), commit: "c".into(), place: Place::Image, description: is_given.then(|| serde_json::json!({})), unusable: (!is_given).then_some("broken") };
        code.insert("SettingsPage".into(), seen(&[json(&page(true)), json(&page(false))]));
        code.insert("SettingsPages>".into(), seen(&[json(&PagesAnswer { pages: vec![page(true)] })]));
        let kind = |is_given: bool| FileKind { app: "a".into(), kind: "application/x-a".into(), extensions: vec!["a".into()], name: is_given.then(Default::default) };
        code.insert("FileKind".into(), seen(&[json(&kind(true)), json(&kind(false))]));
        code.insert("FileKinds>".into(), seen(&[json(&FileKindsAnswer { kinds: vec![kind(true)] })]));
        for (asked, fields) in [("CatalogueIcons", &["source", "source_mark", "catalogue_mark", "names"][..]), ("InstalledIcon", &["id", "place", "commit"])] {
            code.insert(asked.into(), fields.iter().map(|f| (f.to_string(), false)).collect());
        }
        let pictures = || [Picture::There { item: 0, kind: PictureKind::Png, bytes: "eA==".into() }, Picture::Missing { item: 1, bytes_missing: "unavailable" }];
        code.insert("Picture".into(), seen(&pictures().map(|p| json(&p))));
        let end = || json(&Part::End { end: End::Done });
        code.insert("Text>".into(), seen(&[json(&Part::Text { size: 1, bytes: "eA==".into() }), end()]));
        code.insert("Art>".into(), seen(&[end()].into_iter().chain(pictures().map(|picture| json(&Part::Picture { picture }))).collect::<Vec<_>>()));
        let calls: [(&str, &[&str]); 19] = [
            ("List", &[]),
            ("Read", &["id"]),
            ("Look", &["id", "source"]),
            ("Access", &["id"]),
            ("About", &["id"]),
            ("Links", &["scheme"]),
            ("Refresh", &["source"]),
            ("Install", &["id", "source", "commit"]),
            ("Update", &["id", "installations?"]),
            ("UpdateAll", &[]),
            ("Remove", &["id", "installations"]),
            ("Cancel", &["job"]),
            ("Watch", &[]),
            ("Settings", &[]),
            ("SetUpdates", &["on"]),
            ("SettingsPages", &[]),
            ("FileKinds", &["languages"]),
            ("Text", &["source", "source_mark", "catalogue_mark"]),
            ("Art", &["size", "catalogue?", "installed?"]),
        ];
        for (call, parameters) in calls {
            code.insert(format!("{call}<"), parameters.iter().map(|p| (p.trim_end_matches('?').to_string(), p.ends_with('?'))).collect());
        }
        assert_eq!(code, file);

        // Each call of the file is taken with exactly its parameters.
        // Art takes one of two: a test of its own.
        for (call, parameters) in file.iter().filter_map(|(n, f)| Some((n.strip_suffix('<')?, f))).filter(|(call, _)| *call != "Art") {
            let with = |leave: Option<&str>| {
                let value = |k: &str| match k {
                    "commit" => format!(r#""{}""#, "0f".repeat(32)),
                    "installations" => r#"["1f-2"]"#.into(),
                    "job" => r#""1f-2""#.into(),
                    "on" => "true".into(),
                    "languages" => r#"["en"]"#.into(),
                    "scheme" => r#""example""#.into(),
                    _ => r#""org.example.App""#.to_string(),
                };
                let given: Vec<String> = parameters.keys().filter(|k| Some(k.as_str()) != leave).map(|k| format!(r#""{k}":{}"#, value(k))).collect();
                p(&format!(r#"{{"method":"{INTERFACE}.{call}","parameters":{{{}}},"more":true}}"#, given.join(",")))
            };
            let name = match with(None).unwrap_or_else(|e| panic!("{call}: {e:?}")) {
                Call::List => "List",
                Call::Read { .. } => "Read",
                Call::Look { .. } => "Look",
                Call::Access { .. } => "Access",
                Call::About { .. } => "About",
                Call::Links { .. } => "Links",
                Call::Refresh { .. } => "Refresh",
                Call::Change(Ask::Install { .. }) => "Install",
                Call::Change(Ask::Update { .. }) => "Update",
                Call::Change(Ask::All) => "UpdateAll",
                Call::Change(Ask::Remove { .. }) => "Remove",
                Call::Cancel { .. } => "Cancel",
                Call::Watch { .. } => "Watch",
                Call::Settings => "Settings",
                Call::SetUpdates { .. } => "SetUpdates",
                Call::SettingsPages => "SettingsPages",
                Call::FileKinds { .. } => "FileKinds",
                Call::Text(_) => "Text",
                Call::Art { .. } => "Art",
                Call::Change(Ask::Shared) | Call::Newer | Call::Installed | Call::Speak { .. } => "not a caller's",
            };
            assert_eq!(name, call);
            for (leave, can_be_left) in parameters {
                assert_eq!(with(Some(leave)).is_ok(), *can_be_left, "{call} without {leave}");
            }
        }

        let reasons = Reason::ALL.iter().map(|r| format!("{r:?}")).collect::<BTreeSet<_>>();
        assert_eq!(reasons, errors);
    }
}
