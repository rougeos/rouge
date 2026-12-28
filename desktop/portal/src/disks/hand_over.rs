//! A file on its way to an app (T2325): Kit asks on a socket of ours before it hands a file over, and
//! our file dialog asks before it answers. A volume is held from then, so that it cannot be closed
//! between the two.
//!
//! The caller sends one line, `{"app":"ID","uris":[…]}`, and is answered `{"paths":[…]}`: `held`,
//! `closed` (it was on a volume that is not open any more) or `other`, one for each. The hold stands
//! while the connection is open. A line `{"handed":["UNIT",…]}` passes it on to the app; an end
//! without one lets go.
use std::ffi::OsString;
use std::io;
use std::os::fd::AsFd;
use std::os::unix::ffi::OsStringExt;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use serde_json::{Value as Json, json};
use tokio::net::{UnixListener, UnixStream};
use tokio::sync::{Semaphore, mpsc, oneshot};
use tokio::time::{sleep, timeout};

use super::Event;

/// The longest line that is read: 256 files with long addresses.
const LONGEST: usize = 1 << 20;
/// A caller says what it wants at once.
const PATIENCE: Duration = Duration::from_secs(2);
/// How many are answered at the same time.
const CONNECTIONS: usize = 16;
/// After an error of the socket's own.
const PAUSE: Duration = Duration::from_secs(1);
/// How long the disk service has to open a volume (its interface file: "wait 40").
const OPEN: Duration = Duration::from_secs(40);
const MOST_URIS: usize = 1024;

/// Waits for callers, for ever. `limit`: how long a caller that says nothing more is waited for.
pub async fn listen(listener: UnixListener, tell: mpsc::Sender<Event>, limit: Duration) {
    let slots = Arc::new(Semaphore::new(CONNECTIONS));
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
        let Ok(slot) = slots.clone().try_acquire_owned() else { continue };
        let tell = tell.clone();
        tokio::spawn(async move {
            serve(&stream, &tell, limit).await;
            drop(slot);
        });
    }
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
    let Some(app) = call.get("app").and_then(Json::as_str) else { return };
    if uris.len() > MOST_URIS {
        return;
    }
    let (answer, answered) = oneshot::channel();
    if tell.send(Event::Hold { app: app.to_owned(), uris, answer }).await.is_err() {
        return;
    }
    let Ok((ticket, words)) = answered.await else { return };
    let mut reply = json!({ "paths": words }).to_string().into_bytes();
    reply.push(b'\n');
    let handed = match send(stream, &reply).await {
        Ok(()) => timeout(limit, read_until(stream, &mut left, b'\n')).await.ok().flatten(),
        Err(_) => None,
    };
    let units = handed.and_then(|line| serde_json::from_slice::<Json>(&line).ok()).and_then(|line| line.get("handed").map(texts));
    let _ = tell.send(match units {
        Some(units) => Event::Handed(ticket, units),
        None => Event::Left(ticket),
    })
    .await;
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

/// What the keeper says of the files that our dialog is about to answer with.
pub enum Chosen {
    Held,
    /// These volumes were closed since: each one's id, and the folder it had.
    Closed(Vec<(String, String)>),
}

/// Has what our dialog is about to answer with held before the app has it. A volume that was closed
/// meanwhile is opened again, for the person has made the choice, and its files are answered where they
/// are now. None: that could not be done.
pub async fn hold_chosen(tell: mpsc::Sender<Event>, disks: PathBuf, app: String, uris: Vec<String>) -> Option<Vec<String>> {
    let ask = async |uris: &[String], opened: Vec<(String, String)>| {
        let (answer, answered) = oneshot::channel();
        tell.send(Event::Chose { app: app.clone(), uris: uris.to_vec(), opened, answer }).await.ok()?;
        answered.await.ok()
    };
    // Without a keeper there is nothing to hold, and the choice is the person's all the same.
    let Some(Chosen::Closed(volumes)) = ask(&uris, Vec::new()).await else { return Some(uris) };
    let mut uris = uris;
    let mut opened = Vec::new();
    for (volume, before) in volumes {
        let folder = timeout(OPEN, open_again(&disks, &volume)).await.ok()?.ok()??;
        uris = uris.iter().map(|uri| moved(uri, &before, &folder)).collect();
        opened.push((volume, folder));
    }
    // What was chosen is found again by its place in the volume.
    let paths: Vec<_> = uris.iter().map(|uri| PathBuf::from(OsString::from_vec(super::path_of(uri)))).collect();
    let are_there = tokio::task::spawn_blocking(move || paths.iter().all(|path| path.exists())).await.unwrap_or(false);
    if !are_there {
        return None;
    }
    ask(&uris, opened).await;
    Some(uris)
}

/// The address of the same place in the volume, which was in `before` and is in `now`.
pub(super) fn moved(uri: &str, before: &str, now: &str) -> String {
    let path = super::path_of(uri);
    let Some(rest) = path.strip_prefix(before.as_bytes()).filter(|rest| rest.is_empty() || rest.starts_with(b"/")) else { return uri.to_owned() };
    super::uri_of(&[now.as_bytes(), rest].concat())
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

    /// What the keeper hears of one caller that says `second` after the answer, and then leaves.
    fn heard(second: &'static [u8]) -> (Vec<u8>, String) {
        let runtime = tokio::runtime::Builder::new_current_thread().enable_all().build().expect("a runtime");
        runtime.block_on(async {
            let (ours, theirs) = UnixStream::pair().expect("a pair");
            let (tell, mut events) = mpsc::channel(4);
            let served = tokio::spawn(async move { serve(&ours, &tell, Duration::from_secs(30)).await });
            send(&theirs, b"{\"app\":\"org.a\",\"uris\":[\"file:///x\"]}\n").await.expect("asked");
            let Some(Event::Hold { app, uris, answer }) = events.recv().await else { panic!("no hold") };
            assert_eq!((app.as_str(), uris.as_slice()), ("org.a", ["file:///x".to_owned()].as_slice()));
            let _ = answer.send((7, vec!["held"]));
            let reply = read_until(&theirs, &mut Vec::new(), b'\n').await.expect("an answer");
            send(&theirs, second).await.expect("said");
            drop(theirs);
            let said = match events.recv().await {
                Some(Event::Handed(7, units)) => format!("handed {units:?}"),
                Some(Event::Left(7)) => "left".to_owned(),
                _ => "something else".to_owned(),
            };
            served.await.expect("served");
            (reply, said)
        })
    }

    #[test]
    fn a_caller_is_answered_and_its_end_is_heard() {
        assert_eq!(heard(b""), (br#"{"paths":["held"]}"#.to_vec(), "left".to_owned()));
        assert_eq!(heard(b"{\"handed\":[\"app-x@1.service\"]}\n").1, r#"handed ["app-x@1.service"]"#);
    }
}
