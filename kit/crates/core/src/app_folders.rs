//! The folders beside the image's that apps are installed in, by the session's variables and without them.
//!
//! One file for two programs, so that what is listed can also be started (T1284): this crate, which starts an app
//! and finds those for a file, and the system helper, which names every app (`desktop/system/helper`, that takes the file
//! by its path: its workspace has no crate of this one's, D228). So it needs the standard library alone.
use std::ffi::OsString;
use std::path::PathBuf;

/// The folder of data of the installation that the image carries, for our apps that are Flatpaks (T515).
/// Flatpak starts an id of ours from there and from no other (os/docs/apps.md, T527), so its entry is the one
/// shown: it counts before the person's installation and the computer's, though Flatpak looks there for no
/// other id. The path is the one compiled into our Flatpak; no variable moves it. Without such apps it is not
/// there.
pub const IMAGE_APPS: &str = "/usr/share/rouge/flatpak/core/exports/share";

/// Each is a folder of data: its entries are in `applications` under it. An id may have an entry in several:
/// the image's counts first (who reads them puts it there), then an installed app's, then one of the
/// person's own folder. Apps come from Software here, so the installed entry is the one a person means.
pub struct AppFolders {
    /// The person's own.
    pub own: Option<PathBuf>,
    /// All of them, each once, `own` last: the first to name an app names it.
    pub all: Vec<PathBuf>,
    /// Those of Flatpak's, the image's too, whether or not the session's list has them.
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
    let installed = persons.into_iter().chain([systems]).map(|p| p.join("exports/share"));
    let flatpaks: Vec<PathBuf> = [IMAGE_APPS.into()].into_iter().chain(installed).collect();

    let mut all: Vec<PathBuf> = Vec::new();
    // The image's installation before the session's list, which may name the others.
    let listed = std::env::split_paths(&dirs).filter(|p| p.is_absolute());
    for folder in flatpaks.first().cloned().into_iter().chain(listed).chain(flatpaks.iter().cloned()) {
        // The person's own may be in the session's list too, or be said with a slash at its end.
        if !all.contains(&folder) && own.as_ref() != Some(&folder) {
            all.push(folder);
        }
    }
    all.extend(own.clone());
    AppFolders { own, all, flatpaks }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_images_installation_counts_before_the_others_and_no_variable_moves_it() {
        let set = |name: &str| match name {
            "HOME" => Some("/home/u".into()),
            "FLATPAK_USER_DIR" => Some("/person".into()),
            "FLATPAK_SYSTEM_DIR" => Some("/computer".into()),
            "XDG_DATA_DIRS" => Some("/person/exports/share:/usr/share".into()),
            _ => None,
        };
        let found = app_folders(set);
        let flatpaks: Vec<PathBuf> = [IMAGE_APPS, "/person/exports/share", "/computer/exports/share"].map(PathBuf::from).to_vec();
        assert_eq!(found.flatpaks, flatpaks);
        let all: Vec<PathBuf> = [IMAGE_APPS, "/person/exports/share", "/usr/share", "/computer/exports/share", "/home/u/.local/share"].map(PathBuf::from).to_vec();
        assert_eq!(found.all, all);
    }
}
