//! Telling the memory guard (os/memory-guard) that a person is signing out:
//! it thaws what it paused of theirs, so that their programs can end and
//! their service manager takes orders again, and leaves them alone. A guard
//! that does not answer or says no holds up nothing. Where there is no
//! socket, pausing is off and there is nothing to tell.

use serde_json::{json, Value};
use std::io::{BufRead, BufReader, Read, Write};
use std::os::unix::net::UnixStream;
use std::time::Duration;

const SOCKET: &str = "/run/rouge/memory-accounts";
/// For everything, connecting included.
const WAIT: Duration = Duration::from_secs(1);

pub fn release(uid: u32) {
    if let Err(e) = release_at(SOCKET, uid, WAIT) {
        rouge_peer::log!("uid {uid}: the memory guard was not told of the sign-out: {e}");
    }
}

fn release_at(socket: &str, uid: u32, wait: Duration) -> Result<(), String> {
    let (done, answered) = std::sync::mpsc::channel();
    let socket = socket.to_string();
    // On a thread of its own: connecting has no time limit of its own, and
    // the caller stops waiting whatever the thread is at.
    std::thread::Builder::new()
        .spawn(move || {
            let _ = done.send(ask(&socket, uid, wait));
        })
        .map_err(|e| e.to_string())?;
    answered.recv_timeout(wait).unwrap_or_else(|_| Err("no answer in time".into()))
}

fn ask(socket: &str, uid: u32, wait: Duration) -> Result<(), String> {
    // This thread's own limit may end just before its caller's.
    let io = |e: std::io::Error| match e.kind() {
        std::io::ErrorKind::WouldBlock | std::io::ErrorKind::TimedOut => "no answer in time".to_string(),
        _ => e.to_string(),
    };
    let mut s = match UnixStream::connect(socket) {
        Ok(s) => s,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(()),
        Err(e) => return Err(io(e)),
    };
    s.set_read_timeout(Some(wait)).map_err(io)?;
    s.set_write_timeout(Some(wait)).map_err(io)?;
    let call = json!({"method": "com.rougeos.MemoryGuard.Release", "parameters": {"uid": uid}});
    s.write_all(format!("{call}\0").as_bytes()).map_err(io)?;
    let mut answer = Vec::new();
    BufReader::new(s.take(4096)).read_until(0, &mut answer).map_err(io)?;
    let answer: Value = answer.strip_suffix(&[0]).and_then(|a| serde_json::from_slice(a).ok()).ok_or("it closed without an answer")?;
    match answer.get("error") {
        None => Ok(()),
        Some(e) => Err(format!("it answered {e}")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::unix::net::UnixListener;
    use std::time::Instant;

    #[test]
    fn one_call_and_never_longer_than_its_wait() {
        let path = std::env::temp_dir().join(format!("guard-{}", std::process::id()));
        let path = path.to_str().unwrap();
        let _ = std::fs::remove_file(path);
        let wait = Duration::from_millis(500);
        assert_eq!(release_at(path, 1000, wait), Ok(()), "no socket: nothing to tell, nothing to say");
        let listener = UnixListener::bind(path).unwrap();
        // Nobody takes the call.
        let began = Instant::now();
        assert_eq!(release_at(path, 1000, wait), Err("no answer in time".into()));
        // Bounded; how closely is not asked of a machine that builds an image.
        assert!(began.elapsed() < wait * 20);
        drop(listener);
        std::fs::remove_file(path).unwrap();
        let listener = UnixListener::bind(path).unwrap();
        let guard = std::thread::spawn(move || {
            let mut heard = Vec::new();
            for reply in [&b"{\"parameters\":{}}\0"[..], b"{\"error\":\"x.NotAllowed\",\"parameters\":{}}\0"] {
                let (s, _) = listener.accept().unwrap();
                let mut call = Vec::new();
                BufReader::new(&s).read_until(0, &mut call).unwrap();
                (&s).write_all(reply).unwrap();
                heard.push(String::from_utf8(call).unwrap());
            }
            heard
        });
        assert_eq!(release_at(path, 1000, wait), Ok(()));
        assert!(release_at(path, 1001, wait).unwrap_err().contains("NotAllowed"));
        let heard = guard.join().unwrap();
        assert_eq!(heard[0], "{\"method\":\"com.rougeos.MemoryGuard.Release\",\"parameters\":{\"uid\":1000}}\0");
        std::fs::remove_file(path).unwrap();
    }
}
