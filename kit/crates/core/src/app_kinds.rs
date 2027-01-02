//! The kinds of file that installed apps define for themselves (T3138): a project file of an app's
//! own, which the image's MIME database does not know. Our apps service reads each app's definitions
//! and answers `com.rougeos.Apps.FileKinds` (os/docs/apps-service.md); nothing here reads XML.
//!
//! **The system's table always wins.** These kinds are consulted only for a name that no glob of the
//! image's database matches, whole names, wildcards and compound endings included, and they have no
//! parents and no aliases. So the service is asked only then, for a kind the database does not have,
//! and for the list of all kinds; ordinary files never wait for it. It is not asked from a sandbox.
//!
//! Nothing is kept between requests: an app that is installed or removed counts from the next one.
//! One value is asked once at most, so a request for many files makes one call. Where the service is
//! absent, older than the call, slower than [`WITHIN`] or answers what cannot be read, there are no
//! such kinds, and one line in the log says so.
//!
//! What is answered is checked again here, by the service's own rules: these are strangers' words.
//!
//! The check of what an app itself opens (crate::opens) does not read them.

use std::collections::{BTreeMap, HashMap};
use std::io::{Read, Write};
use std::os::unix::net::UnixStream;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc;
use std::time::Duration;

use serde::Deserialize;

use crate::apps::Places;
use crate::entries::{self, Locale, Text};
use crate::opens::{self, MimeDb};

/// How long the service may take, from the connection to the last byte.
pub const WITHIN: Duration = Duration::from_secs(2);
/// The longest answer that is read: the service's own most.
pub const MAX_ANSWER: u64 = 1 << 20;
/// The longest ending, without its dot.
pub const MAX_EXTENSION: usize = 24;
/// The most endings kept of one kind, and kinds of one app.
const EXTENSIONS_OF_A_KIND: usize = 8;
const KINDS_OF_AN_APP: usize = 32;
/// The most language tags that are sent.
const LANGUAGES: usize = 8;

/// One kind that apps define.
#[derive(Default)]
struct AppKind {
    extensions: Vec<String>,
    /// By language tag, as asked (`pt-BR`), and `en`.
    names: BTreeMap<String, String>,
}

/// The kinds that installed apps define, as checked here. Empty: none, or none could be had.
#[derive(Default)]
pub struct AppKinds {
    kinds: BTreeMap<String, AppKind>,
    /// By an ending, the kinds that have it, in the order of their apps' ids.
    by_extension: HashMap<String, Vec<String>>,
}

#[derive(Deserialize)]
struct Answer {
    error: Option<String>,
    /// Read only without an error: an error has parameters of its own.
    parameters: Option<serde_json::Value>,
}

#[derive(Deserialize)]
struct Parameters {
    kinds: Vec<FileKind>,
}

#[derive(Deserialize)]
struct FileKind {
    app: String,
    kind: String,
    extensions: Vec<String>,
    name: Option<BTreeMap<String, String>>,
}

/// Whether `kind` (canonical, lowercased) can be one that only an app defines: a file's kind that
/// `system` does not have.
pub fn may_be_an_apps(system: &MimeDb, kind: &str) -> bool {
    opens::is_declarable(kind) && !kind.ends_with("/*") && !kind.starts_with("inode/") && !kind.starts_with("x-scheme-handler/") && kind != opens::ANY_FILE && !system.knows(kind)
}

/// The service's socket, for a process that may ask it.
fn socket(places: &Places) -> Option<PathBuf> {
    if places.is_sandboxed {
        return None;
    }
    #[cfg(feature = "test-hooks")]
    if let Some(socket) = std::env::var_os("KIT_TEST_APPS_SOCKET") {
        return Some(socket.into());
    }
    let folder = places.env.iter().find(|(name, _)| name == "XDG_RUNTIME_DIR").map(|(_, folder)| PathBuf::from(folder));
    Some(folder.filter(|folder| folder.is_absolute())?.join("rouge-apps/apps"))
}

impl AppKinds {
    /// Asks the apps service, waiting [`WITHIN`] at the most. `system` is the image's database.
    pub fn ask(places: &Places, system: &MimeDb) -> AppKinds {
        match socket(places) {
            Some(socket) => AppKinds::ask_at(&socket, &places.locale, system, WITHIN),
            None => AppKinds::default(),
        }
    }

    fn ask_at(socket: &Path, locale: &Locale, system: &MimeDb, within: Duration) -> AppKinds {
        let languages = tags(locale.tags());
        let call = serde_json::json!({ "method": "com.rougeos.Apps.FileKinds", "parameters": { "languages": languages } }).to_string();
        let socket = socket.to_path_buf();
        // On a thread of its own, so that the time holds for the connection too; one that is left
        // behind ends by the socket's own time limits.
        let (answered, answer) = mpsc::channel();
        let asking = std::thread::Builder::new().name("kit-app-kinds".into()).spawn(move || {
            let _ = answered.send(exchange(&socket, call.as_bytes(), within));
        });
        let said = asking.map_err(|e| e.to_string()).and_then(|_| answer.recv_timeout(within).map_err(|_| "it did not answer in time".to_string())?);
        match said.and_then(|bytes| AppKinds::parse(&bytes, system)) {
            Ok(kinds) => kinds,
            Err(why) => {
                static IS_SAID: AtomicBool = AtomicBool::new(false);
                if !IS_SAID.swap(true, Ordering::Relaxed) {
                    eprintln!("kit: the kinds of file that apps define cannot be had, so only the system's are known: {why}");
                }
                AppKinds::default()
            }
        }
    }

    /// The kinds of an answer that pass the rules here. Err for one that is not the call's answer.
    fn parse(bytes: &[u8], system: &MimeDb) -> Result<AppKinds, String> {
        let answer: Answer = serde_json::from_slice(bytes).map_err(|_| "its answer cannot be read".to_string())?;
        if let Some(error) = answer.error {
            return Err(entries::clean(&error));
        }
        let parameters = answer.parameters.ok_or("its answer is empty")?;
        let mut all = Parameters::deserialize(parameters).map_err(|_| "its answer cannot be read".to_string())?.kinds;
        all.sort_by(|a, b| a.app.cmp(&b.app));
        let mut out = AppKinds::default();
        let mut of_apps: HashMap<String, usize> = HashMap::new();
        for found in all {
            let kind = found.kind.to_ascii_lowercase();
            if !may_be_an_apps(system, &kind) {
                continue;
            }
            let mut extensions: Vec<String> = found.extensions.into_iter().filter(|e| is_extension(e) && system.kinds_of_name(&format!("a.{e}")).is_empty()).collect();
            extensions.truncate(EXTENSIONS_OF_A_KIND);
            let count = of_apps.entry(found.app).or_default();
            if extensions.is_empty() || *count >= KINDS_OF_AN_APP {
                continue;
            }
            *count += 1;
            let own = out.kinds.entry(kind.clone()).or_default();
            for extension in extensions {
                if !own.extensions.contains(&extension) {
                    let with = out.by_extension.entry(extension.clone()).or_default();
                    with.push(kind.clone());
                    own.extensions.push(extension);
                }
            }
            // The first app by id names it.
            for (language, name) in found.name.unwrap_or_default() {
                let name = entries::clean(&name);
                if !name.is_empty() {
                    own.names.entry(language).or_insert(name);
                }
            }
        }
        Ok(out)
    }

    /// The kinds of a regular file of this name, which no glob of the system's matches.
    pub fn of_name(&self, name: &str) -> &[String] {
        let found = name.rsplit_once('.').and_then(|(_, end)| self.by_extension.get(&end.to_lowercase()));
        found.map_or(&[], Vec::as_slice)
    }

    pub fn kinds(&self) -> impl Iterator<Item = &str> {
        self.kinds.keys().map(String::as_str)
    }

    /// The endings of `kind`'s files, without the dot; None for a kind that is no app's.
    pub fn extensions(&self, kind: &str) -> Option<&[String]> {
        self.kinds.get(kind).map(|k| &k.extensions[..])
    }

    /// What `kind` is called: in the first of the person's languages that it has, else in English.
    pub fn name(&self, kind: &str, locale: &Locale) -> Option<Text> {
        let names = &self.kinds.get(kind)?.names;
        let (language, name) = tags(locale.tags()).iter().map(String::as_str).chain(["en"]).find_map(|tag| names.get_key_value(tag))?;
        Some(Text { text: name.clone(), language: entries::language_tag(language) })
    }
}

/// Languages as a locale writes them (`fr_FR.UTF-8`), the best first, as the service takes them: BCP 47
/// tags, each once, [`LANGUAGES`] at the most. What is no language (`C`, `POSIX`) is left out: one tag that
/// is none would make the whole call malformed.
fn tags<'a>(written: impl Iterator<Item = &'a str>) -> Vec<String> {
    let mut tags: Vec<String> = Vec::new();
    for tag in written.filter_map(entries::language_tag) {
        if !tags.contains(&tag) && tags.len() < LANGUAGES {
            tags.push(tag);
        }
    }
    tags
}

fn is_extension(e: &str) -> bool {
    !e.is_empty() && e.len() <= MAX_EXTENSION && e.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b"_-+".contains(&b))
}

/// One Varlink call: the answer without its zero byte.
fn exchange(socket: &Path, call: &[u8], within: Duration) -> Result<Vec<u8>, String> {
    let text = |e: std::io::Error| e.to_string();
    let mut stream = UnixStream::connect(socket).map_err(text)?;
    stream.set_read_timeout(Some(within)).map_err(text)?;
    stream.set_write_timeout(Some(within)).map_err(text)?;
    stream.write_all(&[call, b"\0"].concat()).map_err(text)?;
    let mut answer = Vec::new();
    let mut read = stream.take(MAX_ANSWER + 1);
    let mut block = [0; 16 << 10];
    loop {
        let n = read.read(&mut block).map_err(text)?;
        if n == 0 {
            return Err("its answer is cut short or too long".into());
        }
        if let Some(end) = block[..n].iter().position(|&b| b == 0) {
            answer.extend_from_slice(&block[..end]);
            return Ok(answer);
        }
        answer.extend_from_slice(&block[..n]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn asked(locale: &str) -> Vec<String> {
        tags(Locale::new(locale).tags())
    }

    #[test]
    fn a_locales_name_is_asked_as_a_tag() {
        assert_eq!(asked("fr_FR.UTF-8"), ["fr-FR", "fr"]);
        assert_eq!(asked("sr_RS.UTF-8@latin"), ["sr-Latn-RS", "sr-RS", "sr-Latn", "sr"]);
    }

    #[test]
    fn c_and_posix_are_never_asked() {
        for none in ["C", "C.UTF-8", "POSIX", ""] {
            assert!(asked(none).is_empty(), "{none:?}");
        }
        assert!(tags(["C", "POSIX"].into_iter()).is_empty());
    }

    #[test]
    fn what_is_no_tag_is_left_out() {
        assert_eq!(tags(["english", "f", "fr_FR_x_y", "12", "de"].into_iter()), ["de"]);
    }

    #[test]
    fn eight_tags_are_asked_at_the_most() {
        let many = ["aa", "ab", "ac", "ad", "ae", "af", "ag", "ah", "ai", "aj"];
        assert_eq!(tags(many.into_iter()), many[..8]);
    }

    #[test]
    fn an_error_with_parameters_of_its_own_is_told_as_the_error() {
        for error in ["org.varlink.service.MethodNotFound", "com.rougeos.Apps.NotAllowed"] {
            let answer = format!(r#"{{"error":"{error}","parameters":{{"method":"com.rougeos.Apps.FileKinds"}}}}"#);
            assert_eq!(AppKinds::parse(answer.as_bytes(), &MimeDb::default()).err().as_deref(), Some(error));
        }
    }

    #[test]
    fn a_kind_with_no_name_is_taken() {
        let answer = br#"{"parameters":{"kinds":[{"app":"org.a","kind":"a/own","extensions":["own"]}]}}"#;
        let kinds = AppKinds::parse(answer, &MimeDb::default()).unwrap();
        assert_eq!(kinds.of_name("x.own"), ["a/own"]);
        assert_eq!(kinds.name("a/own", &Locale::new("fr_FR")), None);
    }
}
