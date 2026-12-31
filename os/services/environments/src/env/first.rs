//! The first environment (spec 43 section 1): turning on development mode
//! makes one, with the folder `~/user/Projects`, once.
//!
//! The mark that it was made is `~/config/environments/first-made`: beside the
//! records, so it lasts as long as they do, is the person's and of this
//! computer, and is not taken away by removing an environment or turning the
//! mode off. A record's folder has an id for its name, so the two never meet.
//!
//! Made by `rouge-env first`, which the person's manager runs at the sign-in
//! and when the account's file changes, and by `List`, so that whoever lists
//! right after the switch already has it. Neither needs a network.

use crate::record::{Person, Record, Res, dev_mode_of, new_id, open_directory};
use crate::{image, link};
use std::io::ErrorKind;
use std::os::fd::AsRawFd;
use std::os::unix::fs::DirBuilderExt;

pub const NAME: &str = "Development";
pub const FOLDER: &str = "user/Projects";
const MARK: &str = "first-made";

/// Makes it where dev mode is on and it was never made. A person who has
/// environments already is given no other.
pub fn ensure(person: &Person) -> Res<()> {
    let environments = person.environments();
    let mark = environments.join(MARK);
    if dev_mode_of(person.uid) != Some(true) || mark.exists() {
        return Ok(());
    }
    make(person, &image::default_image()?)
}

fn make(person: &Person, image: &str) -> Res<()> {
    let environments = person.environments();
    let mark = environments.join(MARK);
    let failed = |e: std::io::Error| format!("{}: {e}", environments.display());
    std::fs::DirBuilder::new().recursive(true).mode(0o700).create(&environments).map_err(failed)?;
    // Two that ask at once: one makes it.
    let held = std::fs::File::open(&environments).map_err(failed)?;
    // SAFETY: a descriptor that is open.
    if unsafe { libc::flock(held.as_raw_fd(), libc::LOCK_EX) } < 0 {
        return Err(failed(std::io::Error::last_os_error()));
    }
    if mark.exists() {
        return Ok(());
    }
    let any = std::fs::read_dir(&environments)
        .map_err(failed)?
        .filter_map(|e| e.ok()?.file_name().into_string().ok())
        .any(|id| person.load(&id).is_ok());
    if !any {
        let folder = person.home.join(FOLDER);
        match std::fs::create_dir(&folder) {
            Err(e) if e.kind() != ErrorKind::AlreadyExists => {
                return Err(format!("{}: {e}", folder.display()));
            }
            _ => {}
        }
        // A folder that is there may be a file, or a link: then none is made,
        // and it is asked again another time.
        person.open_folder(&folder)?;
        person.save(&Record { id: new_id()?, name: NAME.into(), image: image.into(), folders: vec![folder] })?;
    }
    // After the record: cut off between the two, the next one finds it.
    std::fs::write(&mark, "")
        .and_then(|()| open_directory(&environments).map(drop))
        .and_then(|()| held.sync_all())
        .map_err(failed)?;
    link::changed(person);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_is_made_once_and_not_again_after_it_is_removed() {
        let top = std::env::temp_dir().join(format!("rouge-env-first-{}", new_id().unwrap()));
        std::fs::create_dir_all(top.join("user")).unwrap();
        let home = top.canonicalize().unwrap();
        let person = Person { uid: 0, home: home.clone(), runtime: home.join("run") };
        let records = || {
            let entries = std::fs::read_dir(person.environments()).into_iter().flatten();
            entries.filter_map(|e| person.load(e.ok()?.file_name().to_str()?).ok()).collect::<Vec<_>>()
        };
        make(&person, "a.io/b").unwrap();
        make(&person, "a.io/b").unwrap();
        let made = records();
        assert_eq!(made.len(), 1);
        assert_eq!((made[0].name.as_str(), made[0].image.as_str()), (NAME, "a.io/b"));
        assert_eq!(made[0].folders, [home.join(FOLDER)]);
        assert!(home.join(FOLDER).is_dir());
        std::fs::remove_dir_all(person.folder_of(&made[0].id)).unwrap();
        make(&person, "a.io/b").unwrap();
        assert!(records().is_empty(), "it came back");
        std::fs::remove_dir_all(top).unwrap();
    }

    #[test]
    fn a_link_in_its_place_is_left_alone_and_one_who_has_others_gets_none() {
        let top = std::env::temp_dir().join(format!("rouge-env-first-{}", new_id().unwrap()));
        std::fs::create_dir_all(top.join("user")).unwrap();
        std::fs::create_dir_all(top.join("other")).unwrap();
        let home = top.canonicalize().unwrap();
        let person = Person { uid: 0, home: home.clone(), runtime: home.join("run") };
        std::os::unix::fs::symlink(home.join("other"), home.join(FOLDER)).unwrap();
        assert!(make(&person, "a.io/b").is_err());
        assert!(!person.environments().join(MARK).exists());
        std::fs::remove_file(home.join(FOLDER)).unwrap();
        let own = Record { id: new_id().unwrap(), name: "own".into(), image: "a.io/b".into(), folders: Vec::new() };
        person.save(&own).unwrap();
        make(&person, "a.io/b").unwrap();
        assert!(person.environments().join(MARK).exists() && !home.join(FOLDER).exists());
        std::fs::remove_dir_all(top).unwrap();
    }
}
