//! The kinds of file that the installed apps bring (`FileKinds`): read from
//! each app's own MIME packages in its build, by rouge-apps-names, and held to
//! the rules of os/docs/apps-service.md before any of it is given. What the
//! system knows is never an app's.

use crate::wire::{FileKind, FileKindsAnswer, Reason};
use crate::{description, links, names};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::fs::File;
use std::io::ErrorKind;
use std::os::fd::AsRawFd;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

/// An app's packages in its build.
const PACKAGES: &str = "export/share/mime/packages";
/// The most one of them may be, and the most of an app's that are read.
const FILE_MAX: u64 = 64 << 10;
const FILES_MAX: usize = 8;
/// How long the helper has for one of them.
const FILE_TIME: Duration = Duration::from_secs(2);
/// The most names of that folder that are looked at.
const NAMES_MAX: usize = 1024;
/// The most the helper says of one file: every byte of it written as `\u0000`.
const SAID_MAX: u64 = 512 << 10;
/// The most of one app that is given.
const KINDS_MAX: usize = 32;
const EXTENSIONS_MAX: usize = 8;
const EXTENSION_MAX: usize = 24;
/// The most languages of one kind that are kept, and a name's characters.
const LANGUAGES_MAX: usize = 128;
const NAME_MAX: usize = 120;
/// The bytes of all kinds in one answer, which leaves room for the rest of it
/// below `wire::ANSWER_MAX`.
const ANSWER_ROOM: usize = 900 << 10;
/// What is kept of what was read, by its bytes and by the apps; beyond either
/// an app is read again at the next call.
const KEPT_BYTES: usize = 4 << 20;
const KEPT_APPS: usize = 512;
/// The media types that are no app's to bring a kind of.
const REFUSED: [&str; 4] = ["x-scheme-handler", "inode", "multipart", "x-content"];
/// The entry that the image gives the kinds no app opens by a click.
const NOT_OPENED: &str = "rouge-not-opened.desktop";

/// An installed app, as the build that an ordinary start takes.
#[derive(Debug, Serialize, Deserialize)]
pub struct AppBuild {
    pub id: String,
    pub build: PathBuf,
}

/// A `mime-type` as the helper read it: a stranger's words.
#[derive(Deserialize)]
struct Said {
    kind: String,
    globs: Vec<String>,
    /// By `xml:lang`, which is empty where there is none.
    comments: Vec<(String, String)>,
}

/// A kind of an app that keeps to the rules.
#[derive(Debug, Default, PartialEq, Eq)]
struct Kind {
    kind: String,
    extensions: Vec<String>,
    /// By language tag in lower case.
    names: BTreeMap<String, String>,
}

/// What the system has, in lower case.
struct System {
    /// Its kinds and their other names, and those that no app opens by a click.
    kinds: HashSet<String>,
    /// What its globs of the form `*.ext` end in.
    extensions: HashSet<String>,
}

#[derive(Default)]
struct Kept {
    /// Read once: it changes with the system alone.
    system: Option<Arc<System>>,
    /// By the build's folder, which has the app and its commit.
    apps: HashMap<PathBuf, Arc<Vec<Kind>>>,
    bytes: usize,
}

pub struct Kinds {
    /// The system's MIME database.
    mime: PathBuf,
    /// The image's list of default apps, which names the kinds no app opens.
    defaults: PathBuf,
    kept: Mutex<Kept>,
}

impl Kinds {
    pub fn of_image() -> Kinds {
        Kinds::by("/usr/share/mime".into(), "/usr/share/applications/mimeapps.list".into())
    }

    fn by(mime: PathBuf, defaults: PathBuf) -> Kinds {
        Kinds { mime, defaults, kept: Mutex::default() }
    }

    /// The kinds of these apps, their names in `languages` and in `en`.
    /// `helper`: rouge-apps-names. Without the system's table nothing is
    /// given, as nothing could be refused.
    pub fn answer(&self, helper: &Path, apps: &[AppBuild], languages: &[String]) -> Result<FileKindsAnswer, Reason> {
        // Held throughout: two callers do not read the same files twice.
        let mut kept = self.kept.lock().unwrap_or_else(PoisonError::into_inner);
        let system = match &kept.system {
            Some(system) => system.clone(),
            None => {
                let system = system(&self.mime, &self.defaults).map(Arc::new).map_err(|e| {
                    rouge_peer::log!("rouge-apps: the system's kinds of file cannot be read: {e}");
                    Reason::Failed
                })?;
                kept.system.insert(system).clone()
            }
        };
        // What is no longer installed is forgotten.
        let here: HashSet<&Path> = apps.iter().map(|a| a.build.as_path()).collect();
        let Kept { apps: known, bytes, .. } = &mut *kept;
        known.retain(|build, read| {
            let stays = here.contains(build.as_path());
            if !stays {
                *bytes -= size(build, read);
            }
            stays
        });
        let mut sorted: Vec<&AppBuild> = apps.iter().collect();
        sorted.sort_by(|a, b| a.id.cmp(&b.id));
        let mut all = Vec::new();
        for app in sorted {
            let read = match kept.apps.get(&app.build) {
                Some(read) => read.clone(),
                None => {
                    let (read, is_whole) = read(helper, app, &system);
                    let read = Arc::new(read);
                    let more = size(&app.build, &read);
                    if is_whole && kept.apps.len() < KEPT_APPS && kept.bytes + more <= KEPT_BYTES {
                        kept.bytes += more;
                        kept.apps.insert(app.build.clone(), read.clone());
                    }
                    read
                }
            };
            all.extend(read.iter().map(|kind| given(&app.id, kind, languages)));
        }
        Ok(FileKindsAnswer { kinds: within(all, ANSWER_ROOM) })
    }
}

fn size(build: &Path, kinds: &[Kind]) -> usize {
    let of = |k: &Kind| 64 + k.kind.len() + k.extensions.iter().map(|e| 24 + e.len()).sum::<usize>() + k.names.iter().map(|(t, n)| 48 + t.len() + n.len()).sum::<usize>();
    build.as_os_str().len() + kinds.iter().map(of).sum::<usize>()
}

/// The language tag in lower case of a language as the files write it (`pt_BR`,
/// `sr@latin`): `en` for none. A script stands after an `@` there, and after the
/// language in a tag.
fn tag_of(language: &str) -> String {
    if language.is_empty() {
        return "en".into();
    }
    let tag = language.replace('_', "-").to_ascii_lowercase();
    let Some((rest, script)) = tag.split_once('@').and_then(|(rest, script)| match script {
        "latin" => Some((rest, "latn")),
        "cyrillic" => Some((rest, "cyrl")),
        _ => None,
    }) else {
        return tag;
    };
    match rest.split_once('-') {
        Some((language, region)) => format!("{language}-{script}-{region}"),
        None => format!("{rest}-{script}"),
    }
}

fn given(app: &str, kind: &Kind, languages: &[String]) -> FileKind {
    let asked = std::iter::once("en").chain(languages.iter().map(String::as_str));
    let name: BTreeMap<String, String> = asked.filter_map(|tag| Some((tag.to_string(), kind.names.get(&tag.to_ascii_lowercase())?.clone()))).collect();
    FileKind { app: app.into(), kind: kind.kind.clone(), extensions: kind.extensions.clone(), name: (!name.is_empty()).then_some(name) }
}

/// Those that fit in `room` bytes. The names come after every kind has its
/// place, so that one app's long names do not leave another's kinds out.
fn within(all: Vec<FileKind>, mut room: usize) -> Vec<FileKind> {
    let length = |v: &FileKind| serde_json::to_vec(v).map_or(usize::MAX, |t| t.len() + 1);
    let mut fit = Vec::new();
    for mut kind in all {
        let name = kind.name.take();
        if let Some(left) = room.checked_sub(length(&kind)) {
            room = left;
            fit.push((kind, name));
        }
    }
    fit.into_iter()
        .map(|(mut kind, name)| {
            let bare = length(&kind);
            kind.name = name;
            match room.checked_sub(length(&kind) - bare) {
                Some(left) => room = left,
                None => kind.name = None,
            }
            kind
        })
        .collect()
}

fn system(mime: &Path, defaults: &Path) -> std::io::Result<System> {
    let read = |path: &Path| std::fs::read_to_string(path).map_err(|e| std::io::Error::new(e.kind(), format!("{}: {e}", path.display())));
    let (mut kinds, mut extensions) = (HashSet::new(), HashSet::new());
    // A line: weight:kind:glob, and perhaps flags.
    for line in read(&mime.join("globs2"))?.lines().filter(|l| !l.starts_with('#')) {
        let mut parts = line.split(':').skip(1);
        let (Some(kind), Some(glob)) = (parts.next(), parts.next()) else { continue };
        kinds.insert(kind.to_lowercase());
        if let Some(extension) = glob.strip_prefix("*.") {
            extensions.insert(extension.to_lowercase());
        }
    }
    for file in ["types", "aliases"] {
        kinds.extend(read(&mime.join(file))?.split_whitespace().map(str::to_lowercase));
    }
    // Only an image has this list; its kinds are the database's own too.
    match read(defaults) {
        Ok(list) => {
            let mut is_defaults = false;
            for line in list.lines().map(str::trim) {
                if line.starts_with('[') {
                    is_defaults = line == "[Default Applications]";
                    continue;
                }
                let Some((kind, entries)) = line.split_once('=').filter(|_| is_defaults) else { continue };
                if entries.split(';').next().map(str::trim) == Some(NOT_OPENED) {
                    kinds.insert(kind.trim().to_lowercase());
                }
            }
        }
        Err(e) if e.kind() == ErrorKind::NotFound => {}
        Err(e) => return Err(e),
    }
    Ok(System { kinds, extensions })
}

/// A media type as RFC 6838 names one, in lower case.
fn is_kind(kind: &str) -> bool {
    let is_name = |n: &str| {
        let is_in = |b: u8| b.is_ascii_lowercase() || b.is_ascii_digit() || b"!#$&^_.+-".contains(&b);
        n.len() <= 127 && n.starts_with(|c: char| c.is_ascii_lowercase() || c.is_ascii_digit()) && n.bytes().all(is_in)
    };
    kind.split_once('/').is_some_and(|(media, name)| is_name(media) && is_name(name) && !REFUSED.contains(&media))
}

fn is_extension(extension: &str) -> bool {
    let is_in = |b: u8| b.is_ascii_lowercase() || b.is_ascii_digit() || matches!(b, b'_' | b'-' | b'+');
    (1..=EXTENSION_MAX).contains(&extension.len()) && extension.bytes().all(is_in)
}

/// The kinds of one app that keep to the rules, in their order; and whether
/// nothing failed that can pass, so that they need not be read again.
fn read(helper: &Path, app: &AppBuild, system: &System) -> (Vec<Kind>, bool) {
    // The entries first: an app that opens nothing brings nothing.
    let (opened, is_known) = links::opened(&app.build, &app.id);
    if opened.is_empty() {
        return (Vec::new(), is_known);
    }
    let (said, is_read) = said(helper, app);
    let is_whole = is_known && is_read;
    let mut kinds: BTreeMap<String, Kind> = BTreeMap::new();
    for said in said {
        let kind = said.kind.to_ascii_lowercase();
        if !is_kind(&kind) || system.kinds.contains(&kind) || !opened.contains(&kind) {
            continue;
        }
        let known = kinds.entry(kind.clone()).or_insert_with(|| Kind { kind, ..Kind::default() });
        for glob in &said.globs {
            let Some(extension) = glob.strip_prefix("*.").map(str::to_ascii_lowercase) else { continue };
            let is_new = !known.extensions.contains(&extension) && known.extensions.len() < EXTENSIONS_MAX;
            if is_new && is_extension(&extension) && !system.extensions.contains(&extension) {
                known.extensions.push(extension);
            }
        }
        for (language, text) in &said.comments {
            let tag = tag_of(language);
            let Some(text) = names::clean_to(text, NAME_MAX).filter(|_| description::is_tag(&tag)) else { continue };
            // The one without a language is the English one, whatever else
            // says so.
            if language.is_empty() || (known.names.len() < LANGUAGES_MAX && !known.names.contains_key(&tag)) {
                known.names.insert(tag, text);
            }
        }
    }
    let kinds = kinds.into_values().filter(|k| !k.extensions.is_empty()).take(KINDS_MAX).collect();
    (kinds, is_whole)
}

/// What the helper reads of the app's files, and whether nothing failed that
/// can pass.
fn said(helper: &Path, app: &AppBuild) -> (Vec<Said>, bool) {
    let mut all = Vec::new();
    // No link is followed in any part of the way to them.
    let folder = File::open(&app.build).and_then(|build| description::open_beneath(&build, PACKAGES, libc::O_RDONLY | libc::O_DIRECTORY, 0));
    // What is listed is the folder that was opened, whatever has its name now.
    let listed = folder.and_then(|folder| Ok((std::fs::read_dir(format!("/proc/self/fd/{}", folder.as_raw_fd()))?, folder)));
    let (listed, folder) = match listed {
        Ok(listed) => listed,
        Err(e) if matches!(e.kind(), ErrorKind::NotFound | ErrorKind::NotADirectory) => return (all, true),
        Err(e) => {
            rouge_peer::log!("rouge-apps: the kinds of file of {} cannot be read: {e}", app.id);
            return (all, !links::can_pass(&e));
        }
    };
    let is_own = |name: &str| name.strip_prefix(app.id.as_str()).is_some_and(|rest| rest.starts_with('.') && rest.ends_with(".xml"));
    let mut files: Vec<String> = listed.take(NAMES_MAX).filter_map(|e| e.ok()?.file_name().into_string().ok()).filter(|n| is_own(n)).collect();
    files.sort();
    files.truncate(FILES_MAX);
    let mut is_whole = true;
    for name in files {
        let broken = |why: &str| rouge_peer::log!("rouge-apps: {}: {} of its kinds of file is passed over: {why}", app.id, name.escape_debug());
        // A pipe does not hold the open up.
        let file = description::open_beneath(&folder, &name, libc::O_RDONLY | libc::O_NONBLOCK, 0);
        let file = match file.and_then(|f| Ok((f.metadata()?, f))) {
            Ok((about, file)) if about.is_file() && about.len() <= FILE_MAX => file,
            Ok(_) => {
                broken("it is not a file, or is too large");
                continue;
            }
            Err(e) => {
                broken(&format!("it cannot be opened: {e}"));
                is_whole &= !links::can_pass(&e);
                continue;
            }
        };
        match names::run(helper, ("MIME", "1"), file, SAID_MAX, FILE_TIME) {
            Ok(answer) => match serde_json::from_slice::<Option<Vec<Said>>>(&answer) {
                Ok(Some(said)) => all.extend(said),
                Ok(None) => broken("it is not a description of kinds of file"),
                Err(_) => broken("its reader gave no answer that can be read"),
            },
            // The file's fault, if it ran.
            Err(e) => {
                broken(&e.to_string());
                is_whole &= !matches!(e, names::NoAnswer::NotStarted(_));
            }
        }
    }
    (all, is_whole)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::{json, Value};
    use std::sync::atomic::{AtomicU32, Ordering};

    const APP: &str = "org.example.Studio";

    /// A folder of a test's own, which has a system's table of kinds.
    struct Fixture(PathBuf);

    impl Drop for Fixture {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    impl Fixture {
        fn new() -> Fixture {
            static N: AtomicU32 = AtomicU32::new(0);
            let root = std::env::temp_dir().join(format!("rouge-apps-kinds-{}-{}", std::process::id(), N.fetch_add(1, Ordering::Relaxed)));
            let _ = std::fs::remove_dir_all(&root);
            let table = Fixture(root);
            table.put("mime/globs2", "# a comment\n50:application/json:*.json\n50:image/vnd.dxf:*.dxf\n50:text/plain:*.TXT\n50:application/x-compressed-tar:*.tar.gz\n10:text/x-makefile:makefile\n50:application/x-only-a-glob:*.onlyglob\n");
            table.put("mime/types", "application/json\nimage/vnd.dxf\ntext/plain\napplication/x-executable\napplication/x-Mixed\n");
            table.put("mime/aliases", "application/acad image/vnd.dxf\n");
            table.put("mimeapps.list", "[Default Applications]\napplication/x-refused=rouge-not-opened.desktop\napplication/x-chosen=org.example.Files.desktop\n");
            table
        }

        fn put(&self, path: &str, text: &str) -> PathBuf {
            let path = self.0.join(path);
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(&path, text).unwrap();
            path
        }

        fn kinds(&self) -> Kinds {
            Kinds::by(self.0.join("mime"), self.0.join("mimeapps.list"))
        }

        /// A build of `id` with these packages, whose entry opens `opens`.
        fn app(&self, build: &str, id: &str, packages: &[(&str, &str)], opens: &[&str]) -> AppBuild {
            for (name, xml) in packages {
                self.put(&format!("{build}/{PACKAGES}/{name}"), xml);
            }
            let entry = format!("[Desktop Entry]\nType=Application\nName=x\nMimeType={};\n", opens.join(";"));
            self.put(&format!("{build}/export/share/applications/{id}.desktop"), &entry);
            AppBuild { id: id.into(), build: self.0.join(build) }
        }

        /// An app of one package, which opens every kind that it names.
        fn studio(&self, types: &str, opens: &[&str]) -> AppBuild {
            self.app("studio", APP, &[(&format!("{APP}.xml"), &package(types))], opens)
        }

        fn ask(&self, apps: &[AppBuild], languages: &[&str]) -> Vec<Value> {
            ask(&self.kinds(), apps, languages)
        }
    }

    fn ask(kinds: &Kinds, apps: &[AppBuild], languages: &[&str]) -> Vec<Value> {
        let languages: Vec<String> = languages.iter().map(|l| l.to_string()).collect();
        let answer = kinds.answer(&crate::tests::built("rouge-apps-names"), apps, &languages).unwrap();
        answer.kinds.iter().map(|k| serde_json::to_value(k).unwrap()).collect()
    }

    fn package(types: &str) -> String {
        format!("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<mime-info xmlns=\"http://www.freedesktop.org/standards/shared-mime-info\">\n{types}\n</mime-info>\n")
    }

    fn mime_type(kind: &str, globs: &[&str]) -> String {
        let globs: String = globs.iter().map(|g| format!("<glob pattern=\"{g}\"/>")).collect();
        format!("<mime-type type=\"{kind}\">{globs}</mime-type>")
    }

    fn one(kind: &str, extensions: &[&str]) -> Value {
        json!({ "app": APP, "kind": kind, "extensions": extensions })
    }

    fn kinds_of(answer: &[Value]) -> Vec<&str> {
        answer.iter().map(|k| k["kind"].as_str().unwrap()).collect()
    }

    // Four shapes that apps' own files have.
    #[test]
    fn a_language_as_the_files_write_it_is_a_tag() {
        for (written, tag) in [("", "en"), ("pt_BR", "pt-br"), ("sr@latin", "sr-latn"), ("sr_ME@latin", "sr-latn-me"), ("uz@cyrillic", "uz-cyrl"), ("zh_Hant_TW", "zh-hant-tw")] {
            assert_eq!(tag_of(written), tag, "{written}");
        }
        // No tag: a comment in such a language is left out.
        for written in ["ca@valencia", "@latin", "sr@", "sr@latin@latin"] {
            assert!(!description::is_tag(&tag_of(written)), "{written}");
        }
    }

    #[test]
    fn a_project_format_a_system_kind_many_languages_and_two_extensions() {
        let table = Fixture::new();
        let translations: String = (0..43).map(|n| format!("<comment xml:lang=\"{}{}\">Name {n}</comment>", char::from(b'a' + (n / 26) as u8), char::from(b'a' + (n % 26) as u8))).collect();
        let types = [
            // A parent that leads to a program in the system's table says nothing here.
            "<mime-type type=\"application/x-Film-Project\"><comment>Film project</comment><comment xml:lang=\"pt_BR\">Projeto</comment><sub-class-of type=\"application/json\"/><alias type=\"application/x-film-other\"/><magic priority=\"50\"><match type=\"string\" value=\"{\" offset=\"0\"/></magic><glob pattern=\"*.FcProj\" weight=\"60\" case-sensitive=\"true\"/><icon name=\"x\"/></mime-type>",
            "<mime-type type=\"image/vnd.dxf\"><glob pattern=\"*.dxf\"/></mime-type>",
            &format!("<mime-type type=\"image/x-many\"><comment>Many</comment>{translations}<glob pattern=\"*.many\"/></mime-type>"),
            "<mime-type type=\"application/x-effect\"><glob pattern=\"*.ecproj\"/><glob pattern=\"*.ecprojx\"/><glob pattern=\"*.ecproj\"/><glob-deleteall/></mime-type>",
        ]
        .concat();
        let app = table.studio(&types, &["application/x-film-project", "image/vnd.dxf", "Image/X-Many", "application/x-effect"]);
        let named = |mut value: Value, name: Value| {
            value["name"] = name;
            value
        };
        assert_eq!(table.ask(std::slice::from_ref(&app), &["pt-BR", "ab", "zz"]), [
            one("application/x-effect", &["ecproj", "ecprojx"]),
            named(one("application/x-film-project", &["fcproj"]), json!({ "en": "Film project", "pt-BR": "Projeto" })),
            named(one("image/x-many", &["many"]), json!({ "en": "Many", "ab": "Name 1" })),
        ]);
        assert_eq!(table.ask(&[app], &[])[2]["name"], json!({ "en": "Many" }));
    }

    #[test]
    fn what_the_system_knows_and_what_no_app_may_bring_is_refused() {
        let table = Fixture::new();
        // Each with an extension that nothing else refuses, and named by the entry.
        let refused = [
            "text/plain", "application/x-mixed", "application/acad", "application/x-only-a-glob", "application/x-refused",
            "x-scheme-handler/example", "inode/x-thing", "multipart/x-thing", "x-content/x-thing",
            "noslash", "a/b/c", "application/x space", "/x", "application/", "application/-x",
        ];
        for (n, kind) in refused.iter().enumerate() {
            let app = table.app(&format!("r{n}"), APP, &[(&format!("{APP}.xml"), &package(&mime_type(kind, &["*.fresh"])))], &[kind]);
            assert_eq!(table.ask(&[app], &[]), [Value::Null; 0], "{kind}");
        }
        let long = "a".repeat(25);
        let (fits, long) = (format!("*.{}", "a".repeat(24)), format!("*.{long}"));
        // Refused one by one; the rest of the kind stays.
        // The Kelvin sign is no "k".
        let globs = ["*.\u{212a}ey", "*.dxf", "*.DXF", "*.txt", "*.onlyglob", "*.a.b", "*.", "*.a b", "*.é", &long, "name", "*.[ch]", "*ext", "*.x*", &fits, "*.ok_-+1"];
        let app = table.studio(&(mime_type("application/x-a", &globs) + &mime_type("application/x-none", &["*.json"])), &["application/x-a", "application/x-none"]);
        assert_eq!(table.ask(&[app], &[]), [one("application/x-a", &[&"a".repeat(24), "ok_-+1"])]);
    }

    #[test]
    fn only_a_kind_that_the_apps_own_entry_opens_counts() {
        let table = Fixture::new();
        let types = mime_type("application/x-a", &["*.a"]) + &mime_type("application/x-b", &["*.b"]) + &mime_type("application/x-c", &["*.c"]);
        let app = table.studio(&types, &["application/x-a"]);
        table.put(&format!("studio/export/share/applications/{APP}.hidden.desktop"), "[Desktop Entry]\nType=Application\nHidden=true\nMimeType=application/x-b;\n");
        table.put("studio/export/share/applications/org.example.Studios.desktop", "[Desktop Entry]\nType=Application\nMimeType=application/x-c;\n");
        assert_eq!(kinds_of(&table.ask(&[app], &[])), ["application/x-a"]);
    }

    #[test]
    fn an_apps_kinds_and_extensions_are_bounded() {
        let table = Fixture::new();
        let many: Vec<String> = (0..40).map(|n| format!("application/x-k{n:02}")).collect();
        let globs: Vec<String> = (0..10).map(|n| format!("*.e{n}")).collect();
        let globs: Vec<&str> = globs.iter().map(String::as_str).collect();
        let types: String = many.iter().rev().map(|k| mime_type(k, &globs)).collect();
        let app = table.studio(&types, &many.iter().map(String::as_str).collect::<Vec<_>>());
        let answer = table.ask(&[app], &[]);
        assert_eq!(kinds_of(&answer), many[..32].iter().map(String::as_str).collect::<Vec<_>>());
        assert_eq!(answer[0]["extensions"], json!(["e0", "e1", "e2", "e3", "e4", "e5", "e6", "e7"]));
    }

    #[test]
    fn a_name_is_short_plain_text() {
        let table = Fixture::new();
        let types = format!(
            "<mime-type type=\"application/x-a\"><comment xml:lang=\"en\">Not this</comment><comment> A\n &amp; &#x41; <![CDATA[<b>]]>&#x202e; </comment><comment xml:lang=\"fr\">{}</comment><comment xml:lang=\"de\">  </comment><comment xml:lang=\"x\">No tag</comment><glob pattern=\"*.a\"/></mime-type>",
            "é".repeat(200)
        );
        let app = table.studio(&types, &["application/x-a"]);
        assert_eq!(table.ask(&[app], &["fr", "de", "x"])[0]["name"], json!({ "en": "A & A <b>", "fr": "é".repeat(120) }));
    }

    #[test]
    fn a_broken_file_changes_nothing_for_the_others() {
        let table = Fixture::new();
        let good = package(&mime_type("application/x-good", &["*.good"]));
        let bad = mime_type("application/x-bad", &["*.bad"]);
        let deep = "<a>".repeat(20) + &"</a>".repeat(20);
        let broken = [
            package(&bad).replace("</mime-info>\n", ""),
            package(&bad).replace("</mime-type>", ""),
            package(&format!("{bad}&unknown;")),
            package(&format!("{bad}{deep}")),
            package(&bad).replace("mime-info", "other"),
            format!("{}<mime-info/>", package(&bad)),
            "not XML at all".into(),
            String::new(),
        ];
        let opens = ["application/x-good", "application/x-bad"];
        for (n, xml) in broken.iter().enumerate() {
            let files = [(format!("{APP}.a.xml"), xml.as_str()), (format!("{APP}.xml"), good.as_str())];
            let files: Vec<(&str, &str)> = files.iter().map(|(n, x)| (n.as_str(), *x)).collect();
            let app = table.app(&format!("b{n}"), APP, &files, &opens);
            assert_eq!(table.ask(&[app], &[]), [one("application/x-good", &["good"])], "{xml:?}");
        }
        // A DOCTYPE is passed over, and its entities are not known.
        let doctype = "<!DOCTYPE mime-info [<!ENTITY a \"aaaa\">]>\n<mime-info>";
        let typed = package(&bad).replace("<mime-info xmlns=\"http://www.freedesktop.org/standards/shared-mime-info\">", doctype);
        let app = table.app("typed", APP, &[(&format!("{APP}.xml"), &typed)], &opens);
        assert_eq!(kinds_of(&table.ask(&[app], &[])), ["application/x-bad"]);
        let used = typed.replace("</mime-type>", "<comment>&a;</comment></mime-type>");
        let app = table.app("used", APP, &[(&format!("{APP}.xml"), &used)], &opens);
        assert_eq!(table.ask(&[app], &[]), [Value::Null; 0]);
    }

    #[test]
    fn only_the_apps_own_plain_files_are_read() {
        let table = Fixture::new();
        let of = |name: &str| package(&mime_type(&format!("application/x-{name}"), &[&format!("*.{name}")]));
        let opens: Vec<String> = ["good", "linked", "large", "other", "plain", "ninth"].iter().map(|n| format!("application/x-{n}")).collect();
        let opens: Vec<&str> = opens.iter().map(String::as_str).collect();
        let large = of("large") + &" ".repeat(FILE_MAX as usize);
        let files = [
            (format!("{APP}.xml"), of("good")),
            (format!("{APP}.large.xml"), large),
            // Another app's names.
            (format!("{APP}s.xml"), of("other")),
            ("other.xml".into(), of("plain")),
        ];
        let files: Vec<(&str, &str)> = files.iter().map(|(n, x)| (n.as_str(), x.as_str())).collect();
        let app = table.app("files", APP, &files, &opens);
        let folder = app.build.join(PACKAGES);
        let elsewhere = table.put("elsewhere.xml", &of("linked"));
        std::os::unix::fs::symlink(&elsewhere, folder.join(format!("{APP}.link.xml"))).unwrap();
        std::fs::create_dir(folder.join(format!("{APP}.folder.xml"))).unwrap();
        let pipe = std::ffi::CString::new(folder.join(format!("{APP}.pipe.xml")).into_os_string().into_encoded_bytes()).unwrap();
        // SAFETY: a name that ends in a zero byte.
        assert_eq!(unsafe { libc::mkfifo(pipe.as_ptr(), 0o600) }, 0);
        let kinds = table.kinds();
        assert_eq!(kinds_of(&ask(&kinds, std::slice::from_ref(&app), &[])), ["application/x-good"]);
        // None of them is a fault of ours: they are not looked at again.
        assert_eq!(kinds.kept.lock().unwrap().apps.len(), 1);
        // A link on the way to them is not followed either.
        for part in ["export", "export/share", "export/share/mime", PACKAGES] {
            let other = table.0.join(format!("linked-{}", part.len()));
            std::fs::create_dir_all(other.join(part).parent().unwrap()).unwrap();
            std::os::unix::fs::symlink(app.build.join(part), other.join(part)).unwrap();
            // With an entry of its own, where the link leaves room for one.
            if other.join("export/share").symlink_metadata().is_ok_and(|m| m.is_dir()) {
                table.put(&format!("linked-{}/export/share/applications/{APP}.desktop", part.len()), &format!("[Desktop Entry]\nType=Application\nMimeType={};\n", opens.join(";")));
            }
            assert_eq!(table.ask(&[AppBuild { id: APP.into(), build: other }], &[]), [Value::Null; 0], "{part}");
        }
        // Eight files, in the order of their names.
        let files: Vec<(String, String)> = (0..8).map(|n| (format!("{APP}.{n}.xml"), of("good"))).chain([(format!("{APP}.9.xml"), of("ninth"))]).collect();
        let files: Vec<(&str, &str)> = files.iter().map(|(n, x)| (n.as_str(), x.as_str())).collect();
        let app = table.app("many", APP, &files, &opens);
        assert_eq!(kinds_of(&table.ask(&[app], &[])), ["application/x-good"]);
    }

    #[test]
    fn two_apps_may_bring_the_same_and_the_order_is_by_app() {
        let table = Fixture::new();
        let app = |build: &str, id: &str| table.app(build, id, &[(&format!("{id}.xml"), &package(&mime_type("application/x-a", &["*.a"])))], &["application/x-a"]);
        let answer = table.ask(&[app("two", "org.example.Two"), app("one", "org.example.One")], &[]);
        assert_eq!(answer.iter().map(|k| (k["app"].as_str().unwrap(), &k["extensions"])).collect::<Vec<_>>(), [("org.example.One", &json!(["a"])), ("org.example.Two", &json!(["a"]))]);
    }

    #[test]
    fn a_build_is_read_once_while_it_is_installed() {
        let table = Fixture::new();
        let kinds = table.kinds();
        let build = |at: &str, kind: &str| table.app(at, APP, &[(&format!("{APP}.xml"), &package(&mime_type(kind, &["*.a"])))], &[kind]);
        assert_eq!(kinds_of(&ask(&kinds, &[build("c1", "application/x-first")], &[])), ["application/x-first"]);
        // The same commit's folder is not read again.
        assert_eq!(kinds_of(&ask(&kinds, &[build("c1", "application/x-changed")], &[])), ["application/x-first"]);
        // An update is another folder, and what is gone is forgotten.
        assert_eq!(kinds_of(&ask(&kinds, &[build("c2", "application/x-second")], &[])), ["application/x-second"]);
        assert_eq!(kinds.kept.lock().unwrap().apps.len(), 1);
        assert_eq!(kinds_of(&ask(&kinds, &[build("c1", "application/x-changed")], &[])), ["application/x-changed"]);
        assert_eq!(ask(&kinds, &[], &[]), [Value::Null; 0]);
        let kept = kinds.kept.lock().unwrap();
        assert_eq!((kept.apps.len(), kept.bytes), (0, 0));
    }

    #[test]
    fn a_helper_that_fails_is_asked_again_and_without_the_table_nothing_is_given() {
        let table = Fixture::new();
        let app = table.studio(&mime_type("application/x-a", &["*.a"]), &["application/x-a"]);
        let (kinds, apps) = (table.kinds(), [app]);
        assert_eq!(kinds.answer(&table.0.join("no-helper"), &apps, &[]).unwrap().kinds, []);
        assert_eq!(kinds_of(&ask(&kinds, &apps, &[])), ["application/x-a"]);
        for file in ["mime/globs2", "mime/types", "mime/aliases"] {
            let table = Fixture::new();
            std::fs::remove_file(table.0.join(file)).unwrap();
            assert_eq!(table.kinds().answer(&crate::tests::built("rouge-apps-names"), &[], &[]).err(), Some(Reason::Failed), "{file}");
        }
        // The list of default apps is an image's alone.
        std::fs::remove_file(table.0.join("mimeapps.list")).unwrap();
        assert_eq!(table.kinds().answer(&crate::tests::built("rouge-apps-names"), &[], &[]).err(), None);
    }

    // A link in the place of the folder, here one to itself: nothing, and not
    // looked at again.
    #[test]
    fn a_link_in_the_place_of_the_folder_brings_nothing_and_is_kept() {
        let table = Fixture::new();
        let app = table.app("loop", APP, &[(&format!("{APP}.xml"), &package(&mime_type("application/x-a", &["*.a"])))], &["application/x-a"]);
        let folder = app.build.join(PACKAGES);
        std::fs::remove_dir_all(&folder).unwrap();
        std::os::unix::fs::symlink("packages", &folder).unwrap();
        let kinds = table.kinds();
        assert_eq!(ask(&kinds, std::slice::from_ref(&app), &[]), [Value::Null; 0]);
        assert_eq!(kinds.kept.lock().unwrap().apps.len(), 1);
        // And one to a folder elsewhere with a file of the app's name.
        std::fs::remove_file(&folder).unwrap();
        table.put(&format!("elsewhere/{APP}.xml"), &package(&mime_type("application/x-a", &["*.a"])));
        std::os::unix::fs::symlink(table.0.join("elsewhere"), &folder).unwrap();
        assert_eq!(table.ask(&[app], &[]), [Value::Null; 0]);
    }

    // The shell as the helper, which takes the file for its script.
    #[test]
    fn a_helper_that_ran_and_failed_is_the_files_fault() {
        let table = Fixture::new();
        let said = r#"echo '[{"kind":"application/x-a","globs":["*.a"],"comments":[]}]'"#;
        let ask = |build: &str, script: &str, opens: &[&str], helper: &str| {
            let app = table.app(build, APP, &[(&format!("{APP}.xml"), script)], opens);
            let kinds = table.kinds();
            let given = kinds.answer(Path::new(helper), std::slice::from_ref(&app), &[]).unwrap().kinds.len();
            let kept = kinds.kept.lock().unwrap().apps.len();
            (given, kept)
        };
        let opens = ["application/x-a"];
        assert_eq!(ask("good", said, &opens, "/bin/sh"), (1, 1));
        for (n, script) in [format!("{said}; exit 4"), "exit 4".into(), "echo nonsense".into(), "exec sleep 30".into()].iter().enumerate() {
            let start = std::time::Instant::now();
            assert_eq!(ask(&format!("bad{n}"), script, &opens, "/bin/sh"), (0, 1), "{script}");
            assert!(start.elapsed() < Duration::from_secs(15), "{script}");
        }
        assert_eq!(ask("none", said, &opens, "/nonexistent"), (0, 0));
        // An app that opens nothing: no helper is started.
        assert_eq!(ask("silent", said, &[], "/nonexistent"), (0, 1));
    }

    #[test]
    fn the_images_list_refuses_by_its_defaults_alone() {
        let table = Fixture::new();
        table.put("mimeapps.list", "[Added Associations]\napplication/x-added=rouge-not-opened.desktop\n [Default Applications] \n application/x-spaced = rouge-not-opened.desktop \napplication/x-first=rouge-not-opened.desktop;other.desktop;\napplication/x-second=other.desktop;rouge-not-opened.desktop;\n[Removed Associations]\napplication/x-removed=rouge-not-opened.desktop\n");
        let all = ["application/x-added", "application/x-first", "application/x-removed", "application/x-second", "application/x-spaced"];
        let types: String = all.iter().enumerate().map(|(n, k)| mime_type(k, &[&format!("*.e{n}")])).collect();
        let app = table.studio(&types, &all);
        assert_eq!(kinds_of(&table.ask(&[app], &[])), ["application/x-added", "application/x-removed", "application/x-second"]);
    }

    // Names give way before kinds do, and the answer is one a reader takes.
    #[test]
    fn the_answer_fits() {
        let kind = |n: usize| {
            let name = (0..9).map(|t| (format!("l{t}"), "\u{1f600}".repeat(NAME_MAX))).collect();
            FileKind { app: "a".repeat(255), kind: format!("application/{n:0>100}"), extensions: vec!["e".repeat(24); 8], name: Some(name) }
        };
        let answer = FileKindsAnswer { kinds: within((0..4000).map(kind).collect(), ANSWER_ROOM) };
        let (named, count) = (answer.kinds.iter().filter(|k| k.name.is_some()).count(), answer.kinds.len());
        assert!(count > 1000 && count < 4000, "{count}");
        assert!(named < 5, "{named}");
        assert!(crate::wire::answer(&answer, false).is_ok());
        let two = within((0..2).map(kind).collect(), ANSWER_ROOM);
        assert!(two.iter().all(|k| k.name.is_some()));
    }
}
