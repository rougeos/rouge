//! A file on its way to an app (T2325): Kit asks on a socket of ours before it hands a file over, and
//! our file dialog asks before it answers. A volume is held from then, so that it cannot be closed
//! between the two.
//!
//! The caller sends one line, `{"app":"ID","uris":[…]}`, and is answered `{"paths":[…]}`: `held`,
//! `closed` (it was on a volume that is not open any more) or `other`, one for each. The hold stands
//! while the connection is open. A line `{"handed":["UNIT",…]}` passes it on to the app; an end
//! without one lets go.
use std::collections::HashMap;
use std::ffi::OsString;
use std::io;
use std::os::fd::AsFd;
use std::os::unix::ffi::OsStringExt;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use serde_json::{Value as Json, json};
use tokio::net::{UnixListener, UnixStream};
use tokio::sync::{mpsc, oneshot};
use tokio::time::{sleep, timeout};

use super::{Event, Held};

/// The longest line that is read: 256 files with long addresses.
const LONGEST: usize = 1 << 20;
/// A caller says what it wants at once.
const PATIENCE: Duration = Duration::from_secs(2);
/// How many are answered at the same time: in all, and of one process. One more is not, and its files
/// go without a hold.
const CONNECTIONS: usize = 16;
const CONNECTIONS_OF_ONE: usize = 4;
/// After an error of the socket's own.
const PAUSE: Duration = Duration::from_secs(1);
/// How long our dialog waits for all of it: opening again, and looking at what was chosen.
const DIALOG: Duration = Duration::from_secs(45);
const MOST_URIS: usize = 1024;

/// Waits for callers, for ever. `limit`: how long a caller that says nothing more is waited for.
pub async fn listen(listener: UnixListener, tell: mpsc::Sender<Event>, limit: Duration) {
    let places = Places::default();
    loop {
        let stream = match listener.accept().await {
            Ok((stream, _)) => stream,
            Err(_) => {
                sleep(PAUSE).await;
                continue;
            }
        };
        // Before anything of the caller's is read.
        if !is_let_in(&rouge_peer::caller(stream.as_fd())) {
            continue;
        }
        let Some(place) = process_of(&stream).and_then(|process| places.take(process)) else { continue };
        let tell = tell.clone();
        tokio::spawn(async move {
            serve(&stream, &tell, limit).await;
            drop(place);
        });
    }
}

/// How many connections each process has.
#[derive(Clone, Default)]
struct Places(Arc<Mutex<HashMap<i32, usize>>>);

/// One of them, until it is dropped.
struct Place(Places, i32);

impl Places {
    fn take(&self, process: i32) -> Option<Place> {
        let mut held = self.held();
        let of_one = held.get(&process).copied().unwrap_or(0);
        if of_one >= CONNECTIONS_OF_ONE || held.values().sum::<usize>() >= CONNECTIONS {
            return None;
        }
        held.insert(process, of_one.saturating_add(1));
        Some(Place(self.clone(), process))
    }

    fn held(&self) -> MutexGuard<'_, HashMap<i32, usize>> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

impl Drop for Place {
    fn drop(&mut self) {
        let mut held = self.0.held();
        if let Some(of_one) = held.get_mut(&self.1) {
            *of_one = of_one.saturating_sub(1);
        }
        held.retain(|_, of_one| *of_one > 0);
    }
}

/// The number of the process that connected, for counting only: who may ask is decided without it.
fn process_of(stream: &UnixStream) -> Option<i32> {
    stream.peer_cred().ok()?.pid()
}

/// The person's own programs outside a sandbox.
#[cfg(not(feature = "any-caller"))]
fn is_let_in(caller: &Result<rouge_peer::Caller, rouge_peer::Refused>) -> bool {
    caller.as_ref().is_ok_and(|caller| caller.is_user_unsandboxed() && caller.uid() == rustix::process::getuid().as_raw())
}

/// For checks on machines whose programs are in no login session. The system's build is without it.
#[cfg(feature = "any-caller")]
fn is_let_in(_: &Result<rouge_peer::Caller, rouge_peer::Refused>) -> bool {
    true
}

fn texts(of: &Json) -> Vec<String> {
    of.as_array().into_iter().flatten().filter_map(Json::as_str).map(str::to_owned).collect()
}

async fn serve(stream: &UnixStream, tell: &mpsc::Sender<Event>, limit: Duration) {
    let mut left = Vec::new();
    let Ok(Some(line)) = timeout(PATIENCE, read_until(stream, &mut left, b'\n')).await else { return };
    let Ok(call) = serde_json::from_slice::<Json>(&line) else { return };
    let uris = call.get("uris").map(texts).unwrap_or_default();
    let app = call.get("app").and_then(Json::as_str).map(str::to_owned);
    if uris.len() > MOST_URIS {
        return;
    }
    let (answer, answered) = oneshot::channel();
    if tell.send(Event::Hold { ticket: None, app, uris, opened: None, answer }).await.is_err() {
        return;
    }
    let Ok(Held { ticket, words, .. }) = answered.await else { return };
    let mut reply = json!({ "paths": words }).to_string().into_bytes();
    reply.push(b'\n');
    if !matches!(timeout(PATIENCE, send(stream, &reply)).await, Ok(Ok(()))) {
        let _ = tell.send(Event::Left(ticket)).await;
        return;
    }
    // Answered, the caller may have handed the files over, whatever happens to it: only its word that
    // nothing went lets go at once.
    let line = timeout(limit, read_until(stream, &mut left, b'\n')).await.ok().flatten();
    let said: Json = line.and_then(|line| serde_json::from_slice(&line).ok()).unwrap_or_default();
    let event = if said.get("left").and_then(Json::as_bool) == Some(true) {
        Event::Left(ticket)
    } else {
        Event::Handed(ticket, said.get("handed").map(texts).unwrap_or_default())
    };
    let _ = tell.send(event).await;
}

/// What comes before the next `end`; `left` keeps what follows it. None at the end of what is sent,
/// and past `LONGEST`.
async fn read_until(stream: &UnixStream, left: &mut Vec<u8>, end: u8) -> Option<Vec<u8>> {
    loop {
        if let Some(at) = left.iter().position(|&byte| byte == end) {
            let mut line: Vec<u8> = left.drain(..=at).collect();
            line.pop();
            return Some(line);
        }
        if left.len() > LONGEST {
            return None;
        }
        stream.readable().await.ok()?;
        let mut buffer = [0; 4096];
        match stream.try_read(&mut buffer) {
            Ok(0) => return None,
            Ok(read) => left.extend_from_slice(buffer.get(..read)?),
            Err(error) if error.kind() == io::ErrorKind::WouldBlock => {}
            Err(_) => return None,
        }
    }
}

async fn send(stream: &UnixStream, message: &[u8]) -> io::Result<()> {
    let mut left = message;
    while !left.is_empty() {
        stream.writable().await?;
        match stream.try_write(left) {
            Ok(sent) => left = left.get(sent..).unwrap_or_default(),
            Err(error) if error.kind() == io::ErrorKind::WouldBlock => {}
            Err(error) => return Err(error),
        }
    }
    Ok(())
}

/// Has what our dialog is about to answer with held before the app has it, on a ticket, which the dialog
/// says `handed` or `left` of. A volume that was closed meanwhile is opened again, for the person has
/// made the choice, and its files are answered where they are now. `may_be_new`: a file to be saved need
/// not be there. None: that could not be done, and nothing is held.
pub async fn hold_chosen(tell: mpsc::Sender<Event>, disks: PathBuf, app: String, uris: Vec<String>, may_be_new: bool) -> Option<(Vec<String>, Option<u64>)> {
    let mut ticket = None;
    let chosen = timeout(DIALOG, chosen(&tell, &disks, &app, uris, may_be_new, &mut ticket)).await.ok().flatten();
    if chosen.is_none()
        && let Some(ticket) = ticket
    {
        let _ = tell.send(Event::Left(ticket)).await;
    }
    chosen.map(|uris| (uris, ticket))
}

async fn chosen(tell: &mpsc::Sender<Event>, disks: &Path, app: &str, mut uris: Vec<String>, may_be_new: bool, ticket: &mut Option<u64>) -> Option<Vec<String>> {
    let ask = async |ticket: Option<u64>, uris: Vec<String>, opened: Option<(String, String)>| {
        let (answer, answered) = oneshot::channel();
        tell.send(Event::Hold { ticket, app: Some(app.to_owned()), uris, opened, answer }).await.ok()?;
        answered.await.ok()
    };
    // Without a keeper there is nothing to hold, and the choice is the person's all the same.
    let Some(held) = ask(None, uris.clone(), None).await else { return Some(uris) };
    *ticket = Some(held.ticket);
    for (volume, before) in held.closed {
        let mut is_last = false;
        loop {
            let folder = open_again(disks, &volume).await.ok()??;
            let new: Vec<String> = uris.iter().map(|uri| moved(uri, &before, &folder)).collect::<Option<_>>()?;
            let of_it: Vec<String> = new.iter().filter(|uri| super::is_of(&super::path_of(uri), &folder)).cloned().collect();
            // Held before anything else is opened, and before anything is looked at.
            let again = ask(Some(held.ticket), of_it.clone(), Some((volume.clone(), folder.clone()))).await?;
            if again.words.iter().all(|word| *word == "held") {
                // What was chosen is found again by its place in the volume, and must still be in it.
                let paths: Vec<_> = of_it.iter().map(|uri| PathBuf::from(OsString::from_vec(super::path_of(uri)))).collect();
                let are_in = tokio::task::spawn_blocking(move || paths.iter().all(|path| lies_in(path, Path::new(&folder), may_be_new)));
                if !are_in.await.unwrap_or(false) {
                    return None;
                }
                uris = new;
                break;
            }
            // Closed once more in the meantime: one more try.
            if std::mem::replace(&mut is_last, true) {
                return None;
            }
        }
    }
    Some(uris)
}

/// Whether what `path` leads to, links followed, is in `folder`.
fn lies_in(path: &Path, folder: &Path, may_be_new: bool) -> bool {
    let real = match path.symlink_metadata() {
        Err(error) if may_be_new && error.kind() == io::ErrorKind::NotFound => path.parent().ok_or(error).and_then(std::fs::canonicalize),
        _ => std::fs::canonicalize(path),
    };
    std::fs::canonicalize(folder).is_ok_and(|folder| real.is_ok_and(|real| real.starts_with(folder)))
}

/// The address of the same place in the volume, which was in `before` and is in `now`. None: it says
/// `..`, which is not followed into another place.
fn moved(uri: &str, before: &str, now: &str) -> Option<String> {
    let path = super::path_of(uri);
    let Some(rest) = path.strip_prefix(before.as_bytes()).filter(|rest| rest.is_empty() || rest.starts_with(b"/")) else { return Some(uri.to_owned()) };
    let climbs = rest.split(|&byte| byte == b'/').any(|part| part == b"..");
    (!climbs).then(|| super::uri_of(&[now.as_bytes(), rest].concat()))
}

/// Opens the volume, which may rest again: the folder it has now. None: the service would not.
async fn open_again(socket: &Path, volume: &str) -> io::Result<Option<String>> {
    let stream = UnixStream::connect(socket).await?;
    let call = json!({ "method": "com.rougeos.Disks.Open", "parameters": { "volume": volume, "rests": true } });
    let mut message = call.to_string().into_bytes();
    message.push(0);
    send(&stream, &message).await?;
    let answer = read_until(&stream, &mut Vec::new(), 0).await.unwrap_or_default();
    let answer: Json = serde_json::from_slice(&answer).unwrap_or_default();
    Ok(answer.pointer("/parameters/folder").and_then(Json::as_str).filter(|folder| folder.len() > 1).map(str::to_owned))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// What the keeper hears of one caller that says `second` after the answer, and then leaves or, with
    /// `is_staying`, stays.
    fn heard(second: &'static [u8], is_staying: bool) -> (Vec<u8>, String) {
        let runtime = tokio::runtime::Builder::new_current_thread().enable_all().build().expect("a runtime");
        runtime.block_on(async {
            let (ours, theirs) = UnixStream::pair().expect("a pair");
            let (tell, mut events) = mpsc::channel(4);
            let limit = Duration::from_millis(if is_staying { 50 } else { 30_000 });
            let served = tokio::spawn(async move { serve(&ours, &tell, limit).await });
            send(&theirs, b"{\"app\":\"org.a\",\"uris\":[\"file:///x\"]}\n").await.expect("asked");
            let Some(Event::Hold { app, uris, answer, .. }) = events.recv().await else { panic!("no hold") };
            assert_eq!((app.as_deref(), uris.as_slice()), (Some("org.a"), ["file:///x".to_owned()].as_slice()));
            let _ = answer.send(Held { ticket: 7, words: vec!["held"], closed: Vec::new() });
            let reply = read_until(&theirs, &mut Vec::new(), b'\n').await.expect("an answer");
            send(&theirs, second).await.expect("said");
            let _stays = is_staying.then_some(&theirs);
            if !is_staying {
                drop(theirs);
            }
            let said = match timeout(Duration::from_secs(5), events.recv()).await {
                Ok(Some(Event::Handed(7, units))) => format!("handed {units:?}"),
                Ok(Some(Event::Left(7))) => "left".to_owned(),
                _ => "nothing".to_owned(),
            };
            served.await.expect("served");
            (reply, said)
        })
    }

    #[test]
    fn a_process_has_its_part_of_the_places_and_gives_them_back() {
        let places = Places::default();
        let take = |process| (0..16).filter_map(|_| places.take(process)).collect::<Vec<_>>();
        let mut one = take(1);
        assert_eq!(one.len(), CONNECTIONS_OF_ONE);
        let others = [take(2), take(3), take(4)];
        assert!(others.iter().all(|other| other.len() == CONNECTIONS_OF_ONE), "beside one that has all it may");
        assert!(places.take(5).is_none(), "in all");
        one.pop();
        assert!(places.take(5).is_some() && places.take(1).is_some());
        drop((one, others));
        assert!(places.held().is_empty());
    }

    #[test]
    fn the_process_that_connected_is_known() {
        let runtime = tokio::runtime::Builder::new_current_thread().enable_all().build().expect("a runtime");
        let (ours, _theirs) = runtime.block_on(async { UnixStream::pair() }).expect("a pair");
        assert_eq!(process_of(&ours).map(i32::unsigned_abs), Some(std::process::id()));
    }

    #[test]
    fn a_caller_is_answered_and_its_end_is_heard() {
        // Gone without a word: the files may have gone.
        assert_eq!(heard(b"", false), (br#"{"paths":["held"]}"#.to_vec(), "handed []".to_owned()));
        assert_eq!(heard(b"{\"left\":true}\n", false).1, "left");
        assert_eq!(heard(b"{\"handed\":[\"app-x@1.service\"]}\n", false).1, r#"handed ["app-x@1.service"]"#);
        // One that stays and says nothing is not waited for without end.
        assert_eq!(heard(b"", true).1, "handed []");
    }

    #[test]
    fn an_address_moves_with_its_volume_and_never_climbs() {
        assert_eq!(moved("file:///m/old/a%20b", "/m/old", "/m/new one").as_deref(), Some("file:///m/new%20one/a%20b"));
        assert_eq!(moved("file:///m/older/a", "/m/old", "/m/new").as_deref(), Some("file:///m/older/a"));
        assert_eq!(moved("file:///m/old/a/%2E%2E/b", "/m/old", "/m/new"), None);
    }

    /// A folder of its own with a volume `volume` in it, which holds `a`, and `out`, a link to a file beside it.
    fn volume(name: &str) -> PathBuf {
        let root = std::env::temp_dir().join(format!("rouge-portal-hand-{}-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(root.join("volume")).expect("a folder");
        std::fs::write(root.join("volume/a"), "x").expect("a file");
        std::fs::write(root.join("beside"), "x").expect("a file");
        std::os::unix::fs::symlink(root.join("beside"), root.join("volume/out")).expect("a link");
        root
    }

    #[test]
    fn what_was_chosen_must_still_be_in_the_volume() {
        let root = volume("in");
        let folder = root.join("volume");
        assert!(lies_in(&folder.join("a"), &folder, false));
        assert!(!lies_in(&folder.join("out"), &folder, false));
        assert!(!lies_in(&folder.join("none"), &folder, false));
        assert!(lies_in(&folder.join("none"), &folder, true));
        let _ = std::fs::remove_dir_all(root);
    }

    /// Our dialog's choice of `a`, on a volume that had closed; `words`: what the keeper says of each
    /// opening, in turn. What it came to, how often the volume was opened, and what was said last.
    fn chosen_again(name: &str, words: &'static [&'static str]) -> (bool, usize, bool) {
        let root = volume(name);
        let runtime = tokio::runtime::Builder::new_current_thread().enable_all().build().expect("a runtime");
        let came = runtime.block_on(async {
            let socket = root.join("disks");
            let service = tokio::net::UnixListener::bind(&socket).expect("a socket");
            let folder = root.join("volume").to_str().expect("a text").to_owned();
            let opened = Arc::new(std::sync::atomic::AtomicUsize::new(0));
            let count = opened.clone();
            tokio::spawn(async move {
                while let Ok((caller, _)) = service.accept().await {
                    count.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
                    let _ = read_until(&caller, &mut Vec::new(), 0).await;
                    let mut answer = json!({ "parameters": { "opening": 2, "folder": folder } }).to_string().into_bytes();
                    answer.push(0);
                    let _ = send(&caller, &answer).await;
                }
            });
            let (tell, mut events) = mpsc::channel(8);
            let keeper = tokio::spawn(async move {
                let mut said = words.iter();
                let mut is_left = false;
                while let Some(event) = events.recv().await {
                    match event {
                        Event::Hold { opened: None, answer, .. } => {
                            drop(answer.send(Held { ticket: 3, words: vec!["closed"], closed: vec![("a-p1".into(), "/before".into())] }));
                        }
                        Event::Hold { answer, .. } => drop(answer.send(Held { ticket: 3, words: vec![said.next().copied().unwrap_or("closed")], closed: Vec::new() })),
                        Event::Left(3) => is_left = true,
                        _ => {}
                    }
                }
                is_left
            });
            let chosen = hold_chosen(tell, socket, "org.a".into(), vec!["file:///before/a".into()], false).await;
            let is_there = chosen.is_some_and(|(uris, ticket)| ticket == Some(3) && uris[0].ends_with("/volume/a"));
            (is_there, opened.load(std::sync::atomic::Ordering::SeqCst), keeper.await.expect("the keeper"))
        });
        let _ = std::fs::remove_dir_all(root);
        came
    }

    #[test]
    fn a_volume_that_closed_is_opened_again_and_held_before_anything_else() {
        assert_eq!(chosen_again("once", &["held"]), (true, 1, false));
        assert_eq!(chosen_again("twice", &["closed", "held"]), (true, 2, false));
        // Then it could not be done, and nothing stays held.
        assert_eq!(chosen_again("never", &["closed", "closed", "held"]), (false, 2, true));
    }
}
