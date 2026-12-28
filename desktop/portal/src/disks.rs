//! Files on external disks that apps were given, when such a disk is to be taken out (T2034).
//!
//! The document portal shows an app its files through a file system of its own, and keeps what an app
//! has looked at after the app has let go of it. That holds the disk: an eject would end `busy`, with
//! nobody to name. It lets go of a file when an app's grant for it is given again. So at `closing`,
//! each grant for a file of that volume is given again as it is.
//!
//! No grant is changed: the call adds rights to those that are there, and here it adds none. So an
//! eject that is refused has cost no app its file, and one that was withdrawn meanwhile stays so. An
//! app that has a file open keeps the disk busy all the same.
//!
//! What is closing is in the file of `rouge-disks` (os/services/disks/com.rougeos.Disks.varlink).
use std::collections::HashMap;
use std::future::pending;
use std::io;
use std::path::{Path, PathBuf};
use std::thread::sleep;
use std::time::Duration;

use serde_json::Value as Json;
use tokio::sync::mpsc;
use zbus::Connection;
use zbus::proxy::{Builder, CacheProperties, MethodFlags};

use crate::say;
use crate::store::{Log, Watch, read};

const FILE: &str = "state.json";
/// For the log.
const ABOUT: &str = "the file of the external disks";
const FOLDER: &str = "the folder of the external disks' file";
/// More than its 32 disks with 32 volumes each.
const MAX: u64 = 1024 * 1024;
/// The shortest time between two reads. The service waits about a second for those who hold a volume.
const PAUSE: Duration = Duration::from_millis(50);
/// How often to try again when nothing can be watched.
const RETRY: Duration = Duration::from_secs(30);
/// How long the portal may take for all files of a disk. Past it, the service has given up.
const LIMIT: Duration = Duration::from_secs(5);

/// The folder in which `rouge-disks` keeps this person's file.
pub fn folder() -> PathBuf {
    Path::new("/run/rouge/disks").join(rustix::process::getuid().as_raw().to_string())
}

/// The first watch, made before the program answers anybody, so that it misses nothing after that.
/// None on a computer without that service: there is nothing to follow.
pub fn watch(folder: &Path) -> Option<io::Result<Watch>> {
    folder.parent().is_some_and(Path::is_dir).then(|| Watch::new(folder, &[FILE]))
}

/// Sends the folders of the volumes that are closing, once for each eject, for ever.
pub fn follow(folder: &Path, mut watched: io::Result<Watch>, closing: &mpsc::Sender<Vec<String>>) {
    let (mut file_log, mut folder_log) = (Log::default(), Log::default());
    let mut last = 0;
    loop {
        // Watched first and read second: a change between the two is an event already waiting.
        // No file, or one that is not understood, says of nothing that it is closing.
        let text = read(&folder.join(FILE), MAX);
        file_log.say(ABOUT, text.as_ref().err().cloned().unwrap_or_default());
        let folders = new_ones(&text.ok().flatten().unwrap_or_default(), &mut last);
        if !folders.is_empty() && closing.blocking_send(folders).is_err() {
            return;
        }
        match watched.and_then(|watch| watch.wait()) {
            Ok(()) => {
                folder_log.say(FOLDER, String::new());
                sleep(PAUSE);
            }
            Err(error) => {
                folder_log.say(FOLDER, format!("it cannot be watched, so it is read every {} s: {error}", RETRY.as_secs()));
                sleep(RETRY);
            }
        }
        watched = Watch::new(folder, &[FILE]);
    }
}

/// The folders of what is closing by an eject after `last`, which becomes the last of them. The
/// numbers only go up, also when the service starts again.
fn new_ones(text: &[u8], last: &mut u64) -> Vec<String> {
    let state: Json = serde_json::from_slice(text).unwrap_or_default();
    let list = |of: &Json, key: &str| of.get(key).and_then(Json::as_array).cloned().unwrap_or_default();
    if state.get("version").and_then(Json::as_u64) != Some(1) {
        return Vec::new();
    }
    let (mut folders, before) = (Vec::new(), *last);
    for disk in list(&state, "disks") {
        let Some(eject) = disk.get("closing").and_then(|closing| closing.get("eject")).and_then(Json::as_u64) else { continue };
        if eject <= before {
            continue;
        }
        *last = eject.max(*last);
        for volume in list(&disk, "volumes") {
            let is_closing = volume.get("state").and_then(Json::as_str) == Some("closing");
            // (An empty one would be every file there is.)
            folders.extend(volume.get("folder").and_then(Json::as_str).filter(|folder| is_closing && folder.len() > 1).map(String::from));
        }
    }
    folders
}

/// Whether the portal's path, which ends with a NUL, is of a file in one of the folders. Not the
/// folder itself: no dialog gives an app a whole volume (T2034). One that ever does has to be let go
/// of too, and this is the line that decides it.
fn is_inside(path: &[u8], folders: &[String]) -> bool {
    folders.iter().any(|folder| path.strip_prefix(folder.as_bytes()).is_some_and(|rest| rest.starts_with(b"/")))
}

/// Has the portal let go of them. It never ends.
pub async fn run(bus: Connection, mut closing: mpsc::Receiver<Vec<String>>) -> String {
    while let Some(folders) = closing.recv().await {
        match tokio::time::timeout(LIMIT, renew(&bus, &folders)).await {
            Ok(Ok(())) => {}
            // (No names of files or apps in the log.)
            Ok(Err(error)) => say(format_args!("the document portal may still hold a disk: {error}")),
            Err(_) => say("the document portal may still hold a disk: it does not answer"),
        }
    }
    pending().await
}

async fn renew(bus: &Connection, folders: &[String]) -> zbus::Result<()> {
    let portal: zbus::Proxy<'_> = Builder::new(bus)
        .destination("org.freedesktop.portal.Documents")?
        .path("/org/freedesktop/portal/documents")?
        .interface("org.freedesktop.portal.Documents")?
        .cache_properties(CacheProperties::No)
        .build()
        .await?;
    // A portal that does not run holds nothing, and is not started for this.
    let flags = MethodFlags::NoAutoStart.into();
    let files: Option<HashMap<String, Vec<u8>>> = match portal.call_with_flags("List", flags, &"").await {
        Err(zbus::Error::MethodError(name, ..)) if name.as_str().ends_with(".ServiceUnknown") || name.as_str().ends_with(".NameHasNoOwner") => return Ok(()),
        files => files?,
    };
    // One that fails, because it is gone meanwhile, keeps no other waiting. The last is told of.
    let mut ended = Ok(());
    for (file, _) in files.unwrap_or_default().into_iter().filter(|(_, path)| is_inside(path, folders)) {
        let apps: HashMap<String, Vec<String>> = match portal.call_with_flags("Info", flags, &file).await {
            Ok(answer) => answer.map(|(_, apps): (Vec<u8>, _)| apps).unwrap_or_default(),
            Err(error) => {
                ended = Err(error);
                continue;
            }
        };
        for app in apps.keys() {
            let no_more: &[&str] = &[];
            if let Err(error) = portal.call_with_flags::<_, _, ()>("GrantPermissions", flags, &(&file, app, no_more)).await {
                ended = Err(error);
            }
        }
    }
    ended
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The interface's own examples: what each says is closing.
    #[test]
    fn the_examples_of_the_interface() {
        let examples = include_str!("../../../os/services/disks/examples.jsonl");
        let mut seen = Vec::new();
        for line in examples.lines() {
            let example: Json = serde_json::from_str(line).expect("an example");
            let Some(state) = example.get("state") else { continue };
            let folders = new_ones(state.to_string().as_bytes(), &mut 0);
            if !folders.is_empty() {
                seen.push((example["name"].as_str().expect("a name").to_owned(), folders));
            }
        }
        let first = "/run/media/ann/3f9a1c2b-41-p1-417";
        let one = |name: &str, folder: &str| (name.to_owned(), vec![folder.to_owned()]);
        assert_eq!(
            seen,
            [
                one("state-closing", first),
                one("state-closing-sign-out", first),
                one("state-closing-shutdown", first),
                one("state-closing-one-closed", "/run/media/ann/3f9a1c2b-41-p2-420"),
            ]
        );
    }

    fn closing(ejects: &[u64]) -> Vec<u8> {
        let disk = |eject: &u64| format!(r#"{{"closing":{{"eject":{eject}}},"volumes":[{{"state":"closing","folder":"/d{eject}"}},{{"state":"open","folder":"/o"}}]}}"#);
        format!(r#"{{"version":1,"disks":[{}]}}"#, ejects.iter().map(disk).collect::<Vec<_>>().join(",")).into_bytes()
    }

    #[test]
    fn each_eject_once() {
        let mut last = 0;
        assert_eq!(new_ones(&closing(&[7]), &mut last), ["/d7"]);
        assert!(new_ones(&closing(&[7]), &mut last).is_empty());
        assert_eq!(new_ones(&closing(&[9, 7, 8]), &mut last), ["/d9", "/d8"]);
        assert!(new_ones(&closing(&[8, 9]), &mut last).is_empty());
    }

    #[test]
    fn what_is_not_understood_says_nothing() {
        let whole = String::from_utf8(closing(&[7])).expect("a text");
        let wrong = [r#"{"version":1}"#, r#"{"version":1,"disks":{}}"#, r#"{"version":1,"disks":[1,{"closing":{"eject":-1}},{"closing":{"eject":3}}]}"#, "[]", ""];
        for text in wrong.map(String::from).into_iter().chain([whole.replace(":1,", ":2,"), whole.replace("/d7", ""), whole.replace("/d7", "/"), whole.replace('}', "")]) {
            assert!(new_ones(text.as_bytes(), &mut 0).is_empty(), "{text}");
        }
    }

    #[test]
    fn only_files_of_the_volume() {
        let folders = ["/run/media/ann/a-1-p1-4".to_owned()];
        assert!(is_inside(b"/run/media/ann/a-1-p1-4/x\0", &folders));
        for path in [&b"/run/media/ann/a-1-p1-41/x\0"[..], b"/run/media/ann/a-1-p1-4\0", b"/run/media/ann/a-1\0", b"/home/ann/run/media/ann/a-1-p1-4/x\0", b""] {
            assert!(!is_inside(path, &folders));
        }
        assert!(!is_inside(b"/x\0", &[]));
    }
}
