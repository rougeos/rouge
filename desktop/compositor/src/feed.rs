//! The focused window, for the shell's pieces that ask for it (T431): what
//! a menu bar needs to name the app in front.
//!
//! - **Who gets it**: a piece of the shell (shell.rs) whose file says
//!   `feed = yes` (pieces.rs), and nothing else: not a piece without it,
//!   not a `--shell` command (it has no file to ask in), never a client. At
//!   the piece's start the compositor makes a socket pair, keeps one end,
//!   and hands the other to the child as an inherited descriptor, its number
//!   in `ROUGE_SHELL_FEED`, beside `WAYLAND_SOCKET`. There is no path on
//!   disk and nothing to connect to: an app has no way to ask for it.
//!   Decided by how the process was started, never by what a client says it
//!   is. The piece's launcher marks the descriptor close-on-exec and removes
//!   the variable before any of the piece's own code runs, so that a child
//!   the piece starts (an app it opens) has neither (kit's `launch.mjs`).
//! - **What it says**: lines of JSON, one object a line. First
//!   `{"feed":1}`, the feed's version; then the state now; then one line at
//!   each change:
//!   `{"focus":{"app_id":"…","title":"…"}}`, or `{"focus":null}` when no
//!   window has the focus. The window is the toplevel the keyboard is on (a
//!   popup or a subsurface is its window's); a layer surface that takes the
//!   keyboard (the shell's own) changes nothing; a window unmapped or gone
//!   is no longer the focus. A reader ignores keys it does not know: later
//!   lines may carry more.
//! - **The strings are claims**: an app id and a title are what a client
//!   says, not who it is. Control characters (C0 and C1), the line and
//!   paragraph separators and the explicit bidirectional controls (U+202A
//!   to U+202E, U+2066 to U+2069) are taken out, then the strings are cut
//!   (512 and 255 characters).
//! - **One line a change of what a bar shows**: two different windows with
//!   the same app id and title, one after the other, are no line, nor is a
//!   change past the cuts. If a piece ever needs the window's identity, that
//!   is a new key, not this one. A change is sent from the loop's idle, so
//!   a client that sets its title ten thousand times costs one line a turn
//!   of the loop; a window without the focus costs none.
//! - **A reader that does not keep up** holds nothing back: nothing is
//!   written blocking. What the compositor keeps for a piece is at most the
//!   rest of the line being sent (at the start, the version line) and, after
//!   it, the latest state not yet started: a newer one replaces it, and one
//!   that is the line the piece was last given (sent, or being sent) is
//!   dropped, so a piece never reads the same state twice in a row. The
//!   socket's own buffer holds what it already took. A piece whose end is
//!   closed is dropped; a write never raises SIGPIPE. The piece cannot write
//!   to it (its side is shut for writing).
//! - **A lock screen, later**: while one is up, the feed says
//!   `{"focus":null}` and sends no title. (There is no lock yet.)
//! - **Its limit**: a piece runs as the person's user, so another process of
//!   the same user that can inspect it (ptrace, its descriptors under /proc)
//!   could read the feed through it, as it could the piece's display
//!   connection.

use std::{
    collections::HashMap,
    io::{ErrorKind, Write},
    net::Shutdown,
    os::{
        fd::{AsRawFd, OwnedFd},
        unix::net::UnixStream,
    },
};

use smithay::{
    reexports::{
        calloop::{Interest, Mode, PostAction, RegistrationToken, generic::Generic},
        wayland_server::{Resource, protocol::wl_surface::WlSurface},
    },
    wayland::{
        compositor::{get_parent, with_states},
        shell::xdg::XdgToplevelSurfaceData,
    },
};

use crate::state::Comp;

/// The environment variable that names the piece's descriptor.
pub const ENV: &str = "ROUGE_SHELL_FEED";
/// The feed's version, its first line.
pub const VERSION: u32 = 1;
/// The longest title and app id sent, in characters (a client's are not
/// bounded otherwise).
const TITLE_MAX: usize = 512;
const APP_ID_MAX: usize = 255;

#[derive(Default)]
pub struct Feed {
    /// Each piece's end, by its index in `Comp::shell` (a list that never
    /// changes once the compositor runs).
    conns: HashMap<usize, Conn>,
    /// The toplevel surface with the keyboard; None: no window has it.
    focus: Option<WlSurface>,
    /// A change waits for the loop's idle.
    dirty: bool,
    /// The state lines built, for the control socket's `feed`.
    built: u64,
}

struct Conn {
    stream: UnixStream,
    queue: Queue,
    /// Waiting for the socket to take more: while it is set, nothing is
    /// written but from it.
    watch: Option<RegistrationToken>,
    /// Which start of the piece it belongs to.
    generation: u64,
}

/// What waits for one piece: the rest of the line being sent, and the
/// latest state not yet started.
#[derive(Debug)]
struct Queue {
    /// The rest of the line being sent: a byte of it has gone (or it is the
    /// version line, which always goes whole).
    out: Vec<u8>,
    /// The state to send next, not one byte of it gone: only the latest.
    pending: Option<String>,
    /// The state line last started (sent, or being sent).
    started: String,
}

impl Queue {
    /// The version line, then `state`.
    fn new(state: String) -> Self {
        Queue { out: format!("{{\"feed\":{VERSION}}}\n").into_bytes(), pending: Some(state), started: String::new() }
    }

    /// The state is now `line`: it replaces a state not yet started; the
    /// line last started is not offered again.
    fn offer(&mut self, line: &str) {
        self.pending = (line != self.started).then(|| line.to_string());
    }

    /// Writes what `w` takes now. Ok(true): all sent; Ok(false): `w` is
    /// full; an error: the piece's end is broken.
    fn flush(&mut self, w: &mut impl Write) -> std::io::Result<bool> {
        loop {
            if self.out.is_empty() {
                let Some(line) = self.pending.take() else { return Ok(true) };
                let bytes = format!("{line}\n").into_bytes();
                match w.write(&bytes) {
                    Ok(0) => return Err(ErrorKind::WriteZero.into()),
                    Ok(n) => {
                        self.started = line;
                        self.out = bytes[n..].to_vec();
                    }
                    Err(e) if e.kind() == ErrorKind::WouldBlock => {
                        self.pending = Some(line);
                        return Ok(false);
                    }
                    Err(e) if e.kind() == ErrorKind::Interrupted => self.pending = Some(line),
                    Err(e) => return Err(e),
                }
            } else {
                match w.write(&self.out) {
                    Ok(0) => return Err(ErrorKind::WriteZero.into()),
                    Ok(n) => {
                        self.out.drain(..n);
                    }
                    Err(e) if e.kind() == ErrorKind::WouldBlock => return Ok(false),
                    Err(e) if e.kind() == ErrorKind::Interrupted => {}
                    Err(e) => return Err(e),
                }
            }
        }
    }
}

/// Writes with `send(MSG_NOSIGNAL)`: a piece that closed its end is an
/// error (EPIPE), never SIGPIPE, whatever the process's disposition.
struct Sender<'a>(&'a UnixStream);

impl Write for Sender<'_> {
    fn write(&mut self, b: &[u8]) -> std::io::Result<usize> {
        // SAFETY: a valid descriptor and a buffer of `b.len()` bytes.
        let n = unsafe { libc::send(self.0.as_raw_fd(), b.as_ptr().cast(), b.len(), libc::MSG_NOSIGNAL | libc::MSG_DONTWAIT) };
        if n < 0 { Err(std::io::Error::last_os_error()) } else { Ok(n as usize) }
    }

    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

/// A new pair: our end (non-blocking, never read) and the piece's (which
/// it can only read).
pub fn pair() -> std::io::Result<(UnixStream, OwnedFd)> {
    let (ours, theirs) = UnixStream::pair()?;
    ours.set_nonblocking(true)?;
    ours.shutdown(Shutdown::Read)?;
    theirs.shutdown(Shutdown::Write)?;
    Ok((ours, OwnedFd::from(theirs)))
}

/// What is sent of a client's string: without control characters, line
/// and paragraph separators and explicit bidirectional controls, then cut
/// at `max` characters. Read in place: nothing longer than the cut is
/// copied.
fn clean(s: &str, max: usize) -> String {
    let taken = |c: &char| c.is_control() || matches!(*c, '\u{2028}' | '\u{2029}' | '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}');
    s.chars().filter(|c| !taken(c)).take(max).collect()
}

impl Comp {
    /// A piece's end of the feed, at its start: the version and the state
    /// now are its first lines. An earlier end of the same piece is closed.
    pub fn feed_attach(&mut self, i: usize, generation: u64, stream: UnixStream) {
        self.feed_detach(i);
        let queue = Queue::new(self.feed_line());
        self.feed.conns.insert(i, Conn { stream, queue, watch: None, generation });
        self.feed_flush(i);
    }

    /// The piece's end closed (it stopped, or starts again).
    pub fn feed_detach(&mut self, i: usize) {
        if let Some(c) = self.feed.conns.remove(&i)
            && let Some(t) = c.watch
        {
            self.handle.remove(t);
        }
    }

    /// Every piece's end closed (the compositor's clean exit).
    pub fn feed_detach_all(&mut self) {
        let ids: Vec<usize> = self.feed.conns.keys().copied().collect();
        for i in ids {
            self.feed_detach(i);
        }
    }

    /// For the control socket: the lines built, and the pieces with a feed.
    pub fn feed_report(&self) -> serde_json::Value {
        let mut pieces: Vec<&str> = self.feed.conns.keys().map(|&i| self.shell[i].name()).collect();
        pieces.sort_unstable();
        serde_json::json!({"built": self.feed.built, "pieces": pieces})
    }

    /// The keyboard went to `focused`: the window it belongs to (a popup's
    /// or a subsurface's own) becomes the focus; none clears it; anything
    /// else (a layer surface) leaves it, if it is still a mapped window. A
    /// window that takes the focus when it maps is in the space by then
    /// (state.rs, `map_if_ready`: mapped, then focused, then `feed_sync`).
    pub fn feed_focus(&mut self, focused: Option<&WlSurface>) {
        let now = match focused {
            None => None,
            Some(s) => match self.feed_window_of(s) {
                Some(w) => Some(w),
                None => self.feed.focus.clone().filter(|f| self.feed_is_mapped(f)),
            },
        };
        if now != self.feed.focus {
            self.feed.focus = now;
            self.feed_update();
        }
    }

    /// The focus again from the keyboard's (a window mapped again keeps the
    /// keyboard it had, and no `focus_changed` says so).
    pub fn feed_sync(&mut self) {
        let focused = self.seat.get_keyboard().and_then(|k| k.current_focus());
        self.feed_focus(focused.as_ref());
    }

    /// A window was unmapped or went: if it had the focus, none has it now
    /// (until the keyboard goes elsewhere).
    pub fn feed_gone(&mut self, surface: &WlSurface) {
        if self.feed.focus.as_ref() == Some(surface) {
            self.feed.focus = None;
            self.feed_update();
        }
    }

    /// A window's title or app id changed: a line only if it has the focus.
    pub fn feed_changed(&mut self, surface: &WlSurface) {
        if self.feed.focus.as_ref() == Some(surface) {
            self.feed_update();
        }
    }

    /// The mapped toplevel `s` belongs to: itself, its subsurface's root, or
    /// its popup's.
    fn feed_window_of(&self, s: &WlSurface) -> Option<WlSurface> {
        let mut root = s.clone();
        while let Some(p) = get_parent(&root) {
            root = p;
        }
        if let Some(popup) = self.popups.find_popup(&root) {
            root = smithay::desktop::find_popup_root_surface(&popup).ok()?;
            while let Some(p) = get_parent(&root) {
                root = p;
            }
        }
        self.feed_is_mapped(&root).then_some(root)
    }

    fn feed_is_mapped(&self, s: &WlSurface) -> bool {
        s.is_alive() && self.space.elements().any(|w| w.toplevel().is_some_and(|t| t.wl_surface() == s))
    }

    /// The state may have changed: sent from the loop's idle, once however
    /// many changes come before it.
    fn feed_update(&mut self) {
        if self.feed.conns.is_empty() || self.feed.dirty {
            return;
        }
        self.feed.dirty = true;
        self.handle.insert_idle(|state| state.feed_send());
    }

    /// Offered to every piece, which is sent it if it is not what it was
    /// last given; an end already waiting to be writable is not written to.
    fn feed_send(&mut self) {
        self.feed.dirty = false;
        if self.feed.conns.is_empty() {
            return;
        }
        let line = self.feed_line();
        self.feed.built += 1;
        let ids: Vec<usize> = self.feed.conns.keys().copied().collect();
        for i in ids {
            let Some(c) = self.feed.conns.get_mut(&i) else { continue };
            c.queue.offer(&line);
            if c.watch.is_none() {
                self.feed_flush(i);
            }
        }
    }

    fn feed_line(&self) -> String {
        let focus = self.feed.focus.as_ref().filter(|s| self.feed_is_mapped(s)).and_then(|s| {
            with_states(s, |st| {
                st.data_map.get::<XdgToplevelSurfaceData>().map(|d| {
                    // A lock poisoned by a panic elsewhere is still read: the
                    // compositor does not die for a feed line. Cut in it:
                    // nothing longer is copied.
                    let d = d.lock().unwrap_or_else(|e| e.into_inner());
                    (clean(d.app_id.as_deref().unwrap_or(""), APP_ID_MAX), clean(d.title.as_deref().unwrap_or(""), TITLE_MAX))
                })
            })
        });
        let v = match focus {
            Some((app_id, title)) => serde_json::json!({"focus": {"app_id": app_id, "title": title}}),
            None => serde_json::json!({"focus": null}),
        };
        v.to_string()
    }

    /// Writes what the piece's socket takes now; when it is full, waits for
    /// it to take more, from one watch that stays until it has all; drops
    /// the piece's end on an error.
    fn feed_flush(&mut self, i: usize) {
        let Some(c) = self.feed.conns.get_mut(&i) else { return };
        match c.queue.flush(&mut Sender(&c.stream)) {
            Ok(true) => {}
            Ok(false) => {
                if c.watch.is_none() {
                    self.feed_watch(i);
                }
            }
            // Its end is closed: the piece went, or closed it.
            Err(_) => self.feed_detach(i),
        }
    }

    fn feed_watch(&mut self, i: usize) {
        let Some(c) = self.feed.conns.get(&i) else { return };
        let generation = c.generation;
        // The check's fault (headless test input only): the watch cannot be set.
        let clone = match self.test_fault.as_deref() {
            Some("feed-watch") => Err(std::io::Error::other("test fault")),
            _ => c.stream.try_clone(),
        };
        let t = clone.map_err(|e| e.to_string()).and_then(|fd| {
            self.handle
                .insert_source(Generic::new(fd, Interest::WRITE, Mode::Level), move |_, _, state: &mut Comp| {
                    let Some(c) = state.feed.conns.get_mut(&i).filter(|c| c.generation == generation) else { return Ok(PostAction::Remove) };
                    match c.queue.flush(&mut Sender(&c.stream)) {
                        Ok(false) => Ok(PostAction::Continue),
                        done => {
                            c.watch = None;
                            if done.is_err() {
                                state.feed.conns.remove(&i);
                            }
                            Ok(PostAction::Remove)
                        }
                    }
                })
                .map_err(|e| e.to_string())
        });
        match t {
            Ok(t) => {
                if let Some(c) = self.feed.conns.get_mut(&i) {
                    c.watch = Some(t);
                }
            }
            Err(e) => {
                tracing::warn!("shell process `{}`: its feed of the focused window is closed: it cannot wait for the piece to read ({e})", self.shell[i].name());
                self.feed_detach(i);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn titles_are_cut_at_a_character() {
        assert_eq!(clean("abc", 2), "ab");
        assert_eq!(clean("été", 2), "ét");
        assert_eq!(clean("ab", 5), "ab");
    }

    #[test]
    fn controls_separators_and_bidi_controls_are_taken_out_before_the_cut() {
        assert_eq!(clean("a\u{1}b\u{1b}[31mc\u{7f}d\u{85}e\u{2028}f\u{2029}g", 64), "ab[31mcdefg");
        for c in ['\u{202a}', '\u{202b}', '\u{202c}', '\u{202d}', '\u{202e}', '\u{2066}', '\u{2067}', '\u{2068}', '\u{2069}'] {
            assert_eq!(clean(&format!("x{c}y"), 64), "xy", "{:x}", c as u32);
        }
        // An override at the start of a long title is not left unclosed by the cut.
        let long = format!("\u{202e}{}\u{202c}", "a".repeat(600));
        assert_eq!(clean(&long, 512), "a".repeat(512));
        // Letters of every script stay.
        assert_eq!(clean("Café – 東京 – עברית", 64), "Café – 東京 – עברית");
    }

    #[test]
    fn a_closed_end_is_an_error_never_a_signal() {
        let (ours, theirs) = pair().unwrap();
        drop(theirs);
        // SAFETY: the child calls only signal, send and _exit.
        let pid = unsafe { libc::fork() };
        if pid == 0 {
            unsafe { libc::signal(libc::SIGPIPE, libc::SIG_DFL) };
            let r = Sender(&ours).write(b"x\n");
            unsafe { libc::_exit(if r.is_err() { 0 } else { 1 }) }
        }
        let mut status = 0;
        // SAFETY: our own child.
        unsafe { libc::waitpid(pid, &mut status, 0) };
        assert!(libc::WIFEXITED(status) && libc::WEXITSTATUS(status) == 0, "the child: {status:#x} (signal {})", libc::WTERMSIG(status));
    }

    /// A writer that takes, at each call, what its script says (0: full),
    /// then everything.
    struct Script {
        takes: Vec<usize>,
        got: Vec<u8>,
    }

    impl Write for Script {
        fn write(&mut self, b: &[u8]) -> std::io::Result<usize> {
            let n = if self.takes.is_empty() { b.len() } else { self.takes.remove(0).min(b.len()) };
            if n == 0 {
                return Err(ErrorKind::WouldBlock.into());
            }
            self.got.extend_from_slice(&b[..n]);
            Ok(n)
        }

        fn flush(&mut self) -> std::io::Result<()> {
            Ok(())
        }
    }

    fn lines(w: &Script) -> Vec<String> {
        String::from_utf8_lossy(&w.got).lines().map(str::to_string).collect()
    }

    #[test]
    fn the_state_at_the_start_is_not_sent_again_unchanged() {
        let mut q = Queue::new("S".into());
        let mut w = Script { takes: vec![], got: vec![] };
        assert!(q.flush(&mut w).unwrap());
        q.offer("S");
        assert!(q.flush(&mut w).unwrap());
        assert_eq!(lines(&w), ["{\"feed\":1}", "S"]);
    }

    #[test]
    fn a_state_not_started_is_replaced_by_the_latest() {
        let mut q = Queue::new("S".into());
        let mut w = Script { takes: vec![usize::MAX, usize::MAX, 0], got: vec![] };
        q.flush(&mut w).unwrap();
        q.offer("A");
        // Full before a byte of A went.
        assert!(!q.flush(&mut w).unwrap());
        q.offer("B");
        q.offer("C");
        assert!(q.flush(&mut w).unwrap());
        assert_eq!(lines(&w), ["{\"feed\":1}", "S", "C"]);
    }

    #[test]
    fn the_same_state_is_never_read_twice_in_a_row() {
        let mut q = Queue::new("S".into());
        let mut w = Script { takes: vec![usize::MAX, usize::MAX, 2, 0], got: vec![] };
        q.flush(&mut w).unwrap();
        q.offer("AAAA");
        // Two bytes of A went, then full.
        assert!(!q.flush(&mut w).unwrap());
        q.offer("B");
        q.offer("AAAA");
        assert!(q.flush(&mut w).unwrap());
        assert_eq!(lines(&w), ["{\"feed\":1}", "S", "AAAA"]);
        // And back to the state before is a line.
        q.offer("S");
        q.flush(&mut w).unwrap();
        assert_eq!(lines(&w).last().map(String::as_str), Some("S"));
    }

    #[test]
    fn the_version_line_goes_whole_before_any_state() {
        let mut q = Queue::new("S".into());
        let mut w = Script { takes: vec![3, 0], got: vec![] };
        assert!(!q.flush(&mut w).unwrap());
        q.offer("T");
        assert!(q.flush(&mut w).unwrap());
        assert_eq!(lines(&w), ["{\"feed\":1}", "T"]);
    }

    #[test]
    fn the_pieces_end_cannot_write_and_ours_never_blocks() {
        let (ours, theirs) = pair().unwrap();
        let mut theirs = UnixStream::from(theirs);
        assert!(theirs.write(b"x").is_err());
        let mut ours = ours;
        let big = vec![b'a'; 1 << 16];
        let mut wrote = 0;
        loop {
            match ours.write(&big) {
                Ok(n) => wrote += n,
                Err(e) => {
                    assert_eq!(e.kind(), ErrorKind::WouldBlock);
                    break;
                }
            }
            assert!(wrote < 64 << 20, "never full");
        }
    }
}
