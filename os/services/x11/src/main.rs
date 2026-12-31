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

/// `eprintln!` that drops a line it cannot write: whoever reads our log can be gone before us, and
/// `eprintln!` panics then, which ends the program where it stands (task T1988).
macro_rules! log {
    ($($line:tt)*) => {{
        use ::std::io::Write as _;
        let _ = ::std::writeln!(::std::io::stderr(), $($line)*);
    }};
}

use std::{
    io::{self, Read, Write},
    os::unix::{net::UnixStream, process::CommandExt},
    process::{Command, ExitCode},
    sync::mpsc,
    thread,
    time::Duration,
};

const REGISTRY: u32 = 2;
const CALLBACK: u32 = 3;
/// One limit for the whole question: connecting, writing and reading.
const WAIT: Duration = Duration::from_secs(5);
/// More than any compositor says before it answers a sync.
const MOST: usize = 256 * 1024;
/// The globals that make a sandbox, of any version: an app is offered none.
const MAKES_SANDBOXES: &str = "wp_security_context_manager_";

fn main() -> ExitCode {
    let mut args = std::env::args_os().skip(1);
    let (Some(path), Some(program)) = (args.next(), args.next()) else {
        log!("usage: context-check SOCKET PROGRAM [ARG...]");
        return ExitCode::from(2);
    };
    let why = match within(WAIT, move || UnixStream::connect(&path).and_then(globals)) {
        Ok(names) => match judge(&names) {
            Ok(()) => format!("cannot run it: {}", Command::new(&program).args(args).exec()),
            Err(why) => why.to_owned(),
        },
        Err(e) => format!("cannot ask the compositor: {e}"),
    };
    log!("context-check: {why}: no X server");
    ExitCode::FAILURE
}

/// What `question` answers, if it does within `limit`. A thread that is still
/// waiting then ends with the program.
fn within<T: Send + 'static>(
    limit: Duration,
    question: impl FnOnce() -> io::Result<T> + Send + 'static,
) -> io::Result<T> {
    let (tell, told) = mpsc::channel();
    thread::spawn(move || tell.send(question()));
    told.recv_timeout(limit)
        .map_err(|_| io::Error::other("no answer in time"))?
}

/// An app's connection is offered what a window is made of, and not the means
/// to make a sandbox.
fn judge(globals: &[String]) -> Result<(), &'static str> {
    if globals.iter().any(|g| g.starts_with(MAKES_SANDBOXES)) {
        Err("the connection is no app's security context")
    } else if !globals.iter().any(|g| g == "wl_compositor") {
        Err("the compositor offers no wl_compositor")
    } else {
        Ok(())
    }
}

/// The names of the globals on a new connection: `wl_display.get_registry`
/// and `wl_display.sync`, then every event up to the sync's answer.
fn globals(mut s: impl Read + Write) -> io::Result<Vec<String>> {
    let mut hello = Vec::new();
    for (opcode, new_id) in [(1u32, REGISTRY), (0, CALLBACK)] {
        // To object 1, 12 bytes long.
        for word in [1, (12 << 16) | opcode, new_id] {
            hello.extend_from_slice(&word.to_ne_bytes());
        }
    }
    s.write_all(&hello)?;
    let (mut buf, mut names, mut read) = (Vec::new(), Vec::new(), 0);
    loop {
        let mut chunk = [0; 4096];
        let room = chunk.len().min(MOST - read);
        if room == 0 {
            return Err(io::Error::other("no end to its answer"));
        }
        let n = match s.read(&mut chunk[..room]) {
            Err(e) if e.kind() == io::ErrorKind::Interrupted => continue,
            read => read?,
        };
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

/// `wl_registry.global`: a number, a string and a version. The string is its
/// length, which counts the zero byte that ends it, then its bytes, filled up
/// to four. The message is exactly that long: a program that reads the name as
/// C does must read the name that was judged.
fn interface(body: &[u8]) -> io::Result<String> {
    let name = || {
        let len = usize::try_from(word(body, 4)?).ok()?;
        let whole = len.checked_next_multiple_of(4)?.checked_add(12)?;
        if body.len() != whole {
            return None;
        }
        let (last, name) = body.get(8..8usize.checked_add(len)?)?.split_last()?;
        if *last != 0 || name.contains(&0) {
            return None;
        }
        String::from_utf8(name.to_vec()).ok()
    };
    name().ok_or_else(|| io::Error::other("a global with no proper name"))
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

    /// A global's message with this length word and these string bytes.
    fn odd(len: u32, text: &[u8]) -> io::Result<String> {
        let mut body = [7u32.to_ne_bytes(), len.to_ne_bytes()].concat();
        body.extend_from_slice(text);
        body.extend(1u32.to_ne_bytes());
        interface(&body)
    }

    #[test]
    fn a_name_is_exactly_as_long_as_it_says() {
        assert_eq!(odd(3, b"wl\0\0").unwrap(), "wl");
        // Shorter and longer than the message.
        assert!(odd(3, b"wl\0\0\0\0\0\0").is_err());
        assert!(odd(9, b"wl\0\0").is_err());
        assert!(odd(0, b"").is_err());
    }

    #[test]
    fn a_name_ends_in_a_zero_byte_and_holds_no_other() {
        assert!(odd(4, b"wlxx").is_err());
        assert!(odd(5, b"wl\0x\0\0\0\0").is_err());
        assert!(odd(4, b"wl\0\0").is_err());
    }

    #[test]
    fn a_length_that_overflows_is_refused() {
        for len in [u32::MAX, u32::MAX - 3, u32::MAX - 11] {
            assert!(odd(len, b"wl\0\0").is_err());
        }
        assert!(interface(&[]).is_err());
    }

    #[test]
    fn a_later_version_of_the_sandbox_maker_is_refused_too() {
        let names = ["wl_compositor".to_owned(), "wp_security_context_manager_v2".to_owned()];
        assert!(judge(&names).is_err());
    }

    #[test]
    fn no_more_than_the_limit_is_read() {
        let (ours, mut theirs) = UnixStream::pair().unwrap();
        let mut answer = Vec::new();
        while answer.len() <= MOST {
            answer.extend(event(9, 0, &[0; 1000]));
        }
        answer.extend(event(CALLBACK, 0, &1u32.to_ne_bytes()));
        let writer = thread::spawn(move || {
            let _ = theirs.write_all(&answer);
            theirs
        });
        let e = globals(ours).unwrap_err();
        assert_eq!(e.to_string(), "no end to its answer");
        writer.join().unwrap();
    }

    /// A connection whose first read a signal interrupts.
    struct Interrupted(UnixStream, bool);

    impl Read for Interrupted {
        fn read(&mut self, b: &mut [u8]) -> io::Result<usize> {
            if std::mem::take(&mut self.1) {
                return Err(io::ErrorKind::Interrupted.into());
            }
            self.0.read(b)
        }
    }

    impl Write for Interrupted {
        fn write(&mut self, b: &[u8]) -> io::Result<usize> {
            self.0.write(b)
        }

        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }

    #[test]
    fn a_read_that_a_signal_interrupts_is_made_again() {
        let (ours, mut theirs) = UnixStream::pair().unwrap();
        theirs.write_all(&event(CALLBACK, 0, &1u32.to_ne_bytes())).unwrap();
        assert_eq!(globals(Interrupted(ours, true)).unwrap(), Vec::<String>::new());
    }

    #[test]
    fn a_compositor_that_says_nothing_is_not_waited_for() {
        let (ours, _theirs) = UnixStream::pair().unwrap();
        let e = within(Duration::from_millis(100), move || globals(ours)).unwrap_err();
        assert_eq!(e.to_string(), "no answer in time");
    }
}
