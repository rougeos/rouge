//! The apps for a kind of file, with no file at hand: what Settings' Default Apps shows
//! (docs/proposals/default-apps.md, "Settings"). The reading and the choice are those for a file
//! ([`super::candidates`]), so the two always say the same. Nothing is written, opened or started.
//!
//! **A kind that is asked for is not trusted:** it may come from a link. It is only looked for among the
//! kinds a file here can have, and what is answered is the system's own name for it, never the text.

use std::collections::BTreeSet;

use super::*;
use crate::app_kinds;

/// A link to a page, and one to write a mail: how an entry declares each. A browser declares http beside https,
/// and the two are one choice, so http is no kind here.
pub(super) const WEB: &str = "x-scheme-handler/https";
const MAIL: &str = "x-scheme-handler/mailto";

/// What a kind is of. The order is that of the list.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Group {
    Web,
    Mail,
    /// Folders are among them.
    File,
}

impl Group {
    fn of(kind: &str) -> Group {
        match kind {
            WEB => Group::Web,
            MAIL => Group::Mail,
            _ => Group::File,
        }
    }
}

/// A kind, what it can be shown as, and its apps.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KindApps {
    pub group: Group,
    /// In the session's language where the database has it, cleaned, with the language it is in. None for a
    /// link, and where the database has none.
    pub name: Option<entries::Text>,
    /// The endings of its files' names, without the dot, in the database's order.
    pub extensions: Vec<String>,
    pub found: Candidates,
}

/// Why nothing can be said of any kind.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Unavailable {
    /// This process runs in a sandbox: what it could read is not the system's.
    Sandboxed,
    /// The system's disk did not answer in time.
    TimedOut,
}

/// The apps for `kind`, by any of its names. None: no file or link here is of that kind.
pub fn for_kind(kind: &str, places: &Places, disks: &Disks) -> Result<Option<KindApps>, Unavailable> {
    Ok(read(Some(kind), places, disks)?.pop())
}

/// Every kind that an app opens or that the person chose an app for, one that is gone included. Links are always
/// there, first.
pub fn openable(places: &Places, disks: &Disks) -> Result<Vec<KindApps>, Unavailable> {
    read(None, places, disks)
}

/// The kind that was `asked` for, or the list.
fn read(asked: Option<&str>, places: &Places, disks: &Disks) -> Result<Vec<KindApps>, Unavailable> {
    if places.is_sandboxed {
        return Err(Unavailable::Sandboxed);
    }
    let deadline = Instant::now() + LOOK_WITHIN;
    let places = Arc::new(places.clone());
    let look = {
        let (asked, places) = (asked.map(str::to_string), Arc::clone(&places));
        move || {
            let kinds = Kinds::read(&places);
            let asked = asked.map(|asked| entries::one_kind(&asked).map(|kind| kinds.mime.canonical(&kind)));
            // The list has the kinds that apps define; one kind does when the system does not have it.
            let is_apps = asked.as_ref().is_none_or(|kind| kind.as_ref().is_some_and(|kind| app_kinds::may_be_an_apps(&kinds.mime, kind)));
            let mut known = kinds.known(is_apps);
            if let Some(asked) = &asked {
                known.retain(|kind| Some(&kind.name) == asked.as_ref());
            }
            let entries = Apps::entries(&known, None, &places);
            let (saved, image) = (Defaults::read(&places.saved), Defaults::read(&places.image));
            let is_shown = |kind: &Kind| Group::of(&kind.name) != Group::File || !saved.for_kind(&kind.name).is_empty() || entries.iter().any(|e| kind.is_declared_by(e));
            known.retain(|kind| asked.is_some() || is_shown(kind));
            let mut endings = kinds.mime.endings();
            let described = known.into_iter().map(|kind| {
                let (name, extensions) = match kinds.apps.get().and_then(|apps| Some((apps, apps.extensions(&kind.name)?))) {
                    Some((apps, extensions)) => (apps.name(&kind.name, &places.locale), extensions.to_vec()),
                    None => (entries::read_comment(&places.mime.join(kinds.mime.file_of(&kind.name)), &places.locale), endings.remove(&kind.name).unwrap_or_default()),
                };
                (kind, name, extensions)
            });
            (described.collect::<Vec<_>>(), entries, saved, image)
        }
    };
    let (described, entries, saved, image) = disks.system.run("kit-open-look", LOOK_WITHIN, look).map_err(|_| Unavailable::TimedOut)?;
    let within = deadline.saturating_duration_since(Instant::now()).max(APPS_WITHIN);
    let apps = Apps { installed: Apps::find(entries, &places, &disks.programs, within), saved, image };
    let rows = described.into_iter().map(|(kind, name, extensions)| KindApps { group: Group::of(&kind.name), name, extensions, found: apps.answer(&[kind]) });
    // An app whose program is gone opens nothing.
    let mut rows: Vec<KindApps> = rows.filter(|row| asked.is_some() || row.group != Group::File || !row.found.apps.is_empty() || !apps.saved.for_kind(&row.found.kind).is_empty()).collect();
    rows.sort_by(|a, b| (a.group, &a.found.kind).cmp(&(b.group, &b.found.kind)));
    Ok(rows)
}

impl Kinds {
    /// The kinds that a file can have here, by its name or as a folder, and those of the links. With
    /// `is_apps`, those that apps define too, which asks for them.
    fn known(&self, is_apps: bool) -> Vec<Kind> {
        let others = [opens::ANY_FILE, opens::FOLDER, WEB, MAIL].map(str::to_string);
        let apps = is_apps.then(|| self.apps()).into_iter().flat_map(|apps| apps.kinds().map(str::to_string));
        let names: BTreeSet<String> = self.mime.kinds().chain(others).chain(apps).collect();
        names.into_iter().map(|name| self.kind(name)).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::super::tests::World;
    use super::*;

    fn all(w: &World) -> Vec<KindApps> {
        openable(&w.places(), &Disks::default()).unwrap()
    }

    fn one(w: &World, kind: &str) -> Option<KindApps> {
        for_kind(kind, &w.places(), &Disks::default()).unwrap()
    }

    fn kinds(rows: &[KindApps]) -> Vec<&str> {
        rows.iter().map(|row| row.found.kind.as_str()).collect()
    }

    /// Apps of every sort, each in the kinds it declares.
    fn world(name: &str) -> World {
        let w = World::new(name);
        w.put("image/rouge/default-apps/text-kinds.list", "text/x-python\n");
        w.app("image", "org.image", "image/png;text/plain;inode/directory;");
        w.app("flatpak", "org.view", "image/png;a/one;application/x-nothing-here;");
        w.app("home", "org.edit", "text/plain;a/two;application/octet-stream;");
        w.app("flatpak", "org.browser", "x-scheme-handler/http;x-scheme-handler/https;x-scheme-handler/rouge-settings;");
        w.entry("flatpak", "org.gone", "Type=Application\nName=org.gone\nExec=not-there %f\nMimeType=application/x-desktop;\n");
        w
    }

    #[test]
    fn a_kind_has_the_apps_that_a_file_of_it_has() {
        let files = [("image/png", "a.png"), ("text/plain", "a.txt"), ("text/x-python", "a.py"), ("application/x-desktop", "a.desktop"), ("application/octet-stream", "a.unknown"), ("inode/directory", "folder")];
        let w = world("kinds-same");
        for (_, file) in &files[..5] {
            w.put(&format!("files/{file}"), "");
        }
        std::fs::create_dir(w.0.join("files/folder")).unwrap();
        let same = |what: &str| {
            let rows = all(&w);
            let mut whys = Vec::new();
            for (kind, file) in files {
                let of_file = for_file(&w, file);
                let row = one(&w, kind).unwrap_or_else(|| panic!("{what}: {kind}"));
                assert_eq!(row.found, of_file, "{what}");
                match rows.iter().find(|r| r.found.kind == kind) {
                    Some(listed) => assert_eq!(*listed, row, "{what}"),
                    None => assert!(of_file.apps.is_empty(), "{what}: {kind} is not listed"),
                }
                whys.push(row.found.default);
            }
            whys
        };
        use DefaultFrom::*;
        let is = |id: &str, from| Ok((id.to_string(), from));
        let none = Err(Reason::NoDefault);
        assert_eq!(same("nobody chose"), [none.clone(), none.clone(), none.clone(), none.clone(), is("org.edit", OnlyApp), is("org.image", OnlyApp)]);
        w.put("image/applications/mimeapps.list", "[Default Applications]\nimage/png=org.image.desktop\ntext/x-python=rouge-not-opened.desktop\n");
        assert_eq!(same("the image")[..3], [is("org.image", System), none.clone(), none.clone()]);
        w.put("config/mimeapps.list", "[Default Applications]\nimage/png=org.view.desktop\ntext/plain=org.removed.desktop\ntext/x-python=org.edit.desktop\n");
        assert_eq!(same("the person")[..3], [is("org.view", Person), Err(Reason::SavedAppUnavailable), is("org.edit", Person)]);
        w.remove("config/mimeapps.list");
        std::fs::create_dir(w.0.join("config/mimeapps.list")).unwrap();
        assert!(same("unread").iter().all(|why| *why == Err(Reason::ChoicesUnreadable)));
    }

    fn for_file(w: &World, file: &str) -> Candidates {
        candidates(&[w.0.join("files").join(file)], &w.places(), &Disks::default()).remove(0).unwrap()
    }

    #[test]
    fn the_list_has_what_an_app_opens_and_what_the_person_chose() {
        let w = world("kinds-list");
        let opened = ["x-scheme-handler/https", "x-scheme-handler/mailto", "a/one", "a/two", "application/octet-stream", "image/png", "inode/directory", "text/plain", "text/x-python"];
        // Not the kind of the app whose program is gone, nor one that no file here has.
        assert_eq!(kinds(&all(&w)), opened);
        assert!(all(&w)[1].found.apps.is_empty());
        // The app that the person chose for it is gone: it stays, to be repaired.
        w.saved("application/x-desktop", "org.gone");
        for what in ["its program", "its entry"] {
            let rows = all(&w);
            let row = rows.iter().find(|row| row.found.kind == "application/x-desktop").expect(what);
            assert_eq!((rows.len(), &row.found.apps, &row.found.default), (opened.len() + 1, &vec![], &Err(Reason::SavedAppUnavailable)), "{what}");
            _ = std::fs::remove_file(w.0.join("flatpak/applications/org.gone.desktop"));
        }
    }

    #[test]
    fn a_link_is_told_apart_and_settings_own_is_no_kind() {
        let w = world("kinds-links");
        w.app("home", "org.mail", "x-scheme-handler/mailto;");
        let (web, mail) = (one(&w, WEB).unwrap(), one(&w, MAIL).unwrap());
        assert_eq!((web.group, web.name, web.extensions, web.found.default), (Group::Web, None, vec![], Ok(("org.browser".into(), DefaultFrom::OnlyApp))));
        assert_eq!((mail.group, mail.found.default), (Group::Mail, Ok(("org.mail".into(), DefaultFrom::OnlyApp))));
        assert_eq!(all(&w).iter().map(|row| row.group).filter(|group| *group != Group::File).collect::<Vec<_>>(), [Group::Web, Group::Mail]);
    }

    #[test]
    fn a_kind_goes_by_any_of_its_names_and_text_that_is_none_by_nothing() {
        let w = world("kinds-names");
        for name in ["image/png", "image/x-png", "IMAGE/PNG"] {
            assert_eq!(one(&w, name).unwrap().found.kind, "image/png", "{name}");
        }
        // Known, and nothing opens it.
        assert!(one(&w, "application/x-desktop").unwrap().found.apps.is_empty());
        let long = format!("image/{}", "a".repeat(100_000));
        for text in ["", "image", "image/*", "image/none", "application/x-nothing-here", "../../etc/passwd", "image/png\0", "image/png;a/one", "x-scheme-handler/http", "x-scheme-handler/rouge-settings", "inode/fifo", &long] {
            assert_eq!(one(&w, text), None, "{text:.40}");
        }
    }

    #[test]
    fn a_kind_is_named_in_the_sessions_language_with_its_endings() {
        let w = world("kinds-named");
        w.put("image/mime/globs2", "50:image/png:*.png\n50:image/x-png:*.png\n50:image/png:*.apng\n50:a/b.Macro:*.xm\n60:a/two:*.two\n50:a/one:*.two\n50:a/one:*.one\n50:image/png:screenshot*\n50:a/one:*.tar.one\n50:a/case:*.C:cs\n");
        w.put("image/mime/image/png.xml", "<?xml version=\"1.0\"?>\n<mime-type type=\"image/png\">\n  <!--by update-mime-database-->\n  <comment>PNG image</comment>\n  <comment xml:lang=\"fr\">image PNG</comment>\n  <comment xml:lang=\"pt-BR\">Imagem &lt;PNG&gt; &#x26; &amp;c&nope;\u{202e}</comment>\n</mime-type>\n");
        w.put("image/mime/a/b.Macro.xml", "<comment>Macros</comment>");
        w.app("home", "org.all", "a/b.macro;a/case;");
        let named = |locale: &str, kind: &str| for_kind(kind, &Places { locale: Locale::new(locale), ..w.places() }, &Disks::default()).unwrap().unwrap();
        let name = |locale: &str, kind: &str| named(locale, kind).name.map(|name| (name.text, name.language));
        let is = |text: &str, language: Option<&str>| Some((text.to_string(), language.map(str::to_string)));
        // The text without a language is the fallback, and says none.
        assert_eq!(name("C", "image/png"), is("PNG image", None));
        assert_eq!(name("fr_CA.UTF-8", "image/png"), is("image PNG", Some("fr")));
        assert_eq!(name("pt_BR", "image/png"), is("Imagem <PNG> & &c&nope;", Some("pt-BR")));
        assert_eq!(name("de", "image/png"), is("PNG image", None));
        // Its file has the capitals that the database writes.
        assert_eq!(name("C", "a/b.macro"), is("Macros", None));
        assert_eq!(name("C", "a/one"), None);
        assert_eq!(named("C", "image/png").extensions, ["png", "apng"]);
        // A file with the other ending is of another kind.
        assert_eq!((named("C", "a/one").extensions, named("C", "a/case").extensions), (vec!["one".to_string(), "tar.one".into()], vec!["C".to_string()]));
    }

    #[test]
    fn nothing_is_said_from_a_sandbox() {
        let w = world("kinds-sandbox");
        let places = Places { is_sandboxed: true, ..w.places() };
        assert_eq!(openable(&places, &Disks::default()), Err(Unavailable::Sandboxed));
        assert_eq!(for_kind("image/png", &places, &Disks::default()), Err(Unavailable::Sandboxed));
    }
}
