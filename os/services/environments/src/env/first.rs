//! The first environment (spec 43 section 1): turning on development mode
//! makes one, with the folder `~/files/Projects`, once.
//!
//! The mark that it was made is `~/config/environments/first-made`: beside the
//! records, so it lasts as long as they do, is the person's and of this
//! computer, and is not taken away by removing an environment or turning the
//! mode off. A record's folder has an id for its name, so the two never meet.
//!
//! Made by `rouge-env first`, which the person's manager starts at the sign-in
//! and which stays, watching the account's file, until the mark is there; and
//! by `List`, so that whoever lists right after the switch already has it.
//! Neither needs a network. (A `.path` unit misses a change that comes while
//! its service runs: seen with systemd 259.)
//!
//! Its image is wanted from then on (image.rs), which `serve` downloads:
//! `rouge-env first` asks it for a list, which starts it where it does not run.

use crate::life::Watch;
use crate::record::{Person, Record, Res, by_fd, check_id, dev_mode_of, new_id, open_directory, root_home};
use crate::{image, link};
use std::fs::File;
use std::io::{ErrorKind, Read, Write};
use std::os::fd::AsRawFd;
use std::os::unix::fs::DirBuilderExt;
use std::os::unix::net::UnixStream;
use std::path::PathBuf;
use std::time::Duration;

pub const NAME: &str = "Development";
pub const FOLDER: &str = "files/Projects";
const MARK: &str = "first-made";

/// Makes it where dev mode is on and it was never made. A person who has
/// environments already is given no other.
pub fn ensure(person: &Person) -> Res<()> {
    let environments = person.environments();
    let mark = environments.join(MARK);
    if dev_mode_of(person.uid) != Some(true) || mark.exists() {
        return Ok(());
    }
    make(person, &image::default_image()?, &|| dev_mode_of(person.uid))
}

/// The folder of the environments, made and opened through no link, and held
/// by one at a time: who makes a record and who decides on the first.
pub fn locked(person: &Person) -> Res<File> {
    let environments = person.environments();
    let failed = |e: std::io::Error| format!("{}: {e}", environments.display());
    std::fs::DirBuilder::new().recursive(true).mode(0o700).create(&environments).map_err(failed)?;
    let held = File::open(by_fd(&open_directory(&environments).map_err(failed)?)).map_err(failed)?;
    // SAFETY: a descriptor that is open.
    if unsafe { libc::flock(held.as_raw_fd(), libc::LOCK_EX) } < 0 {
        return Err(failed(std::io::Error::last_os_error()));
    }
    Ok(held)
}

fn marked(held: &File) -> PathBuf {
    format!("/proc/self/fd/{}/{MARK}", held.as_raw_fd()).into()
}

/// Writes the mark in the folder that `held` is: from here on no first one.
pub fn mark(held: &File) -> Res<()> {
    let written = match std::fs::OpenOptions::new().write(true).create_new(true).open(marked(held)) {
        Err(e) if e.kind() == ErrorKind::AlreadyExists => Ok(()),
        made => made.and_then(|f| f.sync_all()),
    };
    written.and_then(|()| held.sync_all()).map_err(|e| format!("the mark of the first environment: {e}"))
}

fn make(person: &Person, image: &str, dev_mode: &dyn Fn() -> Option<bool>) -> Res<()> {
    let environments = person.environments();
    let failed = |e: std::io::Error| format!("{}: {e}", environments.display());
    let held = locked(person)?;
    // Looked at again: it may have changed while the lock was waited for.
    if marked(&held).try_exists().map_err(failed)? || dev_mode() != Some(true) {
        return Ok(());
    }
    // One that cannot be read is one all the same: only a folder with no
    // record, which a save that was cut off left, is none.
    let mut any = false;
    for entry in std::fs::read_dir(&environments).map_err(failed)? {
        let name = entry.map_err(failed)?.file_name();
        if let Some(id) = name.to_str().filter(|n| check_id(n).is_ok()) {
            any |= person.folder_of(id).join("environment.json").try_exists().map_err(failed)?;
        }
    }
    if !any {
        let folder = person.home.join(FOLDER);
        let said = |e: std::io::Error| format!("{}: {e}", folder.display());
        // Made in the opened folder of the person's files, never behind a link.
        // Where that is not there yet, it is asked again at the next change.
        let (user, name) = (folder.parent().ok_or("a folder with no parent")?, folder.file_name().ok_or("no name")?);
        let user = open_directory(user).map_err(said)?;
        match std::fs::create_dir(by_fd(&user).join(name)) {
            Err(e) if e.kind() != ErrorKind::AlreadyExists => return Err(said(e)),
            _ => {}
        }
        // One that is there may be a file, or a link: then none is made.
        person.open_folder(&folder)?;
        let record = Record { id: new_id()?, name: NAME.into(), image: image.into(), folders: vec![folder],
                              home: root_home(), color: person.new_color()?.into() };
        person.save(&record)?;
        // It is made, whatever comes of this.
        if let Err(e) = image::want(person, &record.id) {
            rouge_peer::log!("rouge-env: {e}");
        }
    }
    // After the record: cut off between the two, the next one finds it.
    mark(&held)?;
    link::changed(person);
    Ok(())
}

/// A `List` to `serve`, which starts it: its answer is waited for, as a caller
/// that has gone is not answered.
fn ask_serve(person: &Person) -> std::io::Result<()> {
    let mut serve = UnixStream::connect(person.runtime.join("rouge-environments/sessions.sock"))?;
    serve.set_read_timeout(Some(Duration::from_secs(30)))?;
    serve.set_write_timeout(Some(Duration::from_secs(30)))?;
    serve.write_all(b"{\"method\":\"com.rougeos.Environments.List\",\"parameters\":{}}\0")?;
    let mut said = [0; 4096];
    loop {
        let n = serve.read(&mut said)?;
        if n == 0 || said[..n].contains(&0) {
            return Ok(());
        }
    }
}

/// Makes it when it is due, and ends once the mark is there: at once where it
/// was made before.
pub fn watch(person: &Person) -> Res<()> {
    // Watched before it is looked at: no change falls in between.
    let mut watch = Watch::new(person)?;
    loop {
        if let Err(e) = ensure(person) {
            rouge_peer::log!("rouge-env: the first environment: {e}");
        }
        if person.environments().join(MARK).exists() {
            // Also at a sign-in, for a download that is still to be made.
            if image::is_any_wanted(person)
                && let Err(e) = ask_serve(person)
            {
                rouge_peer::log!("rouge-env: the sessions' service is not asked: {e}");
            }
            return Ok(());
        }
        watch.wait()?;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_is_made_once_and_not_again_after_it_is_removed() {
        let top = std::env::temp_dir().join(format!("rouge-env-first-{}", new_id().unwrap()));
        std::fs::create_dir_all(top.join("files")).unwrap();
        let home = top.canonicalize().unwrap();
        let person = Person { uid: 0, home: home.clone(), runtime: home.join("run") };
        // Off by the time the lock is had: nothing.
        make(&person, "a.io/b", &|| Some(false)).unwrap();
        assert!(!person.environments().join(MARK).exists() && !home.join(FOLDER).exists());
        let records = || {
            let entries = std::fs::read_dir(person.environments()).into_iter().flatten();
            entries.filter_map(|e| person.load(e.ok()?.file_name().to_str()?).ok()).collect::<Vec<_>>()
        };
        make(&person, "a.io/b", &|| Some(true)).unwrap();
        make(&person, "a.io/b", &|| Some(true)).unwrap();
        let made = records();
        assert_eq!(made.len(), 1);
        assert_eq!((made[0].name.as_str(), made[0].image.as_str()), (NAME, "a.io/b"));
        assert_eq!(made[0].folders, [home.join(FOLDER)]);
        assert!(image::is_any_wanted(&person), "its image is not wanted");
        assert!(home.join(FOLDER).is_dir());
        std::fs::remove_dir_all(person.folder_of(&made[0].id)).unwrap();
        make(&person, "a.io/b", &|| Some(true)).unwrap();
        assert!(records().is_empty(), "it came back");
        std::fs::remove_dir_all(top).unwrap();
    }

    #[test]
    fn a_link_in_its_place_is_left_alone_and_one_who_has_others_gets_none() {
        let top = std::env::temp_dir().join(format!("rouge-env-first-{}", new_id().unwrap()));
        std::fs::create_dir_all(top.join("files")).unwrap();
        std::fs::create_dir_all(top.join("other")).unwrap();
        let home = top.canonicalize().unwrap();
        let person = Person { uid: 0, home: home.clone(), runtime: home.join("run") };
        std::os::unix::fs::symlink(home.join("other"), home.join(FOLDER)).unwrap();
        assert!(make(&person, "a.io/b", &|| Some(true)).is_err());
        assert!(!person.environments().join(MARK).exists());
        std::fs::remove_file(home.join(FOLDER)).unwrap();
        let own = Record { id: new_id().unwrap(), name: "own".into(), image: "a.io/b".into(), folders: Vec::new(), home: root_home(), color: String::new() };
        person.save(&own).unwrap();
        make(&person, "a.io/b", &|| Some(true)).unwrap();
        assert!(person.environments().join(MARK).exists() && !home.join(FOLDER).exists());
        std::fs::remove_dir_all(top).unwrap();
    }
}
