//! `context-check SOCKET PROGRAM [ARG...]`: runs PROGRAM only if the Wayland
//! connection at SOCKET is an app's own security context (os/docs/x11-apps.md).
//! The unit of an app's X server starts the server through it. It takes its
//! place (exec), so that the listening socket the unit was handed goes on to
//! the server. It is one command and not an `ExecStartPre=` of the unit: in a
//! person's service manager a second command of a unit does not get the unit's
//! network and IPC namespaces (seen; systemd then goes on without them).
//!
//! The compositor offers `wp_security_context_manager_v1` to every program
//! outside a sandbox and to no app (desktop/compositor, globals.rs). So a
//! connection that is offered it is the person's own, not an app's: the
//! session's socket given by mistake, for one. An X server there would make
//! an X11 app one of the person's own programs.

use std::{
    io::{self, Read, Write},
    os::unix::{net::UnixStream, process::CommandExt},
    process::{Command, ExitCode},
    time::{Duration, Instant},
};

const REGISTRY: u32 = 2;
const CALLBACK: u32 = 3;
/// The longest wait for the compositor's whole answer.
const WAIT: Duration = Duration::from_secs(5);
/// More than any compositor says before it answers a sync.
const MOST: usize = 256 * 1024;

fn main() -> ExitCode {
    let mut args = std::env::args_os().skip(1);
    let (Some(path), Some(program)) = (args.next(), args.next()) else {
        eprintln!("usage: context-check SOCKET PROGRAM [ARG...]");
        return ExitCode::from(2);
    };
    let why = match UnixStream::connect(&path).and_then(globals) {
        Ok(names) => match judge(&names) {
            Ok(()) => format!("cannot run it: {}", Command::new(&program).args(args).exec()),
            Err(why) => why.to_owned(),
        },
        Err(e) => format!("cannot ask the compositor: {e}"),
    };
    eprintln!("context-check: {why}: no X server");
    ExitCode::FAILURE
}

/// An app's connection is offered what a window is made of, and not the means
/// to make a sandbox.
fn judge(globals: &[String]) -> Result<(), &'static str> {
    let has = |name| globals.iter().any(|g| g == name);
    if has("wp_security_context_manager_v1") {
        Err("the connection is no app's security context")
    } else if !has("wl_compositor") {
        Err("the compositor offers no wl_compositor")
    } else {
        Ok(())
    }
}

/// The names of the globals on a new connection: `wl_display.get_registry`
/// and `wl_display.sync`, then every event up to the sync's answer.
fn globals(mut s: UnixStream) -> io::Result<Vec<String>> {
    s.set_write_timeout(Some(WAIT))?;
    let mut hello = Vec::new();
    for (opcode, new_id) in [(1u32, REGISTRY), (0, CALLBACK)] {
        // To object 1, 12 bytes long.
        for word in [1, (12 << 16) | opcode, new_id] {
            hello.extend_from_slice(&word.to_ne_bytes());
        }
    }
    s.write_all(&hello)?;
    let end = Instant::now() + WAIT;
    let (mut buf, mut names, mut read) = (Vec::new(), Vec::new(), 0);
    loop {
        let left = end.saturating_duration_since(Instant::now());
        if left.is_zero() || read > MOST {
            return Err(io::Error::other("no end to its answer"));
        }
        s.set_read_timeout(Some(left))?;
        let mut chunk = [0; 4096];
        let n = s.read(&mut chunk)?;
        if n == 0 {
            return Err(io::Error::other("it closed the connection"));
        }
        read += n;
        buf.extend_from_slice(&chunk[..n]);
        while let Some((object, opcode, body, size)) = message(&buf)? {
            match (object, opcode) {
                (CALLBACK, 0) => return Ok(names),
                (REGISTRY, 0) => names.push(interface(body)?),
                (1, 0) => return Err(io::Error::other("it answered with an error")),
                _ => {}
            }
            buf.drain(..size);
        }
    }
}

fn word(b: &[u8], at: usize) -> Option<u32> {
    Some(u32::from_ne_bytes(b.get(at..at + 4)?.try_into().ok()?))
}

/// The first whole message: its object, opcode, arguments and length.
fn message(buf: &[u8]) -> io::Result<Option<(u32, u32, &[u8], usize)>> {
    let (Some(object), Some(second)) = (word(buf, 0), word(buf, 4)) else {
        return Ok(None);
    };
    let size = (second >> 16) as usize;
    if size < 8 || size % 4 != 0 {
        return Err(io::Error::other("a message of no length"));
    }
    Ok(buf.get(8..size).map(|body| (object, second & 0xffff, body, size)))
}

/// `wl_registry.global`: a number, a string (its length counts the NUL) and a
/// version.
fn interface(body: &[u8]) -> io::Result<String> {
    word(body, 4)
        .and_then(|len| body.get(8..8 + (len as usize).checked_sub(1)?))
        .and_then(|name| String::from_utf8(name.to_vec()).ok())
        .ok_or_else(|| io::Error::other("a global with no name"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::unix::net::UnixStream;

    fn event(object: u32, opcode: u32, body: &[u8]) -> Vec<u8> {
        let size = 8 + body.len() as u32;
        let mut e = [object.to_ne_bytes(), ((size << 16) | opcode).to_ne_bytes()].concat();
        e.extend_from_slice(body);
        e
    }

    fn global(name: &str) -> Vec<u8> {
        let mut text = name.as_bytes().to_vec();
        text.push(0);
        let len = text.len() as u32;
        text.resize(text.len().next_multiple_of(4), 0);
        let mut body = [7u32.to_ne_bytes(), len.to_ne_bytes()].concat();
        body.extend(text);
        body.extend(1u32.to_ne_bytes());
        event(REGISTRY, 0, &body)
    }

    fn asked(answer: Vec<u8>) -> io::Result<Vec<String>> {
        let (ours, mut theirs) = UnixStream::pair().unwrap();
        theirs.write_all(&answer).unwrap();
        theirs.shutdown(std::net::Shutdown::Write).unwrap();
        globals(ours)
    }

    #[test]
    fn an_apps_connection_passes_and_the_persons_does_not() {
        let done = event(CALLBACK, 0, &1u32.to_ne_bytes());
        let app = [global("wl_compositor"), global("xdg_wm_base"), done.clone()].concat();
        assert_eq!(judge(&asked(app).unwrap()), Ok(()));
        let person = [global("wl_compositor"), global("wp_security_context_manager_v1"), done.clone()].concat();
        assert!(judge(&asked(person).unwrap()).is_err());
        assert!(judge(&asked(done).unwrap()).is_err());
    }

    #[test]
    fn an_answer_that_is_cut_short_or_broken_is_refused() {
        assert!(asked(global("wl_compositor")).is_err());
        assert!(asked(vec![0; 8]).is_err());
        assert!(asked(event(1, 0, &[0; 12])).is_err());
    }
}
