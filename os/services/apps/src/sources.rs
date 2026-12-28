//! The sources the image names, and whether the account still has them as
//! the image does. No other source is ever asked: the person may add one
//! with `flatpak`, but not through this service.

use crate::flatpak::KeyFile;
use std::path::{Path, PathBuf};

/// Where the image describes them (rouge-flatpak-remotes reads the same).
#[derive(Clone, serde::Serialize, serde::Deserialize)]
pub struct Folders {
    /// Ours: `<name>.source`, `url=` and `title=` lines.
    pub ours: PathBuf,
    /// Others': `<name>.flatpakrepo`, as their makers publish it.
    pub others: PathBuf,
    /// The apps that the image itself confirms, whatever their source says.
    /// Only the TEST image has this list, for the tests' own apps
    /// (os/files/product-absent).
    pub confirmed: PathBuf,
    /// What an app may have here at most, and what the person is asked about.
    pub ceiling: PathBuf,
}

impl Folders {
    pub fn of_image() -> Folders {
        Folders { ours: "/usr/share/rouge/flatpak/sources".into(), others: "/usr/share/rouge/flatpak/remotes".into(), confirmed: "/usr/share/rouge/flatpak/confirmed".into(), ceiling: "/usr/share/rouge/flatpak/ceiling".into() }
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
    /// Set for one of ours: the address the account must have.
    pub our_url: Option<String>,
}

/// The value of `key` in the lines of a file: `key=value`.
fn value<'a>(text: &'a str, key: &str) -> Option<&'a str> {
    text.lines().find_map(|l| l.strip_prefix(key)?.strip_prefix('=')).map(str::trim).filter(|v| !v.is_empty())
}

/// Every source the image names, ours first, each by name. A file that does
/// not describe one is left out, with a line in the journal.
pub fn of_image(folders: &Folders) -> Vec<Source> {
    let read = |dir: &Path, ending: &str| -> Vec<(String, String)> {
        let files = std::fs::read_dir(dir).into_iter().flatten().flatten();
        let mut found: Vec<(String, String)> = files
            .filter_map(|f| {
                let name = f.file_name().into_string().ok()?.strip_suffix(ending)?.to_string();
                if !crate::wire::is_source_name(&name) {
                    return None;
                }
                Some((name, std::fs::read_to_string(f.path()).ok()?))
            })
            .collect();
        found.sort();
        found
    };
    let mut sources = Vec::new();
    for (name, text) in read(&folders.ours, ".source") {
        match (value(&text, "title"), value(&text, "url")) {
            (Some(title), Some(url)) => sources.push(Source { title: title.into(), our_url: Some(url.into()), name }),
            _ => rouge_peer::log!("rouge-apps: the image's source {name} has no title or no address"),
        }
    }
    for (name, text) in read(&folders.others, ".flatpakrepo") {
        if !sources.iter().any(|s| s.name == name) {
            sources.push(Source { title: value(&text, "Title").unwrap_or(&name).into(), our_url: None, name });
        }
    }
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
/// and every commit against a key. For one of ours, also that it is at the
/// image's address, and trusts no key but the image's (D406). The account's
/// configuration is a file of the person's: a program of theirs may have
/// changed it since the sign-in put it right. The answer is why not.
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
    if let Some(url) = &source.our_url {
        if has("url").as_ref() != Some(url) {
            return Err("it is not at the image's address".into());
        }
        if has("gpgkeypath").is_some() || repo.join(format!("{}.trustedkeys.gpg", source.name)).exists() {
            return Err("it has a key of the account's own".into());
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
        let folders = Folders { ours: d.join("ours"), others: d.join("others"), confirmed: d.join("confirmed"), ceiling: d.join("ceiling") };
        assert_eq!(of_image(&folders), [], "no folder at all");
        std::fs::create_dir(&folders.ours).unwrap();
        std::fs::create_dir(&folders.others).unwrap();
        let write = |p: &Path, name: &str, text: &str| std::fs::write(p.join(name), text).unwrap();
        write(&folders.ours, "b.source", "url=https://b.example/\ntitle=B\n");
        write(&folders.ours, "half.source", "url=https://b.example/\n");
        write(&folders.ours, "README", "url=x\ntitle=y\n");
        write(&folders.ours, "-x.source", "url=x\ntitle=y\n");
        write(&folders.others, "flathub.flatpakrepo", "[Flatpak Repo]\nTitle=Flathub\nTitle[fr]=Autre\nUrl=https://f.example/\n");
        write(&folders.others, "b.flatpakrepo", "[Flatpak Repo]\nTitle=Not ours\n");
        assert_eq!(
            of_image(&folders),
            [
                Source { name: "b".into(), title: "B".into(), our_url: Some("https://b.example/".into()) },
                Source { name: "flathub".into(), title: "Flathub".into(), our_url: None },
            ]
        );
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn the_apps_that_the_image_confirms() {
        let d = folder("confirmed");
        let folders = Folders { ours: d.join("ours"), others: d.join("others"), confirmed: d.join("confirmed"), ceiling: d.join("ceiling") };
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
        let theirs = Source { name: "flathub".into(), title: "F".into(), our_url: None };
        let ours = Source { name: "ours".into(), title: "O".into(), our_url: Some("https://o.example/".into()) };
        assert!(check(&ours, &d).is_err(), "no configuration");
        let good = "[core]\nmode=bare-user-only\n\n[remote \"flathub\"]\nurl=https://f.example/\ngpg-verify=true\ngpg-verify-summary=true\n\n\
                    [remote \"ours\"]\nurl=https://o.example/\ngpg-verify=true\ngpg-verify-summary=true\n";
        let with = |config: &str| {
            std::fs::write(d.join("repo/config"), config).unwrap();
            (check(&theirs, &d).is_ok(), check(&ours, &d).is_ok())
        };
        assert_eq!(with(good), (true, true));
        assert_eq!(with(&good.replacen("gpg-verify=true", "gpg-verify=false", 1)), (false, true));
        assert_eq!(with(&good.replacen("gpg-verify-summary=true\n", "", 1)), (false, true));
        assert_eq!(with(&good.replace("https://o.example/", "https://x.example/")), (true, false));
        assert_eq!(with(&format!("{good}gpgkeypath=/tmp/x\n")), (true, false));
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
        let _ = std::fs::remove_dir_all(&d);
    }
}
