//! The focused window, for the shell's pieces only (T431): what a menu bar
//! needs to name the app in front.
//!
//! - **Who gets it**: each process the compositor starts as a piece of the
//!   shell (shell.rs), and nothing else. At its start the compositor makes
//!   a socket pair, keeps one end, and hands the other to the child as an
//!   inherited descriptor, its number in `ROUGE_SHELL_FEED`, beside
//!   `WAYLAND_SOCKET`. There is no path on disk and nothing to connect to:
//!   an app has no way to ask for it. Decided by how the process was
//!   started, never by what a client says it is.
//! - **What it says**: lines of JSON, one object a line. First
//!   `{"feed":1}`, the feed's version; then the state now; then one line at
//!   each change:
//!   `{"focus":{"app_id":"…","title":"…"}}`, or `{"focus":null}` when no
//!   window has the focus. The window is the toplevel the keyboard is on; a
//!   layer surface that takes the keyboard (the shell's own) changes
//!   nothing, and a popup is not a window. A reader ignores keys it does
//!   not know: later lines may carry more.
//! - **A reader that does not keep up** holds nothing back: nothing is
//!   written blocking. What it has not taken is the rest of the line being
//!   sent and, after it, only the latest state (a newer one replaces it), so
//!   at most two lines wait for a piece, however slow. A piece whose end is
//!   closed is dropped. The piece cannot write to it (its side is shut for
//!   writing).
//! - **Its limit**: a piece runs as the person's user, so another process of
//!   the same user that can inspect it (ptrace, its descriptors under /proc)
//!   could read the feed through it, as it could the piece's display
//!   connection.

use std::{
    collections::HashMap,
    io::{ErrorKind, Write},
    net::Shutdown,
    os::{fd::OwnedFd, unix::net::UnixStream},
};

use smithay::{
    reexports::{
        calloop::{Interest, Mode, PostAction, RegistrationToken, generic::Generic},
        wayland_server::{Resource, protocol::wl_surface::WlSurface},
    },
    wayland::{compositor::with_states, shell::xdg::XdgToplevelSurfaceData},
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
    /// Each piece's end, by its index in `Comp::shell`.
    conns: HashMap<usize, Conn>,
    /// The toplevel surface with the keyboard; None: no window has it.
    focus: Option<WlSurface>,
    /// The state line last sent (without its newline).
    last: String,
}

struct Conn {
    stream: UnixStream,
    /// The rest of the line being sent.
    out: Vec<u8>,
    /// The state to send after it, when one came meanwhile: only the latest.
    latest: Option<String>,
    /// Waiting for the socket to take more.
    watch: Option<RegistrationToken>,
    /// Which start of the piece it belongs to.
    generation: u64,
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

fn clamp(s: &str, max: usize) -> &str {
    s.char_indices().nth(max).map_or(s, |(i, _)| &s[..i])
}

impl Comp {
    /// A piece's end of the feed, at its start: the version and the state
    /// now are its first lines. An earlier end of the same piece is closed.
    pub fn feed_attach(&mut self, i: usize, generation: u64, stream: UnixStream) {
        self.feed_detach(i);
        let line = self.feed_line();
        let out = format!("{{\"feed\":{VERSION}}}\n{line}\n").into_bytes();
        self.feed.conns.insert(i, Conn { stream, out, latest: None, watch: None, generation });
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

    /// The keyboard went to `focused`: a toplevel becomes the focus, none
    /// clears it, anything else (a layer surface, a popup) leaves it.
    pub fn feed_focus(&mut self, focused: Option<&WlSurface>) {
        match focused {
            None => self.feed.focus = None,
            Some(s) if self.space.elements().any(|w| w.toplevel().is_some_and(|t| t.wl_surface() == s)) => self.feed.focus = Some(s.clone()),
            Some(_) => return,
        }
        self.feed_update();
    }

    /// A toplevel went: if it had the focus, none has it now (until the
    /// keyboard goes elsewhere).
    pub fn feed_gone(&mut self, surface: &WlSurface) {
        if self.feed.focus.as_ref() == Some(surface) {
            self.feed.focus = None;
            self.feed_update();
        }
    }

    /// The state may have changed (the focus, or the focused window's title
    /// or app id): sent to every piece if it did.
    pub fn feed_update(&mut self) {
        let line = self.feed_line();
        if line == self.feed.last {
            return;
        }
        self.feed.last = line.clone();
        let ids: Vec<usize> = self.feed.conns.keys().copied().collect();
        for i in ids {
            if let Some(c) = self.feed.conns.get_mut(&i) {
                c.latest = Some(line.clone());
            }
            self.feed_flush(i);
        }
    }

    fn feed_line(&self) -> String {
        let focus = self.feed.focus.as_ref().filter(|s| s.is_alive()).map(|s| {
            with_states(s, |st| {
                st.data_map.get::<XdgToplevelSurfaceData>().map(|d| {
                    let d = d.lock().unwrap();
                    (d.app_id.clone().unwrap_or_default(), d.title.clone().unwrap_or_default())
                })
            })
            .unwrap_or_default()
        });
        let v = match focus {
            Some((app_id, title)) => serde_json::json!({"focus": {"app_id": clamp(&app_id, APP_ID_MAX), "title": clamp(&title, TITLE_MAX)}}),
            None => serde_json::json!({"focus": null}),
        };
        v.to_string()
    }

    /// Writes what the piece's socket takes now; waits for it to take more
    /// when it is full; drops the piece's end on an error.
    fn feed_flush(&mut self, i: usize) {
        let Some(c) = self.feed.conns.get_mut(&i) else { return };
        let full = loop {
            if c.out.is_empty() {
                match c.latest.take() {
                    Some(l) => c.out = format!("{l}\n").into_bytes(),
                    None => break false,
                }
            }
            match c.stream.write(&c.out) {
                Ok(0) => {
                    self.feed_detach(i);
                    return;
                }
                Ok(n) => {
                    c.out.drain(..n);
                }
                Err(e) if e.kind() == ErrorKind::WouldBlock => break true,
                Err(e) if e.kind() == ErrorKind::Interrupted => {}
                Err(_) => {
                    self.feed_detach(i);
                    return;
                }
            }
        };
        match (full, c.watch.is_some()) {
            (true, false) => {
                let generation = c.generation;
                let Ok(fd) = c.stream.try_clone() else {
                    self.feed_detach(i);
                    return;
                };
                let t = self.handle.insert_source(Generic::new(fd, Interest::WRITE, Mode::Level), move |_, _, state: &mut Comp| {
                    let Some(c) = state.feed.conns.get_mut(&i).filter(|c| c.generation == generation) else { return Ok(PostAction::Remove) };
                    c.watch = None;
                    state.feed_flush(i);
                    // Waiting again, if it must, is its own new watch.
                    Ok(PostAction::Remove)
                });
                match t {
                    Ok(t) => {
                        if let Some(c) = self.feed.conns.get_mut(&i) {
                            c.watch = Some(t);
                        }
                    }
                    Err(_) => self.feed_detach(i),
                }
            }
            (false, true) => {
                if let Some(t) = c.watch.take() {
                    self.handle.remove(t);
                }
            }
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn titles_are_cut_at_a_character() {
        assert_eq!(clamp("abc", 2), "ab");
        assert_eq!(clamp("été", 2), "ét");
        assert_eq!(clamp("ab", 5), "ab");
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
