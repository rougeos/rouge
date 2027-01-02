//! rouge-apps-names: the name, the developer and the newest version that a
//! source's catalogue gives an app, whose id is in the environment (ID):
//! arguments are open to every account of the machine. The catalogue
//! (appstream.xml.gz) comes on the standard input, one line of JSON goes out:
//! `[{"bundle": …, "name": …, "developer": …, "version": …, "confirmed": …}]`,
//! one for each build it lists (`app/ID/ARCH/BRANCH`), null for what it does
//! not say. `confirmed` is there when the source says that it checked who
//! publishes the app (Flathub's words, `flathub::verification::…`), with the
//! website or the account it checked.
//! Only that bundle says which app an entry is of. Its own id does not: a
//! source could lend one app's name to another with it.
//!
//! With `MIME` in the environment it reads instead one MIME package of an app
//! (`mime-type`, its `glob` patterns and its `comment`s), and writes
//! `[{"kind": …, "globs": […], "comments": [[language, text]]}]`, or `null`
//! when it is not one.
//!
//! Strangers wrote the catalogue, and rouge-apps runs outside any sandbox
//! as the person (D203): so it is read here, in a process that can only read
//! its input, write its output and take a bounded amount of memory. The
//! service trusts nothing of the answer.

use quick_xml::events::{BytesStart, Event};
use quick_xml::{Reader, XmlVersion};
use std::io::{BufRead, BufReader, Read, Write};

/// The most it unpacks: Flathub's catalogue is some 60 MB unpacked.
const UNPACKED_MAX: u64 = 1 << 30;
/// It keeps one text at a time. 6 MB is enough for Flathub's catalogue, whose
/// longest text has 2,456 bytes (54 MB unpacked, 2026-12-23). Eight at once
/// must fit in the unit's memory (rouge-apps.service).
const MEMORY_MAX: u64 = 16 << 20;
const TIME_MAX: u64 = 20;
/// The most builds of one app that are given.
const LISTED_MAX: usize = 16;

#[derive(Debug, Default, PartialEq, Eq)]
struct Found {
    bundle: String,
    name: Option<String>,
    developer: Option<String>,
    /// Of the first release: a catalogue lists the newest one first. None
    /// when that one has no version, whatever the older ones have.
    version: Option<String>,
    confirmed: Option<Confirmed>,
}

#[derive(Debug, Default, PartialEq, Eq)]
struct Confirmed {
    website: Option<String>,
    provider: Option<String>,
    login: Option<String>,
}

/// One `<component>` as far as it matters here.
#[derive(Default)]
struct Component {
    is_wanted: bool,
    /// Its first release was read.
    has_release: bool,
    is_verified: Option<bool>,
    /// It has a namespace: what looks like `custom` here may be something else
    /// to the source, which then left the app's own words in it.
    has_namespace: bool,
    confirmed: Confirmed,
    found: Found,
}

impl Component {
    /// Reads an element right inside `path`, if it is the first release.
    fn release(&mut self, path: &[String], element: &BytesStart) {
        let is_release = matches!(path, [one] if one == "releases") && element.name().as_ref() == "release";
        if is_release && !self.has_release {
            self.has_release = true;
            let version = element.attributes().flatten().find(|a| a.key.as_ref() == "version").and_then(|v| v.normalized_value(XmlVersion::Implicit1_0).ok());
            self.found.version = version.map(|v| v.trim().to_string()).filter(|v| !v.is_empty());
        }
    }

    /// Looks for a namespace at the component itself or an element right in it.
    fn namespace(&mut self, path: &[String], element: &BytesStart) {
        self.has_namespace |= path.is_empty() && element.attributes().flatten().any(|a| a.key.as_ref().starts_with("xmlns"));
    }

    /// What the source says of who publishes it. Said twice, it is not a yes:
    /// one of the two could be the app's own.
    fn verification(&mut self, is_yes: bool) {
        self.is_verified = Some(is_yes && self.is_verified.is_none());
    }
}

/// Its fields that are read: which one an element inside a component is.
#[derive(Clone, Copy, PartialEq)]
enum Field {
    Bundle,
    Name,
    Developer,
    Verified,
    Website,
    Provider,
    Login,
}

fn field(path: &[String], element: &BytesStart) -> Option<Field> {
    let path: Vec<&str> = path.iter().map(String::as_str).collect();
    let has = |key: &str, value: Option<&str>| {
        element.attributes().flatten().any(|a| a.key.as_ref() == key && value.is_none_or(|v| a.value.as_ref() == v))
    };
    // A translated text says its language.
    let is_plain = !has("xml:lang", None);
    match path.as_slice() {
        ["bundle"] if has("type", Some("flatpak")) => Some(Field::Bundle),
        ["name"] if is_plain => Some(Field::Name),
        // The newer form, and the older one.
        ["developer", "name"] | ["developer_name"] if is_plain => Some(Field::Developer),
        // Here and nowhere else: Flathub takes an app's own words of this kind
        // out of `custom` alone, so in `metadata` they would be the app's.
        ["custom", "value"] => {
            let is = |name: &str| has("key", Some(&format!("flathub::verification::{name}")));
            let known = [("verified", Field::Verified), ("website", Field::Website), ("login_provider", Field::Provider), ("login_name", Field::Login)];
            known.into_iter().find_map(|(name, field)| is(name).then_some(field))
        }
        _ => None,
    }
}

fn find(catalogue: impl BufRead, id: &str) -> Result<Vec<Found>, quick_xml::Error> {
    let mut listed = Vec::new();
    let mut xml = Reader::from_reader(catalogue);
    let (mut buffer, mut path) = (Vec::new(), Vec::<String>::new());
    let mut component: Option<Component> = None;
    let (mut at, mut text) = (None, String::new());
    loop {
        buffer.clear();
        match xml.read_event_into(&mut buffer)? {
            Event::Start(e) if component.is_none() => {
                if e.local_name().as_ref() == "component" {
                    path.clear();
                    let mut new = Component::default();
                    new.namespace(&path, &e);
                    component = Some(new);
                }
            }
            Event::Empty(e) => {
                if let Some(c) = component.as_mut() {
                    c.release(&path, &e);
                }
            }
            Event::Start(e) => {
                if let Some(c) = component.as_mut() {
                    c.release(&path, &e);
                    c.namespace(&path, &e);
                }
                path.push(e.name().as_ref().to_owned());
                at = field(&path, &e);
                text.clear();
            }
            Event::Text(e) if at.is_some() => text.push_str(&e),
            Event::CData(e) if at.is_some() => text.push_str(&e),
            Event::GeneralRef(e) if at.is_some() => {
                if let Some(c) = e.resolve_char_ref()? {
                    text.push(c);
                } else if let Some(s) = quick_xml::escape::resolve_predefined_entity(&e) {
                    text.push_str(s);
                }
            }
            Event::End(_) => {
                let Some(c) = component.as_mut() else { continue };
                let value = text.trim();
                match at.take() {
                    Some(Field::Bundle) => {
                        if value.strip_prefix("app/").and_then(|v| v.strip_prefix(id)).is_some_and(|v| v.starts_with('/')) {
                            (c.is_wanted, c.found.bundle) = (true, value.into());
                        }
                    }
                    Some(Field::Name) if !value.is_empty() => c.found.name = Some(value.into()),
                    Some(Field::Developer) if !value.is_empty() => c.found.developer = Some(value.into()),
                    Some(Field::Verified) => c.verification(value == "true"),
                    Some(Field::Website) if !value.is_empty() => c.confirmed.website = Some(value.into()),
                    Some(Field::Provider) if !value.is_empty() => c.confirmed.provider = Some(value.into()),
                    Some(Field::Login) if !value.is_empty() => c.confirmed.login = Some(value.into()),
                    _ => {}
                }
                if path.pop().is_none() {
                    // The end of the component itself.
                    if c.is_wanted {
                        c.found.confirmed = (c.is_verified == Some(true) && !c.has_namespace).then(|| std::mem::take(&mut c.confirmed));
                        listed.push(std::mem::take(&mut c.found));
                    }
                    component = None;
                    if listed.len() == LISTED_MAX {
                        return Ok(listed);
                    }
                }
            }
            Event::Eof => return Ok(listed),
            _ => {}
        }
    }
}

/// The most of an app's MIME package that is read (rouge-apps asks for no
/// larger one), its depth, and what is taken of it.
const PACKAGE_MAX: u64 = 64 << 10;
const DEPTH_MAX: usize = 16;
const TYPES_MAX: usize = 512;
const GLOBS_MAX: usize = 64;
const COMMENTS_MAX: usize = 128;
const COMMENT_MAX: usize = 512;

/// A `mime-type`, as written.
#[derive(Debug, Default, PartialEq, Eq, serde::Serialize)]
struct MimeType {
    kind: String,
    globs: Vec<String>,
    /// By `xml:lang`, which is empty where there is none.
    comments: Vec<(String, String)>,
}

/// None: it is not a whole, well-formed description. A DOCTYPE is passed over,
/// and no entity is known but XML's own five.
fn package(xml: &[u8]) -> Option<Vec<MimeType>> {
    let mut reader = Reader::from_reader(xml);
    let (mut buffer, mut path) = (Vec::new(), Vec::<String>::new());
    let (mut types, mut kind, mut comment) = (Vec::new(), None::<MimeType>, None::<(String, String)>);
    let mut has_root = false;
    let value = |element: &BytesStart, key: &str| {
        for attribute in element.attributes() {
            let attribute = attribute.ok()?;
            if attribute.key.as_ref() == key {
                return Some(Some(attribute.normalized_value(XmlVersion::Implicit1_0).ok()?.into_owned()));
            }
        }
        Some(None)
    };
    loop {
        buffer.clear();
        let event = reader.read_event_into(&mut buffer).ok()?;
        let is_empty = matches!(event, Event::Empty(_));
        match event {
            Event::Start(e) | Event::Empty(e) => {
                // Any attribute that is broken, or there twice.
                if e.attributes().any(|a| a.is_err()) {
                    return None;
                }
                let name = e.name().as_ref().to_owned();
                match path.len() {
                    0 if has_root || name != "mime-info" => return None,
                    0 => has_root = true,
                    1 if name == "mime-type" && !is_empty && types.len() < TYPES_MAX => {
                        kind = value(&e, "type")?.map(|kind| MimeType { kind, ..MimeType::default() });
                    }
                    2 => match (kind.as_mut(), name.as_str()) {
                        (Some(kind), "glob") if kind.globs.len() < GLOBS_MAX => kind.globs.extend(value(&e, "pattern")?),
                        (Some(_), "comment") if !is_empty => comment = Some((value(&e, "xml:lang")?.unwrap_or_default(), String::new())),
                        _ => {}
                    },
                    _ => {}
                }
                if !is_empty {
                    if path.len() == DEPTH_MAX {
                        return None;
                    }
                    path.push(name);
                }
            }
            Event::End(_) => {
                path.pop()?;
                if path.len() == 2 {
                    if let (Some(kind), Some(comment)) = (kind.as_mut(), comment.take()) {
                        if kind.comments.len() < COMMENTS_MAX {
                            kind.comments.push(comment);
                        }
                    }
                } else if path.len() == 1 {
                    types.extend(kind.take());
                }
            }
            Event::Text(e) => add(&mut comment, &e),
            Event::CData(e) => add(&mut comment, &e),
            Event::GeneralRef(e) => match e.resolve_char_ref().ok()? {
                Some(c) => add(&mut comment, c.encode_utf8(&mut [0; 4])),
                None => add(&mut comment, quick_xml::escape::resolve_predefined_entity(&e)?),
            },
            // Cut off, or no description at all.
            Event::Eof => return (has_root && path.is_empty()).then_some(types),
            _ => {}
        }
    }
}

fn add(comment: &mut Option<(String, String)>, text: &str) {
    if let Some((_, said)) = comment {
        said.extend(text.chars().take(COMMENT_MAX.saturating_sub(said.chars().count())));
    }
}

fn read_package() -> std::process::ExitCode {
    let mut xml = Vec::new();
    if std::io::stdin().lock().take(PACKAGE_MAX + 1).read_to_end(&mut xml).is_err() {
        return 4.into();
    }
    let types = (xml.len() as u64 <= PACKAGE_MAX).then(|| package(&xml)).flatten();
    let Ok(line) = serde_json::to_string(&types) else { return 4.into() };
    match std::io::stdout().write_all(line.as_bytes()) {
        Ok(()) => 0.into(),
        Err(_) => 5.into(),
    }
}

/// From here on: read and write what is open, take memory, end. Anything
/// else ends the process.
fn lock_in() -> std::io::Result<()> {
    use libc::*;
    #[cfg(target_arch = "x86_64")]
    const ARCH: u32 = 0xc000_003e;
    #[cfg(target_arch = "aarch64")]
    const ARCH: u32 = 0xc000_00b7;
    const ALLOWED: &[c_long] = &[
        SYS_read,
        SYS_write,
        SYS_mmap,
        SYS_munmap,
        SYS_mremap,
        SYS_mprotect,
        SYS_madvise,
        SYS_brk,
        SYS_futex,
        SYS_getrandom,
        SYS_rt_sigprocmask,
        SYS_rt_sigreturn,
        SYS_sigaltstack,
        SYS_exit,
        SYS_exit_group,
    ];
    let step = |code: u32, k: u32, jt: u8, jf: u8| sock_filter { code: code as u16, jt, jf, k };
    let (load, equal, answer) = (BPF_LD | BPF_W | BPF_ABS, BPF_JMP | BPF_JEQ | BPF_K, BPF_RET | BPF_K);
    // struct seccomp_data: the call's number at 0, the machine's kind at 4.
    // Another kind's calls have other numbers; x86-64's x32 calls have the
    // same kind and none of the numbers below.
    let mut program = vec![step(load, 4, 0, 0), step(equal, ARCH, 1, 0), step(answer, SECCOMP_RET_KILL_PROCESS, 0, 0), step(load, 0, 0, 0)];
    for call in ALLOWED {
        program.push(step(equal, *call as u32, 0, 1));
        program.push(step(answer, SECCOMP_RET_ALLOW, 0, 0));
    }
    program.push(step(answer, SECCOMP_RET_KILL_PROCESS, 0, 0));
    let filter = sock_fprog { len: program.len() as u16, filter: program.as_mut_ptr() };
    let ok = |r: c_long| if r == 0 { Ok(()) } else { Err(std::io::Error::last_os_error()) };
    let bound = |max| rlimit { rlim_cur: max, rlim_max: max };
    // SAFETY: plain calls on this process alone; the filter and its program
    // live through the call that reads them.
    unsafe {
        ok(syscall(SYS_close_range, 3 as c_uint, c_uint::MAX, 0 as c_uint))?;
        ok(setrlimit(RLIMIT_AS, &bound(MEMORY_MAX)).into())?;
        ok(setrlimit(RLIMIT_CPU, &bound(TIME_MAX)).into())?;
        ok(prctl(PR_SET_NO_NEW_PRIVS, 1 as c_ulong, 0 as c_ulong, 0 as c_ulong, 0 as c_ulong).into())?;
        ok(syscall(SYS_seccomp, SECCOMP_SET_MODE_FILTER, 0 as c_uint, &filter))
    }
}

fn main() -> std::process::ExitCode {
    let is_package = std::env::var_os("MIME").is_some();
    let id = std::env::var("ID");
    if !is_package && id.is_err() {
        return 2.into();
    }
    // Without its limits it reads nothing.
    if lock_in().is_err() {
        return 3.into();
    }
    if is_package {
        return read_package();
    }
    let Ok(id) = id else { return 2.into() };
    let unpacked = flate2::read::MultiGzDecoder::new(std::io::stdin().lock()).take(UNPACKED_MAX);
    let Ok(listed) = find(BufReader::with_capacity(64 << 10, unpacked), &id) else { return 4.into() };
    let confirmed = |c: &Confirmed| serde_json::json!({ "website": c.website, "provider": c.provider, "login": c.login });
    let line = listed.iter().map(|f| {
        serde_json::json!({ "bundle": f.bundle, "name": f.name, "developer": f.developer, "version": f.version, "confirmed": f.confirmed.as_ref().map(confirmed) })
    });
    let line = serde_json::Value::Array(line.collect()).to_string();
    match std::io::stdout().write_all(line.as_bytes()) {
        Ok(()) => 0.into(),
        Err(_) => 5.into(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const CATALOGUE: &str = r#"<?xml version="1.0" encoding="utf-8"?>
<components version="0.8" origin="flatpak">
  <component type="desktop-application">
    <id>org.example.First</id>
    <name>First</name>
    <developer_name>One &amp; Co</developer_name>
    <releases><release timestamp="1"/><release version="1.5"/><release version="1.4"/></releases>
    <bundle type="flatpak" runtime="r">app/org.example.First/x86_64/stable</bundle>
  </component>
  <component type="desktop-application">
    <id>org.example.Second.desktop</id>
    <name xml:lang="fr">Deuxième</name>
    <name>Second &#233; &lt;b&gt;</name>
    <developer id="x"><name xml:lang="fr">Non</name><name>Two</name></developer>
    <bundle type="flatpak">app/org.example.Second/x86_64/stable</bundle>
    <releases><release type="stable" version=" 2.1&amp;b "><description><p>text<name>Not this</name></p></description></release><release version="2.0"/></releases>
  </component>
  <component><id>other</id><name>By its bundle</name><bundle type="flatpak">app/org.example.Third/x86_64/stable</bundle></component>
  <component><id>org.example.Bare</id><name/><empty/><bundle type="flatpak">app/org.example.Bare/x86_64/stable</bundle></component>
  <component><id>org.example.NoBundle</id><name>Of no build</name><bundle type="snap">app/org.example.NoBundle/x86_64/stable</bundle></component>
  <component><id>org.example.Two</id><name>Two, next</name><bundle type="flatpak">app/org.example.Two/x86_64/beta</bundle></component>
  <component><id>org.example.Two</id><name>Not Two</name><bundle type="flatpak">app/org.example.Twofold/x86_64/stable</bundle></component>
  <component><id>org.example.Two</id><name>Two</name><bundle type="flatpak">app/org.example.Two/x86_64/stable</bundle></component>
</components>"#;

    fn of(id: &str) -> [Option<String>; 3] {
        let [f] = find(CATALOGUE.as_bytes(), id).unwrap().try_into().unwrap();
        [f.name, f.developer, f.version]
    }

    #[test]
    fn a_name_a_developer_and_a_version() {
        let some = |s: &str| Some(s.to_string());
        // Its newest release has no version: an older one's is not given for it.
        assert_eq!(of("org.example.First"), [some("First"), some("One & Co"), None]);
        assert_eq!(of("org.example.Second"), [some("Second é <b>"), some("Two"), some("2.1&b")]);
        assert_eq!(of("org.example.Third"), [some("By its bundle"), None, None]);
        assert_eq!(find(CATALOGUE.as_bytes(), "org.example.Bare").unwrap(), [Found { bundle: "app/org.example.Bare/x86_64/stable".into(), ..Found::default() }]);
        let two = find(CATALOGUE.as_bytes(), "org.example.Two").unwrap();
        assert_eq!(two.into_iter().map(|f| (f.bundle, f.name)).collect::<Vec<_>>(), [
            ("app/org.example.Two/x86_64/beta".into(), some("Two, next")),
            ("app/org.example.Two/x86_64/stable".into(), some("Two")),
        ]);
        for none in ["org.example.NoBundle", "other", "org.example.Thir", "org.example", "org.example.Fourth"] {
            assert_eq!(find(CATALOGUE.as_bytes(), none).unwrap(), [], "{none}");
        }
    }

    #[test]
    fn who_the_source_confirmed() {
        let of = |custom: &str| {
            let xml = format!(r#"<c><component><custom>{custom}</custom><bundle type="flatpak">app/org.example.X/a/b</bundle></component></c>"#);
            find(xml.as_bytes(), "org.example.X").unwrap().remove(0).confirmed
        };
        let value = |name: &str, text: &str| format!(r#"<value key="flathub::verification::{name}">{text}</value>"#);
        let yes = value("verified", "true");
        assert_eq!(of(&(value("website", " jan.ai ") + &yes)), Some(Confirmed { website: Some("jan.ai".into()), ..Confirmed::default() }));
        let account = yes.clone() + &value("login_provider", "kde") + &value("login_name", "teams/x");
        assert_eq!(of(&account), Some(Confirmed { website: None, provider: Some("kde".into()), login: Some("teams/x".into()) }));
        assert_eq!(of(&yes), Some(Confirmed::default()));
        for no in ["".to_string(), value("website", "jan.ai"), value("verified", "false"), value("verified", "yes"), yes.clone() + &yes, value("verified", "false") + &yes, format!("<p>{yes}</p>"), yes.replace("flathub", "other"), yes.replace("flathub", "Flathub")] {
            assert_eq!(of(&no), None, "{no}");
        }
        // Where the source does not look, the words are the app's own.
        for own in [
            format!("<component><metadata>{yes}</metadata>"),
            format!("<component><x:custom>{yes}</x:custom>"),
            format!(r#"<component><custom xmlns="x">{yes}</custom>"#),
            format!(r#"<component xmlns="x"><custom>{yes}</custom>"#),
        ] {
            let xml = format!(r#"<c>{own}<bundle type="flatpak">app/org.example.X/a/b</bundle></component></c>"#);
            assert_eq!(find(xml.as_bytes(), "org.example.X").unwrap()[0].confirmed, None, "{own}");
        }
        // One app's says nothing of the next.
        let two = format!(r#"<c><component><custom>{yes}</custom><bundle type="flatpak">app/org.example.Y/a/b</bundle></component><component><bundle type="flatpak">app/org.example.X/a/b</bundle></component></c>"#);
        assert_eq!(find(two.as_bytes(), "org.example.X").unwrap()[0].confirmed, None);
    }

    #[test]
    fn a_comment_is_cut_by_its_characters() {
        let mut comment = Some((String::new(), String::new()));
        add(&mut comment, &"é".repeat(300));
        add(&mut comment, &"é".repeat(300));
        assert_eq!(comment.unwrap().1.chars().count(), COMMENT_MAX);
    }

    #[test]
    fn an_attribute_that_is_broken_or_twice_makes_no_description() {
        let of = |element: &str| package(format!("<mime-info><mime-type type=\"a/b\">{element}</mime-type></mime-info>").as_bytes());
        assert!(of(r#"<glob pattern="*.a"/>"#).is_some());
        for bad in [r#"<glob pattern="*.a" pattern="*.b"/>"#, r#"<glob pattern="*.a" broken/>"#, r#"<comment xml:lang="fr" x=1>n</comment>"#, r#"<other a="1" a="2"/>"#] {
            assert_eq!(of(bad), None, "{bad}");
        }
        assert_eq!(package(br#"<mime-info><mime-type type="a/b" type="a/c"/></mime-info>"#), None);
    }

    #[test]
    fn what_is_no_catalogue_is_an_error_or_nothing() {
        assert_eq!(find(&b""[..], "org.example.First").unwrap(), []);
        assert!(find(&b"<components><component><id>org.example.First</name>"[..], "org.example.First").is_err());
        // No entity is ever looked up.
        let bomb = br#"<!DOCTYPE x [<!ENTITY a "aaaa"><!ENTITY b "&a;&a;">]><c><component><bundle type="flatpak">app/org.example.X/a/b</bundle><name>&b;!</name></component></c>"#;
        assert_eq!(find(&bomb[..], "org.example.X").unwrap()[0].name.as_deref(), Some("!"));
    }
}
