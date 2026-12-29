//! A package that has several launcher entries (LibreOffice: Calc, Writer) is one program, and one
//! app for all that it MAY do. Only what is SHOWN of a window follows the entry it names.
//!
//! The window's word is taken only where it names an entry of its own package: a name below the
//! package's id, for which that package's own export has a launcher entry. Flatpak lets a package
//! export no other names, and nothing that another package or a program says can then show a
//! window as this one. Every other window is told by the package's id, as its sandbox gave it.
use std::{
    cell::RefCell,
    collections::HashMap,
    path::{Path, PathBuf},
};

use smithay::{
    reexports::wayland_server::{Resource, protocol::wl_surface::WlSurface},
    wayland::compositor::with_states,
};

use crate::{awake, clients, translate};

/// The packages whose answers are kept; at one more, all are forgotten.
const PACKAGES: usize = 256;
/// The names looked up of one package; no other of it is believed after that, and the disk is not
/// read again.
const NAMES: usize = 32;

/// The part that a surface's window is shown as.
#[derive(Default)]
struct Shown(std::sync::Mutex<Option<String>>);

pub struct Parts {
    installations: Vec<PathBuf>,
    /// By package and by name: whether the package has that entry.
    known: RefCell<HashMap<String, HashMap<String, bool>>>,
}

impl Default for Parts {
    fn default() -> Self {
        Parts { installations: translate::installations(|name| std::env::var_os(name)), known: Default::default() }
    }
}

/// Whether `package`, where it is installed, exports the entry `name`.
///
/// `current` and `active` are links, and are followed: Flatpak makes both when it deploys a
/// package, in its installation, and a sandbox has its own package read-only. The first
/// installation that has the package is the one asked, as for its metadata (translate.rs).
fn is_exported(installations: &[PathBuf], package: &str, name: &str) -> bool {
    let active = |i: &PathBuf| Path::new(i).join("app").join(package).join("current/active");
    let its = installations.iter().map(active).find(|a| a.is_dir());
    // (A name that is a package's own is that app, whoever else exports it.)
    let is_a_package = installations.iter().any(|i| i.join("app").join(name).is_dir());
    !is_a_package && its.is_some_and(|a| a.join("export/share/applications").join(format!("{name}.desktop")).is_file())
}

impl Parts {
    /// The entry that a window of `package` which calls itself `said` is shown as. None: the
    /// package's own.
    pub fn named<'a>(&self, package: &str, said: &'a str) -> Option<&'a str> {
        // (Both are names in a path: nothing is looked up that is not an app's id by its letters.)
        let is_below = said.strip_prefix(package).is_some_and(|rest| rest.starts_with('.'));
        if !is_below || !awake::is_app_id(package) || !awake::is_app_id(said) {
            return None;
        }
        let mut known = self.known.borrow_mut();
        if known.len() >= PACKAGES && !known.contains_key(package) {
            known.clear();
        }
        let names = known.entry(package.to_string()).or_default();
        let is_one = match names.get(said) {
            Some(&is_one) => is_one,
            None if names.len() >= NAMES => false,
            None => {
                let is_one = is_exported(&self.installations, package, said);
                names.insert(said.to_string(), is_one);
                is_one
            }
        };
        is_one.then_some(said)
    }

    /// Whether `id` is what `package` is, or an entry of its own: what a launch of an entry counts
    /// the package's program by.
    pub fn is_of(&self, package: &str, id: &str) -> bool {
        package == id || self.named(package, id).is_some()
    }

    /// Whether any window of `package` was ever shown as a part: else nothing is looked for in it.
    pub fn has_any(&self, package: &str) -> bool {
        self.known.borrow().get(package).is_some_and(|names| names.values().any(|&is_one| is_one))
    }

    /// Looks at what the window of `surface` calls itself now; whether what it is shown as changed.
    pub fn look(&self, surface: &WlSurface, said: &str) -> bool {
        let client = surface.client();
        let app = client.as_ref().and_then(clients::app_of);
        // (Only Flatpak's own sandbox is one whose entries are Flatpak's.)
        let package = app.filter(|a| a.engine.as_deref() == Some(translate::FLATPAK)).and_then(|a| a.id.as_deref());
        let now = package.and_then(|p| self.named(p, said)).map(str::to_string);
        with_states(surface, |s| {
            s.data_map.insert_if_missing_threadsafe(Shown::default);
            let mut was = s.data_map.get::<Shown>().expect("put there above").0.lock().unwrap_or_else(|e| e.into_inner());
            let is_changed = *was != now;
            *was = now;
            is_changed
        })
    }
}

/// The part that the window of `surface` is shown as.
pub fn of(surface: &WlSurface) -> Option<String> {
    with_states(surface, |s| s.data_map.get::<Shown>().and_then(|p| p.0.lock().unwrap_or_else(|e| e.into_inner()).clone()))
}

/// The part named by the nearest of the windows over one, of those of its own package: `over`,
/// the nearest first, with each one's package and the part that it names.
pub fn nearest<'a>(package: &str, over: impl Iterator<Item = (Option<&'a str>, Option<String>)>) -> Option<String> {
    over.filter(|(its, _)| *its == Some(package)).find_map(|(_, part)| part)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    const OFFICE: &str = "org.example.Office";
    const OTHER: &str = "org.example.Office.Other";

    fn export(installation: &Path, package: &str, name: &str) {
        let folder = installation.join("app").join(package).join("current/active/export/share/applications");
        fs::create_dir_all(&folder).unwrap();
        fs::write(folder.join(format!("{name}.desktop")), "[Desktop Entry]\n").unwrap();
    }

    fn parts(installations: Vec<PathBuf>) -> Parts {
        Parts { installations, known: Default::default() }
    }

    #[test]
    fn a_window_is_shown_as_an_entry_of_its_own_package_and_no_other() {
        let root = std::env::temp_dir().join(format!("rouge-parts-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        let (first, second) = (root.join("first"), root.join("second"));
        let calc = format!("{OFFICE}.calc");
        let theirs = format!("{OTHER}.view");
        export(&first, OFFICE, &calc);
        export(&first, OTHER, &theirs);
        export(&second, OFFICE, &format!("{OFFICE}.draw"));
        export(&first, OFFICE, "org.example.Officer");
        export(&first, OFFICE, OTHER);
        let p = parts(vec![first.clone(), second]);
        assert_eq!(p.named(OFFICE, &calc), Some(calc.as_str()));
        // Another package's entry, though its name is below this one's.
        assert_eq!(p.named(OFFICE, &theirs), None, "another package's");
        // A name with no entry; the package's own; a name that is not below it.
        for said in [format!("{OFFICE}.math"), OFFICE.into(), "org.example.Officer".into(), String::new()] {
            assert_eq!(p.named(OFFICE, &said), None, "{said}");
        }
        // A name below this package's that is a package of its own.
        assert_eq!(p.named(OFFICE, OTHER), None, "a package's own name");
        // What a launch counts a package's program by.
        assert!(p.is_of(OFFICE, OFFICE) && p.is_of(OFFICE, &calc) && !p.is_of(OFFICE, &theirs));
        // The first installation that has the package is the one asked.
        assert_eq!(p.named(OFFICE, &format!("{OFFICE}.draw")), None);
        // No letters that are not a name's.
        assert_eq!(p.named(OFFICE, &format!("{OFFICE}./../{calc}")), None);
        fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn a_dialog_takes_the_nearest_part_of_its_own_package() {
        let part = |name: &str| Some(format!("{OFFICE}.{name}"));
        // The nearest that names one, not the outermost.
        let over = [(Some(OFFICE), None), (Some(OFFICE), part("calc")), (Some(OFFICE), part("writer"))];
        assert_eq!(nearest(OFFICE, over.into_iter()), part("calc"));
        // A window of another package, though its name is below this one's, gives nothing.
        let over = [(Some(OTHER), Some(format!("{OTHER}.view"))), (None, part("draw"))];
        assert_eq!(nearest(OFFICE, over.into_iter()), None);
    }

    #[test]
    fn an_answer_is_kept_and_the_names_of_one_package_are_bounded() {
        let root = std::env::temp_dir().join(format!("rouge-parts-kept-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        let calc = format!("{OFFICE}.calc");
        export(&root, OFFICE, &calc);
        let p = parts(vec![root.clone()]);
        assert_eq!(p.named(OFFICE, &calc), Some(calc.as_str()));
        for n in 1..NAMES {
            assert_eq!(p.named(OFFICE, &format!("{OFFICE}.n{n}")), None);
        }
        // Made after the bound was met: not looked up.
        let late = format!("{OFFICE}.late");
        export(&root, OFFICE, &late);
        assert_eq!(p.named(OFFICE, &late), None);
        fs::remove_dir_all(&root).unwrap();
        // From what was kept, with nothing on the disk.
        assert_eq!(p.named(OFFICE, &calc), Some(calc.as_str()));
    }
}
