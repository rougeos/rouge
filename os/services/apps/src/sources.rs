//! The sources the image names, and whether the account still has them as
//! the image does. No other source is ever asked: the person may add one
//! with `flatpak`, but not through this service.

use crate::changed::KEYS_MAX;
use crate::flatpak::{KeyFile, Kind, Piece};
use crate::open::note;
use std::path::{Path, PathBuf};

/// Where the image describes them (rouge-flatpak-remotes reads the first
/// three).
#[derive(Clone, serde::Serialize, serde::Deserialize)]
pub struct Folders {
    /// Ours: `<name>.source`, `url=` and `title=` lines.
    pub ours: PathBuf,
    /// Others': `<name>.flatpakrepo`, as their makers publish it.
    pub others: PathBuf,
    /// Of others' that the image keeps, the keys: `<name>.gpg`.
    pub keys: PathBuf,
    /// The one to prefer first, and what is so of all that one gives.
    pub order: PathBuf,
    /// The apps that the image itself confirms, whatever their source says.
    /// Only the TEST image has this list, for the tests' own apps
    /// (os/files/product-absent).
    pub confirmed: PathBuf,
    /// What an app may have here at most, and what the person is asked about.
    pub ceiling: PathBuf,
}

impl Folders {
    pub fn of_image() -> Folders {
        Folders::of(Path::new("/usr/share/rouge/flatpak"))
    }

    pub fn of(all: &Path) -> Folders {
        let of = |name: &str| all.join(name);
        Folders { ours: of("sources"), others: of("remotes"), keys: of("keys"), order: of("order"), confirmed: of("confirmed"), ceiling: of("ceiling") }
    }

    /// Whether the person is asked about anything on this image. Else their
    /// answers count for nothing, as at a start.
    pub fn asks(&self) -> bool {
        !self.asked().is_empty()
    }

    /// The words that the person is asked about on this image. A ceiling that
    /// cannot be read asks nothing and gives nothing.
    pub fn asked(&self) -> Vec<String> {
        let text = std::fs::read_to_string(&self.ceiling).unwrap_or_default();
        text.lines().filter_map(|line| line.strip_prefix("ask ")).map(|word| word.trim().into()).collect()
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Source {
    pub name: String,
    pub title: String,
    pub is_ours: bool,
    /// Its apps count as confirmed, all of them (D443).
    pub is_confirmed: bool,
    /// It gives apps and the parts of its own, and nothing that apps share.
    pub is_apps_only: bool,
    /// Set for one that is the image's in every account: ours, and those of
    /// others' whose keys the image has as a file.
    pub kept: Option<Kept>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Kept {
    /// The address the account must have.
    pub url: String,
    /// The collection that the account must have for it, or none.
    pub collection: Option<String>,
    /// The file that the account's own key file must equal. None, for one of
    /// ours: it must have none, and the keys are the image's folder (D406).
    pub keys: Option<PathBuf>,
}

impl Kept {
    /// Whether these are the keys of the account's file, `own`: None for no
    /// file.
    pub fn has(&self, own: Option<&[u8]>) -> bool {
        match (&self.keys, own) {
            (None, None) => true,
            (Some(file), Some(own)) => std::fs::read(file).is_ok_and(|keys| keys == own),
            _ => false,
        }
    }
}

impl Source {
    /// Whether this may come from it at all. `own`: the ids of its apps that
    /// are here or come along. What is below one of those is that app's part.
    pub fn may_give<'a>(&self, piece: &Piece, own: impl IntoIterator<Item = &'a str>) -> bool {
        !self.is_apps_only || piece.kind == Kind::App || own.into_iter().any(|app| piece.id.strip_prefix(app).is_some_and(|rest| rest.starts_with('.')))
    }
}

/// The value of `key` in the lines of a file: `key=value`.
fn value<'a>(text: &'a str, key: &str) -> Option<&'a str> {
    text.lines().find_map(|l| l.strip_prefix(key)?.strip_prefix('=')).map(str::trim).filter(|v| !v.is_empty())
}

const ORDER_HEADER: &str = "rouge-sources 1";

/// What the order may say of a source.
const WORDS: [&str; 2] = ["confirmed", "apps-only"];

/// The image's order: each source's name, and the words after it. The error is
/// what is wrong with it.
fn order(file: &Path) -> Result<Vec<(String, Vec<String>)>, String> {
    let text = std::fs::read_to_string(file).map_err(|e| e.to_string())?;
    let mut lines = text.lines();
    if lines.next() != Some(ORDER_HEADER) {
        return Err("its first line is another".into());
    }
    let mut order: Vec<(String, Vec<String>)> = Vec::new();
    for line in lines.filter(|l| !l.is_empty() && !l.starts_with('#')) {
        let mut words = line.split(' ');
        let name = words.next().unwrap_or_default();
        let words: Vec<String> = words.map(String::from).collect();
        if !crate::wire::is_source_name(name) || !words.iter().all(|w| WORDS.contains(&w.as_str())) || order.iter().any(|(n, _)| n == name) {
            return Err(format!("the line {line:?}"));
        }
        order.push((name.into(), words));
    }
    Ok(order)
}

/// The files of a folder with this ending: each one's name before it, and its
/// text. One that cannot be read is left out, with a line in the journal.
fn described(dir: &Path, ending: &str) -> Vec<(String, String)> {
    let because = |of: &Path, e: std::io::Error| rouge_peer::log!("rouge-apps: the image's sources in {} are left out: {e}", of.display());
    let files = std::fs::read_dir(dir).map_err(|e| because(dir, e)).into_iter().flatten();
    files
        .filter_map(|f| {
            let f = f.map_err(|e| because(dir, e)).ok()?;
            let name = f.file_name().into_string().ok()?.strip_suffix(ending)?.to_string();
            if !crate::wire::is_source_name(&name) {
                return None;
            }
            Some((name, std::fs::read_to_string(f.path()).map_err(|e| because(&f.path(), e)).ok()?))
        })
        .collect()
}

/// Every source the image names, the one to prefer first (D459): in the
/// image's order, then those it does not order, ours first, each by name. A
/// file that does not describe one is left out, with a line in the journal.
/// With a fault in the order there is none but ours: what it says of the others
/// is not known, and what a source may give hangs on that. One whose keys the
/// image has withdrawn, all of them, is no source of the image's any more.
pub fn of_image(folders: &Folders) -> Vec<Source> {
    let order = order(&folders.order).inspect_err(|why| rouge_peer::log!("rouge-apps: only our own sources are used: the order of the image's sources cannot be read: {why}"));
    let is = |name: &str, word: &str| order.iter().flatten().any(|(n, words)| n == name && words.iter().any(|w| w == word));
    let mut sources = Vec::new();
    for (name, text) in described(&folders.ours, ".source") {
        match (value(&text, "title"), value(&text, "url")) {
            (Some(title), Some(url)) => sources.push(Source { title: title.into(), is_ours: true, is_confirmed: false, is_apps_only: false, kept: Some(Kept { url: url.into(), collection: None, keys: None }), name }),
            _ => rouge_peer::log!("rouge-apps: the image's source {name} has no title or no address"),
        }
    }
    let others = if order.is_ok() { described(&folders.others, ".flatpakrepo") } else { Vec::new() };
    for (name, text) in others {
        if sources.iter().any(|s| s.name == name) {
            continue;
        }
        let keys = folders.keys.join(format!("{name}.gpg"));
        let kept = match (std::fs::metadata(&keys).map(|m| m.len()), value(&text, "Url")) {
            (Err(e), _) if e.kind() == std::io::ErrorKind::NotFound && !keys.is_symlink() => None,
            (Err(e), _) => {
                rouge_peer::log!("rouge-apps: the image's source {name} is left out: its keys: {e}");
                continue;
            }
            (Ok(0), _) => continue,
            (Ok(_), Some(url)) => Some(Kept { url: url.into(), collection: value(&text, "CollectionID").map(Into::into), keys: Some(keys) }),
            (Ok(_), None) => {
                rouge_peer::log!("rouge-apps: the image's source {name} has no address");
                continue;
            }
        };
        sources.push(Source { title: value(&text, "Title").unwrap_or(&name).into(), is_ours: false, is_confirmed: is(&name, "confirmed"), is_apps_only: is(&name, "apps-only"), kept, name });
    }
    sources.sort_by_cached_key(|s| (order.iter().flatten().position(|(n, _)| *n == s.name).unwrap_or(usize::MAX), !s.is_ours, s.name.clone()));
    sources
}

/// Whether the image itself confirms an app of a source: a line `SOURCE ID` or
/// `SOURCE PREFIX.*` of its list. The source need not be one of the image's.
pub fn is_confirmed(folders: &Folders, source: &str, id: &str) -> bool {
    let list = std::fs::read_to_string(&folders.confirmed).unwrap_or_default();
    list.lines().filter_map(|l| l.split_once(' ')).any(|(name, app)| {
        name == source && app.strip_suffix('*').map_or(app == id, |prefix| prefix.ends_with('.') && id.starts_with(prefix))
    })
}

/// Whether the account's own copy of a source is still checked: every list
/// and every commit against a key. For one that the image keeps, also that it
/// is at the image's address, which its own list cannot change, is bound to the
/// image's collection or to none, and trusts the
/// image's keys for it and no other (D406, T1600). The account's configuration
/// is a file of the person's: a program of theirs may have changed it since the
/// sign-in put it right, and a new image's keys are there only once it did. The
/// answer is why not.
pub fn check(source: &Source, installation: &Path) -> Result<(), String> {
    let repo = installation.join("repo");
    let config = std::fs::read(repo.join("config")).map_err(|e| format!("the account's configuration: {e}"))?;
    // By GLib's own reader, as the library has it: another could see a line
    // of one source's as another's.
    let config = KeyFile::read(&config).map_err(|e| format!("the account's configuration: {}", e.to_string().escape_debug()))?;
    let group = format!("remote \"{}\"", source.name);
    let has = |key: &str| config.value(&group, key).ok();
    for key in ["gpg-verify", "gpg-verify-summary"] {
        if has(key).as_deref() != Some("true") {
            return Err(format!("{key} is not on"));
        }
    }
    if let Some(kept) = &source.kept {
        if has("url").as_ref() != Some(&kept.url) {
            return Err("it is not at the image's address".into());
        }
        if has("url-is-set").as_deref() != Some("true") {
            return Err("its own list can give it another address".into());
        }
        // Empty is none, as Flatpak reads it.
        if has("collection-id").filter(|c| !c.is_empty()) != kept.collection {
            return Err("its collection is not the image's".into());
        }
        let own = note(&repo.join(format!("{}.trustedkeys.gpg", source.name)), KEYS_MAX)?;
        if has("gpgkeypath").is_some() || !kept.has(own.as_deref()) {
            return Err("its keys are not the image's".into());
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn folder(tag: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("rouge-apps-sources-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    #[test]
    fn the_images_sources_are_read() {
        let d = folder("image");
        let folders = Folders::of(&d);
        let order = |lines: &str| std::fs::write(&folders.order, format!("rouge-sources 1\n{lines}")).unwrap();
        assert_eq!(of_image(&folders), [], "nothing at all");
        order("");
        assert_eq!(of_image(&folders), [], "no folders");
        std::fs::create_dir(&folders.ours).unwrap();
        std::fs::create_dir(&folders.others).unwrap();
        let write = |p: &Path, name: &str, text: &str| std::fs::write(p.join(name), text).unwrap();
        write(&folders.ours, "b.source", "url=https://b.example/\ntitle=B\n");
        write(&folders.ours, "half.source", "url=https://b.example/\n");
        write(&folders.ours, "README", "url=x\ntitle=y\n");
        write(&folders.ours, "-x.source", "url=x\ntitle=y\n");
        write(&folders.others, "flathub.flatpakrepo", "[Flatpak Repo]\nTitle=Flathub\nTitle[fr]=Autre\nUrl=https://f.example/\n");
        write(&folders.others, "b.flatpakrepo", "[Flatpak Repo]\nTitle=Not ours\n");
        write(&folders.others, "flatport.flatpakrepo", "[Flatpak Repo]\nTitle=Flatport\nUrl=https://p.example/\n");
        let source = |name: &str, title: &str| Source { name: name.into(), title: title.into(), is_ours: false, is_confirmed: false, is_apps_only: false, kept: None };
        let b = Source { is_ours: true, kept: Some(Kept { url: "https://b.example/".into(), collection: None, keys: None }), ..source("b", "B") };
        let (flathub, flatport) = (source("flathub", "Flathub"), source("flatport", "Flatport"));
        assert_eq!(of_image(&folders), [b.clone(), flathub.clone(), flatport.clone()], "none in the order: ours first, then by name");
        // With a fault in it nothing is known of the others: no word is passed
        // over, and nothing is taken for the same source with less said of it.
        let good = "rouge-sources 1\nflatport confirmed apps-only\n";
        for fault in [
            "", "flatport\n", "rouge-sources 2\nflatport confirmed\n", "rouge-sources 1 \nflatport\n", &format!("\n{good}"),
            &format!("{good}flathub apps-onl\n"), &format!("{good}flathub Confirmed\n"), &format!("{good}flathub  confirmed\n"), &format!("{good}flathub \n"),
            &format!("{good} flathub\n"), &format!("{good}flathub\tconfirmed\n"), &format!("{good}flatport\n"), &format!("{good}-x\n"),
        ] {
            std::fs::write(&folders.order, fault).unwrap();
            assert_eq!(of_image(&folders), [b.clone()], "{fault:?}");
        }
        std::fs::write(&folders.order, b"rouge-sources 1\n# \xff\n").unwrap();
        assert_eq!(of_image(&folders), [b.clone()], "no text");
        std::fs::remove_file(&folders.order).unwrap();
        assert_eq!(of_image(&folders), [b.clone()], "no order");
        // One that the image keeps has its keys in a file.
        std::fs::create_dir(&folders.keys).unwrap();
        write(&folders.keys, "flatport.gpg", "keys");
        write(&folders.keys, "gone.gpg", "keys");
        order("# x\n\nrouge\nflatport confirmed apps-only\nflathub\n");
        let kept = Some(Kept { url: "https://p.example/".into(), collection: None, keys: Some(folders.keys.join("flatport.gpg")) });
        let flatport = Source { is_confirmed: true, is_apps_only: true, kept, ..flatport };
        write(&folders.others, "flatport.flatpakrepo", "[Flatpak Repo]\nTitle=Flatport\nUrl=https://p.example/\nCollectionID=org.example.P\n");
        assert_eq!(of_image(&folders).iter().find(|s| s.name == "flatport").and_then(|s| s.kept.as_ref()?.collection.as_deref()), Some("org.example.P"));
        write(&folders.others, "flatport.flatpakrepo", "[Flatpak Repo]\nTitle=Flatport\nUrl=https://p.example/\n");
        assert_eq!(of_image(&folders), [flatport.clone(), flathub.clone(), b.clone()], "one that is not in the order comes after");
        order("b confirmed apps-only\nflatport apps-only confirmed\nflathub\n");
        assert_eq!(of_image(&folders), [b.clone(), flatport.clone(), flathub.clone()], "ours needs no word");
        // All its keys withdrawn: the image has it no longer. Nor one of which
        // it cannot be told whose keys it has.
        write(&folders.keys, "flatport.gpg", "");
        assert_eq!(of_image(&folders), [b.clone(), flathub.clone()]);
        std::fs::remove_file(folders.keys.join("flatport.gpg")).unwrap();
        std::os::unix::fs::symlink("nowhere", folders.keys.join("flatport.gpg")).unwrap();
        assert_eq!(of_image(&folders), [b.clone(), flathub.clone()], "a link that leads nowhere");
        std::fs::remove_file(folders.keys.join("flatport.gpg")).unwrap();
        assert_eq!(of_image(&folders)[1], Source { kept: None, ..flatport.clone() }, "no such file");
        write(&folders.keys, "flatport.gpg", "keys");
        std::fs::create_dir(folders.others.join("folder.flatpakrepo")).unwrap();
        assert_eq!(of_image(&folders), [b, flatport, flathub.clone()], "one that cannot be read keeps no other away");
        write(&folders.others, "flatport.flatpakrepo", "[Flatpak Repo]\nTitle=Flatport\n");
        assert_eq!(of_image(&folders).last(), Some(&flathub));
        assert_eq!(of_image(&folders).len(), 2, "keys and no address");
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn one_that_gives_apps_only_gives_no_other_apps_parts() {
        let source = |is_apps_only| Source { name: "a".into(), title: "A".into(), is_ours: false, is_confirmed: false, is_apps_only, kept: None };
        for (piece, is) in [
            ("app/x.y.One/m/stable", true),
            ("app/x.y.Two/m/stable", true),
            ("runtime/x.y.One.Locale/m/stable", true),
            ("runtime/x.y.One/m/stable", false),
            ("runtime/x.y.OneMore.Locale/m/stable", false),
            ("runtime/x.y.Platform/m/1", false),
            ("runtime/x.y.Platform.Extra/m/1", false),
        ] {
            let read = Piece::read(piece).unwrap();
            assert_eq!((source(true).may_give(&read, ["w.z.App", "x.y.One"]), source(false).may_give(&read, [])), (is, true), "{piece}");
        }
    }

    #[test]
    fn the_apps_that_the_image_confirms() {
        let d = folder("confirmed");
        let folders = Folders::of(&d);
        assert!(!is_confirmed(&folders, "a", "x.y.One"), "no list");
        std::fs::write(&folders.confirmed, "# a comment\na x.y.One\na x.z.*\nb *\nb x.*y\na\n").unwrap();
        for (source, id, is) in [
            ("a", "x.y.One", true),
            ("a", "x.y.One.More", false),
            ("a", "x.z.One", true),
            ("a", "x.z", false),
            ("a", "x.zz.One", false),
            ("b", "x.y.One", false),
            ("#", "a", false),
        ] {
            assert_eq!(is_confirmed(&folders, source, id), is, "{source} {id}");
        }
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn a_source_that_is_not_checked_is_known() {
        let d = folder("check");
        std::fs::create_dir(d.join("repo")).unwrap();
        let of = |name: &str, kept| Source { name: name.into(), title: "T".into(), is_ours: false, is_confirmed: false, is_apps_only: false, kept };
        let theirs = of("flathub", None);
        let ours = of("ours", Some(Kept { url: "https://o.example/".into(), collection: None, keys: None }));
        assert!(check(&ours, &d).is_err(), "no configuration");
        let good = "[core]\nmode=bare-user-only\n\n[remote \"flathub\"]\nurl=https://f.example/\ngpg-verify=true\ngpg-verify-summary=true\n\n\
                    [remote \"ours\"]\nurl=https://o.example/\nurl-is-set=true\ngpg-verify=true\ngpg-verify-summary=true\n";
        let with = |config: &str| {
            std::fs::write(d.join("repo/config"), config).unwrap();
            (check(&theirs, &d).is_ok(), check(&ours, &d).is_ok())
        };
        assert_eq!(with(good), (true, true));
        assert_eq!(with(&good.replacen("gpg-verify=true", "gpg-verify=false", 1)), (false, true));
        assert_eq!(with(&good.replacen("gpg-verify-summary=true\n", "", 1)), (false, true));
        assert_eq!(with(&good.replace("https://o.example/", "https://x.example/")), (true, false));
        for change in ["url-is-set=false\n", "url-is-set=\n", "gpgkeypath=/tmp/x\n", "gpgkeypath=\n"] {
            assert_eq!(with(&format!("{good}{change}")), (true, false), "{change}");
        }
        assert_eq!(with(&good.replace("url-is-set=true\n", "")), (true, false));
        // Said twice: the last counts, wherever it stands.
        assert_eq!(with(&format!("{good}gpg-verify=false\n")), (true, false));
        assert_eq!(with(&format!("{good}\n[remote \"flathub\"]\ngpg-verify=false\n")), (false, true));
        // A group's name may have a space before it: GLib, and so the
        // library, reads it as that group.
        assert_eq!(with(&format!("{good} [remote \"flathub\"]\ngpg-verify=false\n")), (false, true));
        assert_eq!(with(&format!("{good}\t[remote \"flathub\"]\ngpg-verify-summary=false\n")), (false, true));
        // What the library cannot read is not checked.
        assert_eq!(with(&format!("{good}nonsense\n")), (false, false));
        assert_eq!(with(good), (true, true));
        std::fs::write(d.join("repo/ours.trustedkeys.gpg"), "").unwrap();
        assert_eq!(with(good), (true, false));

        // One of others' that the image keeps: its keys are the image's, whole.
        let (image, own) = (d.join("keys"), d.join("repo/ours.trustedkeys.gpg"));
        let kept = of("ours", Some(Kept { url: "https://o.example/".into(), collection: None, keys: Some(image.clone()) }));
        let is_checked = || check(&kept, &d).is_ok();
        assert!(!is_checked(), "no file in the image");
        std::fs::write(&image, "two keys").unwrap();
        for (keys, is) in [("two keys", true), ("two keys and one", false), ("two", false), ("", false)] {
            std::fs::write(&own, keys).unwrap();
            assert_eq!(is_checked(), is, "{keys}");
        }
        std::fs::write(&own, "two keys").unwrap();
        with(&format!("{good}gpgkeypath=/tmp/x\n"));
        assert!(!is_checked());
        with(&good.replace("https://o.example/", "https://x.example/"));
        assert!(!is_checked());
        with(good);
        assert!(is_checked());
        // Its collection is the image's: that one and no other, and none where
        // the image names none.
        let bound = of("ours", Some(Kept { url: "https://o.example/".into(), collection: Some("org.example.O".into()), keys: Some(image.clone()) }));
        for (line, is_bound, is_unbound) in [
            ("", false, true), ("collection-id=\n", false, true),
            ("collection-id=org.example.O\n", true, false), ("collection-id=org.example.Other\n", false, false),
        ] {
            with(&format!("{good}{line}"));
            assert_eq!((check(&bound, &d).is_ok(), check(&kept, &d).is_ok()), (is_bound, is_unbound), "{line:?}");
        }
        with(good);
        std::fs::remove_file(&own).unwrap();
        assert!(!is_checked(), "no file: ostree would take our keys for it");
        std::os::unix::fs::symlink(&image, &own).unwrap();
        assert!(!is_checked(), "a link can lead elsewhere the next moment");
        std::fs::remove_file(&own).unwrap();
        std::os::unix::fs::symlink("nowhere", &own).unwrap();
        assert_eq!((is_checked(), check(&ours, &d).is_ok()), (false, false), "nor one that leads nowhere");
        let _ = std::fs::remove_dir_all(&d);
    }
}
