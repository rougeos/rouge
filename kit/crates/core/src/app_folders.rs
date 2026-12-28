//! The folders beside the image's that apps are installed in, by the session's variables and without them.
//!
//! One file for two programs, so that what is listed can also be started (T1284): this crate, which starts an app
//! and finds those for a file, and the system helper, which names every app (`kit/system/helper`, that takes the file
//! by its path: its workspace has no crate of this one's, D228). So it needs the standard library alone.
use std::ffi::OsString;
use std::path::PathBuf;

/// Each is a folder of data: its entries are in `applications` under it. An id may have an entry in several:
/// the image's counts first (who reads them puts it there), then an installed app's, then one of the
/// person's own folder. Apps come from Software here, so the installed entry is the one a person means.
pub struct AppFolders {
    /// The person's own.
    pub own: Option<PathBuf>,
    /// All of them, each once, `own` last: the first to name an app names it.
    pub all: Vec<PathBuf>,
    /// Those of Flatpak's, whether or not the session's list has them.
    pub flatpaks: Vec<PathBuf>,
}

/// By the XDG Base Directory Specification, whose paths are absolute or passed over, and then Flatpak's own
/// folders. A program of the session has those in `XDG_DATA_DIRS`. One of the shell's (the menu bar, the
/// launcher) is started without that variable (desktop/compositor/README.md).
pub fn app_folders(variable: impl Fn(&str) -> Option<OsString>) -> AppFolders {
    let path = |name: &str| variable(name).map(PathBuf::from).filter(|p| p.is_absolute());
    let home = path("HOME");
    // An app that has base folders of its own is told the session's beside them, empty where the session has none.
    let data = if variable("HOST_XDG_DATA_HOME").is_some() { "HOST_XDG_DATA_HOME" } else { "XDG_DATA_HOME" };
    let own = path(data).or_else(|| Some(home.as_ref()?.join(".local/share")));
    let dirs = variable("XDG_DATA_DIRS").filter(|v| !v.is_empty()).unwrap_or_else(|| "/usr/local/share:/usr/share".into());

    // The person's installation: where the session says; else both where our sessions put it and Flatpak's own
    // place.
    let persons = match (path("FLATPAK_USER_DIR"), &home) {
        (Some(folder), _) => vec![folder],
        (None, Some(home)) => [Some(&home.join("config")), own.as_ref()].into_iter().flatten().map(|p| p.join("flatpak")).collect(),
        (None, None) => vec![],
    };
    let systems = path("FLATPAK_SYSTEM_DIR").unwrap_or_else(|| "/var/lib/flatpak".into());
    let flatpaks: Vec<PathBuf> = persons.into_iter().chain([systems]).map(|p| p.join("exports/share")).collect();

    let mut all: Vec<PathBuf> = Vec::new();
    for folder in std::env::split_paths(&dirs).filter(|p| p.is_absolute()).chain(flatpaks.iter().cloned()) {
        // The person's own may be in the session's list too, or be said with a slash at its end.
        if !all.contains(&folder) && own.as_ref() != Some(&folder) {
            all.push(folder);
        }
    }
    all.extend(own.clone());
    AppFolders { own, all, flatpaks }
}
