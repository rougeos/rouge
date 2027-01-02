//! What one of our apps says of its settings, in `share/rouge/settings.json`
//! of its package (D578, os/docs/apps-service.md): the rows of its page, and
//! never a value. The build of the image reads it strictly; the computer
//! passes over a key or a kind of row that it does not know, so that an older
//! image can read a newer app. Limits, ids and texts are strict everywhere.

use serde_json::{json, Map, Value};
use std::collections::BTreeSet;
use std::ffi::CString;
use std::fs::File;
use std::io::{ErrorKind, Read as _};
use std::os::fd::{AsRawFd, FromRawFd};
use std::path::Path;

const FILE: &str = "files/share/rouge/settings.json";
pub const SIZE_MAX: u64 = 256 << 10;
const GROUPS_MAX: usize = 16;
const ROWS_MAX: usize = 64;
const LANGUAGES_MAX: usize = 64;
const KEYWORDS_MAX: usize = 8;
/// In characters.
const TEXT_MAX: usize = 120;
const DETAIL_MAX: usize = 200;
const KINDS: [&str; 4] = ["switch", "choice", "status", "button"];

/// Why a description cannot be used: the word that is given to Settings, and
/// what is wrong, for the journal and for the build.
#[derive(Debug)]
pub struct Unusable {
    pub word: &'static str,
    pub why: String,
}

fn unusable(word: &'static str, why: impl Into<String>) -> Unusable {
    Unusable { word, why: why.into() }
}

fn broken(why: impl Into<String>) -> Unusable {
    unusable("broken", why)
}

/// A name in an open folder, or beneath it: no link is followed, and nothing
/// outside the folder is reached. With `resolve` for what else is refused.
pub fn open_beneath(folder: &File, path: &str, flags: libc::c_int, resolve: u64) -> std::io::Result<File> {
    let path = CString::new(path)?;
    // SAFETY: a structure of numbers, of which zero is "none".
    let mut how: libc::open_how = unsafe { std::mem::zeroed() };
    how.flags = (flags | libc::O_CLOEXEC) as u64;
    how.resolve = libc::RESOLVE_BENEATH | libc::RESOLVE_NO_SYMLINKS | libc::RESOLVE_NO_MAGICLINKS | resolve;
    // SAFETY: an open folder, a name that ends in a zero byte, and the
    // structure with its own size.
    let fd = unsafe { libc::syscall(libc::SYS_openat2, folder.as_raw_fd(), path.as_ptr(), &how, std::mem::size_of_val(&how)) };
    if fd < 0 {
        return Err(std::io::Error::last_os_error());
    }
    // SAFETY: a new descriptor, which is ours alone.
    Ok(unsafe { File::from_raw_fd(fd as i32) })
}

/// The description in a build's folder. None when it has none.
pub fn read(build: &Path, is_strict: bool) -> Option<Result<Value, Unusable>> {
    let file = File::open(build).and_then(|folder| open_beneath(&folder, FILE, libc::O_RDONLY | libc::O_NONBLOCK, 0));
    let file = match file {
        Ok(file) => file,
        Err(e) if matches!(e.kind(), ErrorKind::NotFound | ErrorKind::NotADirectory) => return None,
        Err(e) if e.raw_os_error() == Some(libc::ELOOP) => return Some(Err(broken("it is a link, or behind one"))),
        Err(e) => return Some(Err(unusable("failed", e.to_string()))),
    };
    Some(bytes(file).and_then(|b| parse(&b, is_strict)))
}

/// Its bytes: the size is looked at before anything is read.
fn bytes(file: File) -> Result<Vec<u8>, Unusable> {
    let failed = |e: std::io::Error| unusable("failed", e.to_string());
    let about = file.metadata().map_err(failed)?;
    if !about.is_file() {
        return Err(broken("it is not a file"));
    }
    let too_large = || unusable("too_large", format!("it has more than {SIZE_MAX} bytes"));
    if about.len() > SIZE_MAX {
        return Err(too_large());
    }
    let mut bytes = Vec::new();
    file.take(SIZE_MAX + 1).read_to_end(&mut bytes).map_err(failed)?;
    if bytes.len() as u64 > SIZE_MAX {
        return Err(too_large());
    }
    Ok(bytes)
}

/// The description, with the keys and rows that are known and no others.
pub fn parse(bytes: &[u8], is_strict: bool) -> Result<Value, Unusable> {
    let all: Value = serde_json::from_slice(bytes).map_err(|e| broken(e.to_string()))?;
    let all = object(&all, "the file")?;
    match all.get("version").and_then(Value::as_u64) {
        Some(1) => {}
        Some(other) => return Err(unusable("version", format!("version {other}"))),
        None => return Err(broken("no version")),
    }
    let only = |what: &Map<String, Value>, known: &[&str], of: &str| match what.keys().find(|k| !known.contains(&k.as_str())) {
        Some(key) if is_strict => Err(broken(format!("{of} has a key that is not known: {key:?}"))),
        _ => Ok(()),
    };
    only(all, &["version", "groups"], "the file")?;
    let groups = list(all.get("groups"), "groups", GROUPS_MAX)?;
    if is_strict && groups.is_empty() {
        return Err(broken("the file has no group"));
    }
    let (mut group_ids, mut row_ids, mut count, mut kept) = (BTreeSet::new(), BTreeSet::new(), 0, Vec::new());
    for group in groups {
        let group = object(group, "a group")?;
        only(group, &["id", "title", "rows"], "a group")?;
        let group_id = id(group, &mut group_ids)?;
        let mut rows = Vec::new();
        for row in list(group.get("rows"), "rows", ROWS_MAX)? {
            let row = object(row, "a row")?;
            let row_id = id(row, &mut row_ids)?;
            count += 1;
            if count > ROWS_MAX {
                return Err(broken(format!("more than {ROWS_MAX} rows")));
            }
            let kind = row.get("kind").and_then(Value::as_str).ok_or_else(|| broken(format!("the row {row_id} has no kind")))?;
            if !KINDS.contains(&kind) {
                if is_strict {
                    return Err(broken(format!("the row {row_id} is of a kind that is not known: {kind:?}")));
                }
                continue;
            }
            only(row, &["id", "kind", "label", "detail", "keywords"], "a row")?;
            let label = texts(row.get("label"), "label", |v| text(v, TEXT_MAX))?.ok_or_else(|| broken(format!("the row {row_id} has no label")))?;
            let mut known = json!({ "id": row_id, "kind": kind, "label": label });
            if let Some(detail) = texts(row.get("detail"), "detail", |v| text(v, DETAIL_MAX))? {
                known["detail"] = detail;
            }
            let words = |v: &Value| v.as_array().is_some_and(|w| w.len() <= KEYWORDS_MAX && w.iter().all(|w| text(w, TEXT_MAX)));
            if let Some(keywords) = texts(row.get("keywords"), "keywords", words)? {
                known["keywords"] = keywords;
            }
            rows.push(known);
        }
        let title = texts(group.get("title"), "title", |v| text(v, TEXT_MAX))?;
        if rows.is_empty() {
            if is_strict {
                return Err(broken(format!("the group {group_id} has no row")));
            }
            continue;
        }
        let mut known = json!({ "id": group_id, "rows": rows });
        if let Some(title) = title {
            known["title"] = title;
        }
        kept.push(known);
    }
    Ok(json!({ "version": 1, "groups": kept }))
}

fn object<'a>(value: &'a Value, what: &str) -> Result<&'a Map<String, Value>, Unusable> {
    value.as_object().ok_or_else(|| broken(format!("{what} is not an object")))
}

fn list<'a>(value: Option<&'a Value>, what: &str, most: usize) -> Result<&'a Vec<Value>, Unusable> {
    let list = value.and_then(Value::as_array).ok_or_else(|| broken(format!("{what} is not a list")))?;
    if list.len() > most {
        return Err(broken(format!("more than {most} {what}")));
    }
    Ok(list)
}

/// `[a-z][a-z0-9-]{0,63}`, and not one of `seen`.
fn id<'a>(of: &'a Map<String, Value>, seen: &mut BTreeSet<&'a str>) -> Result<&'a str, Unusable> {
    let is_id = |id: &&str| {
        let is_rest = |b: u8| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-';
        id.len() <= 64 && id.bytes().next().is_some_and(|b| b.is_ascii_lowercase()) && id.bytes().all(is_rest)
    };
    let id = of.get("id").and_then(Value::as_str).filter(is_id).ok_or_else(|| broken("an id is missing or is none"))?;
    if !seen.insert(id) {
        return Err(broken(format!("the id {id} is there twice")));
    }
    Ok(id)
}

/// Plain text, of some length.
fn text(value: &Value, most: usize) -> bool {
    value.as_str().is_some_and(|t| !t.is_empty() && t.chars().count() <= most && !t.chars().any(char::is_control))
}

/// A language tag: two or three letters, and parts of letters and digits.
pub fn is_tag(t: &str) -> bool {
    let mut parts = t.split('-');
    let language = parts.next().unwrap_or_default();
    t.len() <= 35 && (2..=3).contains(&language.len()) && language.bytes().all(|b| b.is_ascii_alphabetic()) && parts.all(|p| !p.is_empty() && p.bytes().all(|b| b.is_ascii_alphanumeric()))
}

/// Something by language tag, `en` always there. None when the key is not.
fn texts(value: Option<&Value>, what: &str, is_right: impl Fn(&Value) -> bool) -> Result<Option<Value>, Unusable> {
    let Some(value) = value else { return Ok(None) };
    let all = object(value, what)?;
    if !all.contains_key("en") || all.len() > LANGUAGES_MAX || !all.iter().all(|(tag, v)| is_tag(tag) && is_right(v)) {
        return Err(broken(format!("{what}: not by language tag with en, too long, too many, or not plain text")));
    }
    Ok(Some(value.clone()))
}

/// The build of the image's check: each build folder's description, strictly.
/// The sentences of what is wrong.
/// None at all, and a folder that cannot be opened, are wrong too: a pattern
/// that found nothing must not pass.
pub fn check(builds: &[std::path::PathBuf]) -> Vec<String> {
    if builds.is_empty() {
        return vec!["no build to check".into()];
    }
    let wrong = |build: &std::path::PathBuf| {
        let folder = std::fs::read_dir(build).map_err(|e| unusable("failed", e.to_string()));
        let e = folder.err().or_else(|| read(build, true)?.err())?;
        Some(format!("{}: {}: {}", build.display(), e.word, e.why.escape_debug()))
    };
    builds.iter().filter_map(wrong).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn file(groups: Value) -> Vec<u8> {
        serde_json::to_vec(&json!({ "version": 1, "groups": groups })).unwrap()
    }

    fn row(id: &str) -> Value {
        json!({ "id": id, "kind": "switch", "label": { "en": "A" } })
    }

    fn group(id: &str, rows: Vec<Value>) -> Value {
        json!({ "id": id, "rows": rows })
    }

    fn one(row: Value) -> Vec<u8> {
        file(json!([group("g", vec![row])]))
    }

    /// The word, of the build's reading and of the computer's.
    fn words(file: &[u8]) -> (Option<&'static str>, Option<&'static str>) {
        (parse(file, true).err().map(|e| e.word), parse(file, false).err().map(|e| e.word))
    }

    const GOOD: (Option<&str>, Option<&str>) = (None, None);
    const BROKEN: (Option<&str>, Option<&str>) = (Some("broken"), Some("broken"));
    const STRICT: (Option<&str>, Option<&str>) = (Some("broken"), None);

    #[test]
    fn a_whole_one_is_given_as_it_is() {
        let all = json!({ "version": 1, "groups": [ { "id": "text", "title": { "en": "Text", "fr": "Texte" }, "rows": [
            { "id": "text-size", "kind": "choice", "label": { "en": "Text size", "pt-BR": "Tamanho" }, "detail": { "en": "Of the shell" }, "keywords": { "en": ["font size", "zoom"] } } ] } ] });
        let bytes = serde_json::to_vec(&all).unwrap();
        assert_eq!((parse(&bytes, true).unwrap(), parse(&bytes, false).unwrap()), (all.clone(), all));
    }

    #[test]
    fn every_limit() {
        let many = |n: usize| (0..n).map(|i| row(&format!("r{i}"))).collect::<Vec<_>>();
        let groups = |n: usize| file((0..n).map(|i| group(&format!("g{i}"), vec![row(&format!("r{i}"))])).collect());
        assert_eq!((words(&groups(16)), words(&groups(17))), (GOOD, BROKEN));
        assert_eq!((words(&file(json!([group("g", many(64))]))), words(&file(json!([group("g", many(65))])))), (GOOD, BROKEN));
        let two = |n: usize| file(json!([group("g", many(40)), group("h", (0..n).map(|i| row(&format!("s{i}"))).collect())]));
        assert_eq!((words(&two(24)), words(&two(25))), (GOOD, BROKEN), "rows of all groups together");
        let languages = |n: usize| {
            let mut label: Map<String, Value> = (0..n - 1).map(|i| (format!("aa-{i}"), "A".into())).collect();
            label.insert("en".into(), "A".into());
            one(json!({ "id": "a", "kind": "switch", "label": label }))
        };
        assert_eq!((words(&languages(64)), words(&languages(65))), (GOOD, BROKEN));
        let label = |n: usize| one(json!({ "id": "a", "kind": "switch", "label": { "en": "é".repeat(n) } }));
        assert_eq!((words(&label(120)), words(&label(121))), (GOOD, BROKEN));
        let detail = |n: usize| one(json!({ "id": "a", "kind": "switch", "label": { "en": "A" }, "detail": { "en": "é".repeat(n) } }));
        assert_eq!((words(&detail(200)), words(&detail(201))), (GOOD, BROKEN));
        let keywords = |n: usize, w: &str| one(json!({ "id": "a", "kind": "switch", "label": { "en": "A" }, "keywords": { "en": vec![w; n] } }));
        assert_eq!((words(&keywords(8, "k")), words(&keywords(9, "k"))), (GOOD, BROKEN));
        assert_eq!(words(&keywords(1, &"k".repeat(121))), BROKEN);
        assert_eq!((words(&one(row(&"a".repeat(64)))), words(&one(row(&"a".repeat(65))))), (GOOD, BROKEN));
    }

    #[test]
    fn ids_and_texts_are_strict_everywhere() {
        for bad in ["", "A", "1a", "-a", "a_b", "a b", "é"] {
            assert_eq!(words(&one(row(bad))), BROKEN, "{bad:?}");
            assert_eq!(words(&file(json!([group(bad, vec![row("a")])]))), BROKEN, "group {bad:?}");
        }
        assert_eq!(words(&file(json!([group("g", vec![row("a")]), group("h", vec![row("a")])]))), BROKEN, "a row's id once in the file");
        assert_eq!(words(&file(json!([group("g", vec![row("a")]), group("g", vec![row("b")])]))), BROKEN);
        for label in [json!({}), json!({ "fr": "A" }), json!({ "en": "" }), json!({ "en": "a\nb" }), json!({ "en": "a\u{7}" }), json!({ "en": "a\u{85}" }), json!({ "en": 1 }), json!({ "en": "A", "x": "B" }), json!({ "en": "A", "fr_FR": "B" }), json!({ "en": "A", "fr-": "B" }), json!("A")] {
            assert_eq!(words(&one(json!({ "id": "a", "kind": "switch", "label": label }))), BROKEN, "{label}");
        }
        assert_eq!(words(&one(json!({ "id": "a", "kind": "switch" }))), BROKEN);
        assert_eq!(words(&one(json!({ "id": "a", "label": { "en": "A" } }))), BROKEN);
        assert_eq!(words(&file(json!([{ "id": "g", "title": { "fr": "A" }, "rows": [row("a")] }]))), BROKEN);
    }

    #[test]
    fn what_is_newer_is_refused_by_the_build_and_passed_over_here() {
        let mut new = row("b");
        new["colour"] = "red".into();
        let slider = json!({ "id": "s", "kind": "slider", "range": [1, 2] });
        for newer in [
            one(new),
            file(json!([group("g", vec![row("a"), slider.clone()])])),
            file(json!([{ "id": "g", "icon": "x", "rows": [row("a")] }])),
            br#"{"version":1,"groups":[],"extra":1}"#.to_vec(),
            // It names no command: a key like any other that is not known.
            br#"{"version":1,"groups":[],"command":"/app/bin/x"}"#.to_vec(),
        ] {
            assert_eq!(words(&newer), STRICT, "{}", String::from_utf8_lossy(&newer));
        }
        let read = parse(&file(json!([group("g", vec![row("a"), slider.clone()]), group("only", vec![{ let mut s = slider.clone(); s["id"] = "t".into(); s }])])), false).unwrap();
        assert_eq!(read, json!({ "version": 1, "groups": [group("g", vec![row("a")])] }), "a group with no row left goes");
        assert_eq!(words(&file(json!([group("g", vec![row("s"), slider])]))), BROKEN, "its id counts all the same");
    }

    #[test]
    fn versions_and_what_is_none() {
        for (text, word) in [("{\"version\":2,\"anything\":1}", "version"), ("{\"version\":0,\"groups\":[]}", "version"), ("{\"groups\":[]}", "broken"), ("{\"version\":\"1\",\"groups\":[]}", "broken"), ("[]", "broken"), ("{\"version\":1}", "broken"), ("{", "broken"), ("", "broken")] {
            assert_eq!(words(text.as_bytes()), (Some(word), Some(word)), "{text}");
        }
        assert_eq!(words(b"{\"version\":1,\"groups\":[]}\xff"), BROKEN);
        let deep = format!("{{\"version\":1,\"groups\":{}{}}}", "[".repeat(1000), "]".repeat(1000));
        assert_eq!(words(deep.as_bytes()), BROKEN);
    }

    #[test]
    fn the_build_stops_at_no_apps_and_at_a_page_with_nothing_on_it() {
        let dir = std::env::temp_dir().join(format!("rouge-apps-description-check-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        assert_eq!(check(&[]).len(), 1, "no build at all");
        // What a pattern that found nothing leaves.
        assert_eq!(check(&[dir.join("*/current/active")]).len(), 1);
        std::fs::write(dir.join("file"), "").unwrap();
        assert_eq!(check(&[dir.join("file")]).len(), 1);
        assert_eq!(check(std::slice::from_ref(&dir)), Vec::<String>::new(), "an app with no description");
        assert_eq!(words(&file(json!([]))), STRICT, "no group");
        assert_eq!(words(&file(json!([group("g", vec![])]))), STRICT, "no row");
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn the_size_is_looked_at_and_no_link_followed() {
        let dir = std::env::temp_dir().join(format!("rouge-apps-description-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let build = dir.join("build");
        let at = build.join(FILE);
        std::fs::create_dir_all(at.parent().unwrap()).unwrap();
        let word = || read(&build, false).map(|r| r.err().map(|e| e.word));
        assert_eq!(word(), None, "none");
        let sized = |n: u64| {
            let mut bytes = file(json!([]));
            bytes.resize(n as usize, b' ');
            std::fs::write(&at, bytes).unwrap();
        };
        sized(262_144);
        assert_eq!(word(), Some(None));
        sized(262_145);
        assert_eq!(word(), Some(Some("too_large")));
        assert_eq!(check(std::slice::from_ref(&build)).len(), 1);
        // A link to a good one, as the file and as a folder on the way.
        std::fs::write(dir.join("good"), file(json!([]))).unwrap();
        std::fs::remove_file(&at).unwrap();
        std::os::unix::fs::symlink(dir.join("good"), &at).unwrap();
        assert_eq!(word(), Some(Some("broken")));
        std::fs::remove_file(&at).unwrap();
        std::fs::remove_dir(at.parent().unwrap()).unwrap();
        std::fs::create_dir(dir.join("else")).unwrap();
        std::fs::write(dir.join("else/settings.json"), file(json!([]))).unwrap();
        std::os::unix::fs::symlink(dir.join("else"), at.parent().unwrap()).unwrap();
        assert_eq!(word(), Some(Some("broken")));
        std::fs::remove_file(at.parent().unwrap()).unwrap();
        std::fs::create_dir_all(&at).unwrap();
        assert_eq!(word(), Some(Some("broken")), "a folder");
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
