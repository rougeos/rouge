//! The person's languages as their account has them (specs/26-account-service.md,
//! section 18.4): their own, the others that they read, and the one of their
//! formats, without which an app has no names of days and can lose all its words
//! (task T172). And the moment they change one. The session has the new ones
//! from the next sign-in on; the apps' files for them are fetched before that
//! (`Jobs::fetch_languages`, task T2089).

use serde::Deserialize;
use std::collections::BTreeSet;
use std::ffi::CString;
use std::io::{self, Read};
use std::os::fd::{AsRawFd, FromRawFd, OwnedFd};
use std::os::unix::ffi::OsStrExt;
use std::path::Path;

/// The accounts' files, one for each person who is signed in.
pub const ACCOUNTS: &str = "/run/rouge/accounts-list";
const FILE_MAX: u64 = 1 << 20;

#[derive(Deserialize)]
struct Row {
    own: bool,
    /// Absent: nothing is known of the languages either.
    display_name: Option<String>,
    language: Option<String>,
    #[serde(default)]
    more_languages: Vec<String>,
    formats: Option<String>,
}

/// The person's own row, if it is known now.
fn own_row(file: &Path) -> Option<Row> {
    #[derive(Deserialize)]
    struct List {
        version: u64,
        accounts: Vec<Row>,
    }
    let mut text = Vec::new();
    std::fs::File::open(file).ok()?.take(FILE_MAX).read_to_end(&mut text).ok()?;
    let list: List = serde_json::from_slice(&text).ok()?;
    list.accounts.into_iter().find(|r| r.own).filter(|r| list.version == 1 && r.display_name.is_some())
}

/// What the person reads, their own language first, as locales. The computer's
/// where they chose none, or it is not known: the session's own.
pub fn read_by_person(file: &Path) -> Vec<String> {
    let of = |r: Row| r.language.into_iter().chain(r.more_languages).collect::<Vec<_>>();
    let chosen = own_row(file).map(of).unwrap_or_default();
    if chosen.is_empty() { std::env::var("LANG").into_iter().collect() } else { chosen }
}

/// The languages in the person's own row, as Flatpak names the parts of a
/// translation, each once and in the order of the letters: which comes first is
/// no news here. None: not known now, which is not the same as none chosen.
fn chosen(file: &Path) -> Option<Vec<String>> {
    let row = own_row(file)?;
    let all = row.language.iter().chain(&row.more_languages).chain(&row.formats);
    Some(all.filter_map(|l| part(l)).collect::<BTreeSet<_>>().into_iter().collect())
}

/// `fr` of `fr_CH.UTF-8`. None for C and POSIX, which have no words.
fn part(locale: &str) -> Option<String> {
    let language = locale.split(['_', '.', '@']).next().unwrap_or_default();
    (!matches!(language, "" | "C" | "POSIX")).then(|| language.into())
}

/// Says the chosen languages at once and after each change of a file in
/// `folder`, which comes and goes with the account service. Ends only when
/// that cannot be watched.
pub fn follow(folder: &Path, name: &str, on_chosen: &dyn Fn(Vec<String>)) -> io::Error {
    loop {
        // Watched before it is read: no change falls in between.
        let watch = match watch(folder) {
            Ok(watch) => watch,
            Err(e) => return e,
        };
        if let Some(languages) = chosen(&folder.join(name)) {
            on_chosen(languages);
        }
        // What came is not read: whatever it was, the file is looked at anew.
        if let Err(e) = std::fs::File::from(watch).read(&mut [0; 4096]) {
            if e.kind() != io::ErrorKind::Interrupted {
                return e;
            }
        }
    }
}

/// A file that has something to read once a file in `folder` was replaced, or
/// the folder came or went.
fn watch(folder: &Path) -> io::Result<OwnedFd> {
    // SAFETY: a call with no memory of ours; the new descriptor is ours alone.
    let watch = unsafe {
        let fd = libc::inotify_init1(libc::IN_CLOEXEC);
        if fd < 0 {
            return Err(io::Error::last_os_error());
        }
        OwnedFd::from_raw_fd(fd)
    };
    let add = |path: &Path, what: u32| {
        let path = CString::new(path.as_os_str().as_bytes())?;
        // SAFETY: a descriptor that is open and a text that lives through it.
        if unsafe { libc::inotify_add_watch(watch.as_raw_fd(), path.as_ptr(), what | libc::IN_ONLYDIR) } < 0 {
            return Err(io::Error::last_os_error());
        }
        Ok(())
    };
    add(folder.parent().unwrap_or(folder), libc::IN_CREATE | libc::IN_MOVED_TO)?;
    match add(folder, libc::IN_MOVED_TO | libc::IN_CLOSE_WRITE | libc::IN_DELETE_SELF) {
        Err(e) if e.kind() != io::ErrorKind::NotFound => Err(e),
        _ => Ok(watch),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;
    use std::sync::mpsc;
    use std::time::Duration;

    fn place(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("rouge-apps-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn the_persons_own_row_says_it() {
        let file = place("row").join("1.json");
        let own = |more: &str| format!(r#"{{"version":1,"complete":true,"accounts":[{{"own":false,"display_name":"B","language":"it_IT.UTF-8"}},{{"own":true,"name":"ann"{more}}}]}}"#);
        for (text, languages) in [
            (own(r#","display_name":"Ann","language":"fr_CH.UTF-8""#), Some(vec!["fr"])),
            (own(r#","display_name":"Ann","language":"ca_ES.UTF-8@valencia""#), Some(vec!["ca"])),
            (own(r#","display_name":"Ann","language":"C.UTF-8""#), Some(vec![])),
            // The others that they read, and what their dates are written in.
            (own(r#","display_name":"Ann","language":"fr_CH.UTF-8","more_languages":["en_US.UTF-8","de_CH.UTF-8","fr_FR.UTF-8","C"],"formats":"it_CH.UTF-8""#), Some(vec!["de", "en", "fr", "it"])),
            (own(r#","display_name":"Ann","formats":"de_CH.UTF-8""#), Some(vec!["de"])),
            // The computer's holds.
            (own(r#","display_name":"Ann""#), Some(vec![])),
            // Not known until the next sign-in.
            (own(""), None),
            (own(r#","display_name":"Ann","language":"fr_CH.UTF-8""#).replace("\"version\":1", "\"version\":2"), None),
            (r#"{"version":1,"accounts":[]}"#.into(), None),
            ("{".into(), None),
        ] {
            std::fs::write(&file, &text).unwrap();
            assert_eq!(chosen(&file), languages.map(|l| l.into_iter().map(String::from).collect()), "{text}");
        }
        assert_eq!(chosen(&file.with_file_name("2.json")), None);

        // In their order, and without the one that only dates are in.
        std::fs::write(&file, own(r#","display_name":"Ann","language":"fr_CH.UTF-8","more_languages":["en_US.UTF-8","de_CH.UTF-8"],"formats":"it_CH.UTF-8""#)).unwrap();
        assert_eq!(read_by_person(&file), ["fr_CH.UTF-8", "en_US.UTF-8", "de_CH.UTF-8"]);
        let of_the_session: Vec<String> = std::env::var("LANG").into_iter().collect();
        assert_eq!(read_by_person(&file.with_file_name("2.json")), of_the_session);
    }

    // The folder is not there, comes, goes with the account service, and comes
    // again.
    #[test]
    fn each_change_is_said() {
        let top = place("follow");
        let folder = top.join("accounts-list");
        let (say, said) = mpsc::channel();
        let watched = folder.clone();
        std::thread::spawn(move || follow(&watched, "1.json", &|l| drop(say.send(l))));
        let soon = |language: &str| {
            let end = std::time::Instant::now() + Duration::from_secs(10);
            while std::time::Instant::now() < end {
                if said.recv_timeout(Duration::from_secs(10)).is_ok_and(|l| l == [language]) {
                    return;
                }
            }
            panic!("{language} was not said");
        };
        // As the account service writes: beside it, and renamed.
        let write = |language: &str| {
            std::fs::write(folder.join(".new"), format!(r#"{{"version":1,"accounts":[{{"own":true,"display_name":"Ann","language":"{language}"}}]}}"#)).unwrap();
            std::fs::rename(folder.join(".new"), folder.join("1.json")).unwrap();
        };
        std::thread::sleep(Duration::from_millis(200));
        for languages in [["de_DE.UTF-8", "fr_CH.UTF-8"], ["it_IT.UTF-8", "ko_KR.UTF-8"]] {
            std::fs::create_dir(&folder).unwrap();
            for language in languages {
                write(language);
                soon(&language[..2]);
            }
            std::fs::remove_dir_all(&folder).unwrap();
        }
    }
}
