//! The desktop's painter (kit_core::painter, docs/painter.md), on Linux: the client side of our
//! compositor's `rouge_painter_v1` (desktop/compositor/protocols/rouge-painter-v1.xml; the
//! compositor's side is desktop/compositor/src/painter.rs, and examples/test-painter.rs there is
//! the reference client).
//!
//! The shell starts the painter with its end of a socket pair in `WAYLAND_SOCKET`; the launcher
//! takes that descriptor and removes the variable before the app's code runs, and hands the
//! number here (docs/shell-surfaces.md, "What a piece hands its children"). We bind the
//! manager and `wl_shm`, say `hello` with the set's name, and a thread of ours, "kit-painter",
//! reads the compositor's `paint` events and hands each to the interface as a
//! [`kit_core::painter::Request`]. The interface answers with a tree; the pictures thread
//! (picture.rs) renders it at exactly the size asked, and the pixels are copied into a new shm
//! buffer and handed over with `piece`. A piece the protocol would refuse is never sent, because
//! a protocol error ends the painter and three ends in 60 seconds stop it: a piece over its
//! kind's bound, of another size than asked, or with numbers out of range is answered `failed`
//! with the reason, and the interface is told with a kind (`overBound`, `badNumbers`). A set's
//! name is checked before it is sent, and a fifth set in ten seconds is refused here.
//!
//! The pieces are in the accent the person chose (accent.rs), and the compositor keeps them by the
//! set's name: in another accent than ours the name said is the interface's with the accent after it,
//! and a change says it anew, no more often than the compositor lets us.
//!
//! When the link ends (the compositor gone, or an error of ours it reports), the interface is
//! told; the shell starts the painter again (its restart rule). Nothing here reconnects.

use std::collections::{HashMap, VecDeque};
use std::os::fd::{AsFd, FromRawFd, OwnedFd};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::{Duration, Instant};

use kit_core::painter::{Answer, Button, Event, Look, Piece, Request, SPINNER_COLUMNS, SPINNER_PHASES, Sink};
use kit_core::picture::{Appearance, FailKind, Failure, Spec};
use wayland_client::globals::{GlobalListContents, registry_queue_init};
use wayland_client::protocol::{wl_buffer::WlBuffer, wl_registry::WlRegistry, wl_shm::{self, WlShm}, wl_shm_pool::WlShmPool};
use wayland_client::{Connection, Dispatch, QueueHandle, WEnum, delegate_noop};

#[allow(non_upper_case_globals, non_camel_case_types, dead_code, unused_imports, clippy::all)]
mod proto {
    use wayland_client;
    use wayland_client::protocol::*;
    pub mod __interfaces {
        use wayland_client::backend as wayland_backend;
        use wayland_client::protocol::__interfaces::*;
        wayland_scanner::generate_interfaces!("../../../desktop/compositor/protocols/rouge-painter-v1.xml");
    }
    use self::__interfaces::*;
    wayland_scanner::generate_client_code!("../../../desktop/compositor/protocols/rouge-painter-v1.xml");
}
use proto::rouge_painter_manager_v1::{self as mgr, RougePainterManagerV1};

/// The XML as an input of this file, so a change to it rebuilds the crate.
const _PROTOCOL: &[u8] = include_bytes!("../../../../desktop/compositor/protocols/rouge-painter-v1.xml");

/// The protocol's rules that we keep on our side.
const HELLOS_MAX: usize = 4;
/// The protocol's ten seconds, and one more: the compositor times a hello when it reads it, which
/// may be later than we sent it, so a hello we allow at ten seconds and a few milliseconds could
/// be the fifth in its ten.
const HELLO_WINDOW: Duration = Duration::from_secs(11);
const FAILED_REASON_MAX: usize = 256;

/// A piece's bound in pixels, by kind (the XML's `kind` enum).
fn bound(piece: Piece) -> (u32, u32) {
    match piece {
        Piece::Button => (128, 128),
        Piece::Shadow => (512, 512),
        Piece::Rim => (256, 256),
        Piece::Title => (2048, 128),
        Piece::Cursor => (256, 256),
        // 11 cells of at most 92 pixels a side: under 4 MiB.
        Piece::Spinner => (1012, 1012),
    }
}

/// Whether `a` and `b` (pixels) are in range for a piece of this kind and size (the XML's
/// `piece` request).
fn numbers_ok(piece: Piece, w: u32, h: u32, a: i32, b: i32) -> bool {
    match piece {
        Piece::Shadow => (0..=(w.min(h) / 2) as i32).contains(&a) && (0..=a).contains(&b),
        Piece::Cursor => (0..w as i32).contains(&a) && (0..h as i32).contains(&b),
        _ => a == 0 && b == 0,
    }
}

/// A set's name: 1 to 64 letters, digits, '.', '_' or '-'.
pub(crate) fn set_name_ok(set: &str) -> bool {
    (1..=64).contains(&set.len()) && set.bytes().all(|c| c.is_ascii_alphanumeric() || matches!(c, b'.' | b'_' | b'-'))
}

/// The wire's question as the interface reads it; `None` for a kind or state this client does
/// not know (answered `failed`).
#[allow(clippy::too_many_arguments)]
fn decode(serial: u32, kind: u32, state: u32, scale120: u32, appearance: u32, width: u32, height: u32, text: String) -> Option<Request> {
    let piece = match kind {
        3 => Piece::Button,
        4 => Piece::Shadow,
        6 => Piece::Title,
        7 => Piece::Cursor,
        8 => Piece::Spinner,
        9 => Piece::Rim,
        _ => return None,
    };
    if scale120 == 0 || width == 0 || height == 0 {
        return None;
    }
    let scale = scale120 as f32 / 120.0;
    let mut r = Request {
        serial,
        piece,
        width: width as f32 / scale,
        height: height as f32 / scale,
        pixel_width: width,
        pixel_height: height,
        scale,
        appearance: if appearance == 1 { Appearance::Dark } else { Appearance::Light },
        is_active: None,
        button: None,
        look: None,
        radius: None,
        title: None,
        cursor: None,
        frame: None,
        is_over_window: None,
        phases: None,
        columns: None,
    };
    match piece {
        Piece::Title => {
            if state > 1 {
                return None;
            }
            r.is_active = Some(state == 0);
            r.title = Some(text);
        }
        Piece::Button => {
            r.button = Some(match state / 4 {
                0 => Button::Close,
                1 => Button::Minimize,
                2 => Button::Zoom,
                _ => return None,
            });
            r.look = Some([Look::Normal, Look::Hover, Look::Pressed, Look::Inactive][(state % 4) as usize]);
        }
        Piece::Shadow => {
            r.is_active = Some(state & 1 == 0);
            r.radius = Some(state >> 1);
        }
        Piece::Rim => r.radius = Some(state),
        Piece::Cursor => {
            r.frame = Some(state);
            r.cursor = Some(text);
        }
        // The pointer's (0) or the one over a window (1); a square sheet of whole cells.
        Piece::Spinner => {
            r.is_over_window = Some(state == 1);
            if state > 1 || width != height || !width.is_multiple_of(SPINNER_COLUMNS) {
                return None;
            }
            r.phases = Some(SPINNER_PHASES);
            r.columns = Some(SPINNER_COLUMNS);
        }
    }
    Some(r)
}

/// What a question was, kept until it is answered or closed by a hello.
#[derive(Clone, Copy)]
struct Asked {
    piece: Piece,
    width: u32,
    height: u32,
    scale: f32,
    appearance: Appearance,
}

struct Link {
    conn: Connection,
    qh: QueueHandle<Reader>,
    shm: WlShm,
    manager: RougePainterManagerV1,
    sink: Sink,
    /// The open questions, by serial; a hello closes them all.
    asked: Mutex<HashMap<u32, Asked>>,
    hellos: Mutex<VecDeque<Instant>>,
    /// The interface's name for its set, and the name last said to the compositor.
    set: Mutex<(String, String)>,
}

static LINK: OnceLock<Arc<Link>> = OnceLock::new();

/// The reading thread's state: the link its events go to (none while the link is being made, when
/// nothing is asked yet: questions come only after the hello).
struct Reader {
    link: Option<Arc<Link>>,
}

impl Dispatch<WlRegistry, GlobalListContents> for Reader {
    fn event(_: &mut Self, _: &WlRegistry, _: wayland_client::protocol::wl_registry::Event, _: &GlobalListContents, _: &Connection, _: &QueueHandle<Self>) {}
}

impl Dispatch<RougePainterManagerV1, ()> for Reader {
    fn event(st: &mut Self, _: &RougePainterManagerV1, ev: mgr::Event, _: &(), _: &Connection, _: &QueueHandle<Self>) {
        let mgr::Event::Paint { serial, kind, state, scale, appearance, width, height, text } = ev;
        let kind = match kind {
            WEnum::Value(k) => k as u32,
            WEnum::Unknown(k) => k,
        };
        let appearance = match appearance {
            WEnum::Value(a) => a as u32,
            WEnum::Unknown(a) => a,
        };
        let Some(link) = st.link.clone() else { return };
        match decode(serial, kind, state, scale, appearance, width, height, text) {
            Some(r) => ask(&link, r),
            None => {
                let f = Failure::new(FailKind::Failed, format!("a piece this painter does not know: kind {kind}, state {state}, {width} x {height} at {scale}/120"));
                link.manager.failed(serial, f.message());
                let _ = link.conn.flush();
                (link.sink)(Event::Failed { serial, failure: f });
            }
        }
    }
}

delegate_noop!(Reader: ignore WlShm);
delegate_noop!(Reader: ignore WlShmPool);
delegate_noop!(Reader: ignore WlBuffer);

fn ask(link: &Link, r: Request) {
    let asked = Asked { piece: r.piece, width: r.pixel_width, height: r.pixel_height, scale: r.scale, appearance: r.appearance };
    link.asked.lock().unwrap().insert(r.serial, asked);
    (link.sink)(Event::Request(r));
}

pub(crate) fn serve(set: &str, display: Option<i32>, sink: Sink) -> Result<(), String> {
    // SAFETY: the launcher took this descriptor from the shell's hand, checked that it is an open
    // socket, and passes it here once (platform.ts, takeShellDisplay): it is ours to own, and owned
    // at once, so that a refusal below closes it rather than leaving it open and unnamed.
    let display = display.map(|fd| unsafe { std::os::unix::net::UnixStream::from_raw_fd(fd) });
    if !set_name_ok(set) {
        return Err(format!("a set's name is 1 to 64 letters, digits, '.', '_' or '-', not {set:?}"));
    }
    if LINK.get().is_some() {
        return Err("this process already serves as the painter; name another set instead".into());
    }
    let conn = match display {
        Some(stream) => Connection::from_socket(stream),
        None => Connection::connect_to_env(),
    }
    .map_err(|e| format!("not started as the shell's painter (no link to the compositor: {e})"))?;
    let (globals, queue) = registry_queue_init::<Reader>(&conn).map_err(|e| format!("the compositor's globals: {e}"))?;
    let qh = queue.handle();
    let shm: WlShm = globals.bind(&qh, 1..=1, ()).map_err(|e| format!("the compositor offers no shared memory: {e}"))?;
    let manager: RougePainterManagerV1 =
        globals.bind(&qh, 1..=1, ()).map_err(|e| format!("the compositor offers this process no painter's interface (only the shell's processes are): {e}"))?;
    let link = Arc::new(Link {
        conn: conn.clone(),
        qh,
        shm,
        manager,
        sink,
        asked: Mutex::new(HashMap::new()),
        hellos: Mutex::new(VecDeque::new()),
        set: Mutex::new(Default::default()),
    });
    if LINK.set(link.clone()).is_err() {
        return Err("this process already serves as the painter; name another set instead".into());
    }
    hello(&link, set)?;
    follow_accent(link.clone());
    std::thread::Builder::new()
        .name("kit-painter".into())
        .spawn(move || {
            let mut queue = queue;
            let mut reader = Reader { link: Some(link.clone()) };
            let why = loop {
                if let Err(e) = queue.blocking_dispatch(&mut reader) {
                    break match conn.protocol_error() {
                        Some(p) => format!("the compositor ended the link: {} (error {} on {}@{})", p.message, p.code, p.object_interface, p.object_id),
                        None => format!("the link to the compositor ended: {e}"),
                    };
                }
            };
            eprintln!("kit: painter: {why}");
            link.asked.lock().unwrap().clear();
            (link.sink)(Event::Ended(why));
        })
        .map_err(|e| format!("the painter's thread: {e}"))?;
    Ok(())
}

pub(crate) fn set(set: &str) -> Result<(), String> {
    if !set_name_ok(set) {
        return Err(format!("a set's name is 1 to 64 letters, digits, '.', '_' or '-', not {set:?}"));
    }
    let link = LINK.get().ok_or("this process does not serve as the painter")?;
    hello(link, set)
}

/// The set's name with the accent its pieces are painted in, which has 7 of a name's 64 letters.
fn name_in_accent(set: &str) -> String {
    match kit_core::accent::key() {
        0 => set.to_owned(),
        key => format!("{}-{:06x}", &set[..set.len().min(57)], key & 0xff_ffff),
    }
}

/// How long another accent waits for its hello, after those of `hellos`: until a third of the
/// protocol's time has gone since the last one, and there is room for one more. The start's own hello
/// alone holds nothing up, as the desktop's word on the accent comes just after it.
fn pause(hellos: &VecDeque<Instant>, now: Instant) -> Duration {
    let apart = hellos.back().filter(|_| hellos.len() > 1).map(|last| *last + HELLO_WINDOW / 3);
    let room = hellos.len().checked_sub(HELLOS_MAX).map(|oldest| hellos[oldest] + HELLO_WINDOW);
    apart.max(room).map_or(Duration::ZERO, |at| at.saturating_duration_since(now))
}

/// Has the pieces painted again whenever another accent is chosen. The person may try several in a
/// row: what is said after a pause is the accent as it is by then, and the words that came meanwhile
/// have nothing left to say, so they hold up no later one.
fn follow_accent(link: Arc<Link>) {
    static WATCH: OnceLock<rune::DesktopSettingWatch> = OnceLock::new();
    WATCH.get_or_init(|| {
        crate::accent::follow(move || {
            let to_say = || {
                crate::accent::read();
                let (set, said) = link.set.lock().unwrap().clone();
                (name_in_accent(&set) != said).then_some(set)
            };
            if to_say().is_none() {
                return;
            }
            let pause = pause(&link.hellos.lock().unwrap(), Instant::now());
            std::thread::sleep(pause);
            if let Some(set) = to_say()
                && let Err(why) = hello(&link, &set)
            {
                eprintln!("kit: painter: the accent's pieces: {why}");
            }
        })
    });
}

/// Says the set `set`, in the accent as it is now.
fn hello(link: &Link, set: &str) -> Result<(), String> {
    let name = name_in_accent(set);
    let now = Instant::now();
    let mut hellos = link.hellos.lock().unwrap();
    hellos.retain(|t| now.duration_since(*t) < HELLO_WINDOW);
    if hellos.len() >= HELLOS_MAX {
        return Err(format!("at most {HELLOS_MAX} sets may be named in 10 seconds (here, 11)"));
    }
    hellos.push_back(now);
    // The questions open are closed by the hello: their answers are dropped here.
    let mut asked = link.asked.lock().unwrap();
    asked.clear();
    link.manager.hello(name.clone());
    *link.set.lock().unwrap() = (set.to_owned(), name);
    drop(asked);
    link.conn.flush().map_err(|e| format!("the link to the compositor: {e}"))
}

pub(crate) fn answer(serial: u32, answer: Result<Answer, String>) {
    let Some(link) = LINK.get() else { return };
    // An answer to a question closed by a hello, or never asked: nothing is sent.
    let Some(asked) = link.asked.lock().unwrap().get(&serial).copied() else { return };
    let answer = match answer {
        Ok(a) => a,
        Err(reason) => return fail(link, serial, Failure::new(FailKind::Failed, reason)),
    };
    let (w, h) = (asked.width, asked.height);
    let (bw, bh) = bound(asked.piece);
    if w > bw || h > bh {
        return fail(link, serial, Failure::new(FailKind::OverBound, format!("{w} x {h} pixels, over the {bw} x {bh} of its kind")));
    }
    let px = |pt: f32| (pt * asked.scale).round();
    let (a, b) = (px(answer.a), px(answer.b));
    if !a.is_finite() || !b.is_finite() || !numbers_ok(asked.piece, w, h, a as i32, b as i32) {
        let what = match asked.piece {
            Piece::Shadow => format!("a shadow's corner {} and reach {} (points): the corner at most half the smaller side, the reach at most the corner", answer.a, answer.b),
            Piece::Cursor => format!("a cursor's hotspot {}, {} (points) outside it", answer.a, answer.b),
            _ => "numbers given for a piece that has none".to_owned(),
        };
        return fail(link, serial, Failure::new(FailKind::BadNumbers, what));
    }
    let spec = Spec { width: w as f32 / asked.scale, height: h as f32 / asked.scale, scale: asked.scale, appearance: asked.appearance, accent: None };
    crate::picture::render_exact(
        spec,
        (w, h),
        answer.batch,
        Box::new(move |r| {
            let Some(link) = LINK.get() else { return };
            match r {
                Ok(p) if p.width == w && p.height == h => {
                    if let Err(e) = send(link, serial, &p.pixels, w, h, a as i32, b as i32) {
                        fail(link, serial, Failure::new(FailKind::Failed, format!("the piece's buffer: {e}")));
                    }
                }
                Ok(p) => fail(link, serial, Failure::new(FailKind::Failed, format!("rendered {} x {}, asked {w} x {h}", p.width, p.height))),
                Err(f) => fail(link, serial, f),
            }
        }),
    );
}

/// The piece's pixels in a new shm buffer, handed over, and the buffer let go: the compositor
/// copies a piece when it receives it.
fn send(link: &Link, serial: u32, pixels: &[u8], w: u32, h: u32, a: i32, b: i32) -> std::io::Result<()> {
    let len = pixels.len();
    debug_assert_eq!(len, w as usize * h as usize * 4);
    // SAFETY: a new anonymous file, owned at once.
    let fd = unsafe { libc::memfd_create(c"kit-painter".as_ptr(), libc::MFD_CLOEXEC) };
    if fd < 0 {
        return Err(std::io::Error::last_os_error());
    }
    // SAFETY: the descriptor we were just given.
    let mut file = std::fs::File::from(unsafe { OwnedFd::from_raw_fd(fd) });
    std::io::Write::write_all(&mut file, pixels)?;
    // Held while the piece is sent, so that a hello cannot come between the check and the piece.
    let mut asked = link.asked.lock().unwrap();
    // Closed by a hello while it was rendered: not sent.
    if asked.remove(&serial).is_none() {
        return Ok(());
    }
    let pool = link.shm.create_pool(file.as_fd(), len as i32, &link.qh, ());
    let buffer = pool.create_buffer(0, w as i32, h as i32, (w * 4) as i32, wl_shm::Format::Argb8888, &link.qh, ());
    pool.destroy();
    link.manager.piece(serial, &buffer, a, b);
    buffer.destroy();
    drop(asked);
    link.conn.flush().map_err(|e| std::io::Error::other(e.to_string()))
}

fn fail(link: &Link, serial: u32, failure: Failure) {
    let open = link.asked.lock().unwrap().remove(&serial).is_some();
    if open {
        let mut reason = failure.message();
        if reason.len() > FAILED_REASON_MAX {
            let mut end = FAILED_REASON_MAX;
            while !reason.is_char_boundary(end) {
                end -= 1;
            }
            reason.truncate(end);
        }
        link.manager.failed(serial, reason);
        let _ = link.conn.flush();
    }
    (link.sink)(Event::Failed { serial, failure });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_question_is_read_as_its_piece() {
        let r = decode(5, 3, 2 * 4 + 2, 240, 1, 28, 28, String::new()).unwrap();
        assert_eq!((r.piece, r.button, r.look, r.scale, r.width), (Piece::Button, Some(Button::Zoom), Some(Look::Pressed), 2.0, 14.0));
        assert_eq!(r.appearance, Appearance::Dark);
        let r = decode(6, 4, 10 * 2 + 1, 120, 0, 100, 100, String::new()).unwrap();
        assert_eq!((r.piece, r.radius, r.is_active), (Piece::Shadow, Some(10), Some(false)));
        let r = decode(7, 6, 0, 180, 0, 300, 42, "Documents".into()).unwrap();
        assert_eq!((r.title.as_deref(), r.is_active, r.width), (Some("Documents"), Some(true), 200.0));
        let r = decode(15, 9, 18, 240, 1, 93, 93, String::new()).unwrap();
        assert_eq!((r.piece, r.radius, r.is_active, r.width), (Piece::Rim, Some(18), None, 46.5));
        assert!(decode(8, 10, 0, 120, 0, 10, 10, String::new()).is_none(), "an unknown kind");
        assert!([0, 1, 2, 5].iter().all(|kind| decode(16, *kind, 0, 120, 0, 10, 10, String::new()).is_none()), "kinds that are no more");
        assert!(decode(9, 6, 2, 120, 0, 10, 10, String::new()).is_none(), "a title's unknown state");
        assert!(decode(10, 3, 12, 120, 0, 10, 10, String::new()).is_none(), "a fourth button");
        let r = decode(11, 8, 0, 240, 0, 704, 704, String::new()).unwrap();
        assert_eq!((r.piece, r.phases, r.columns, r.width), (Piece::Spinner, Some(116), Some(11), 352.0));
        assert_eq!((r.is_over_window, decode(15, 8, 1, 240, 0, 704, 704, String::new()).unwrap().is_over_window), (Some(false), Some(true)));
        assert!(decode(12, 8, 2, 240, 0, 704, 704, String::new()).is_none(), "a spinner's unknown state");
        assert!(decode(13, 8, 0, 240, 0, 704, 693, String::new()).is_none(), "a spinner's sheet not square");
        assert!(decode(14, 8, 0, 240, 0, 700, 700, String::new()).is_none(), "a spinner's sheet not of whole cells");
    }

    #[test]
    fn a_set_is_named_by_its_accent_and_no_more_often_than_the_protocol_lets_us() {
        assert_eq!(name_in_accent("rouge-1"), "rouge-1", "ours");
        kit_core::accent::within(Some(kit_core::style::Color::rgb(0x2b7fff)), || {
            assert_eq!(name_in_accent("rouge-1"), "rouge-1-2b7fff");
            assert!(set_name_ok(&name_in_accent(&"a".repeat(64))));
        });
        // Another accent at every moment: what is said stays within the protocol's number.
        let start = Instant::now();
        let mut hellos = VecDeque::from([start]);
        let mut now = start;
        assert_eq!(pause(&hellos, now), Duration::ZERO, "the first word comes just after the start's");
        for _ in 0..20 {
            now += pause(&hellos, now);
            hellos.retain(|t| now.duration_since(*t) < HELLO_WINDOW);
            assert!(hellos.len() < HELLOS_MAX);
            hellos.push_back(now);
        }
        assert!(now.duration_since(start) < HELLO_WINDOW * 7, "and none waits longer than a third of its time");
    }

    #[test]
    fn the_protocols_rules_are_kept_on_our_side() {
        assert!(set_name_ok("rouge.default-2_x") && !set_name_ok("") && !set_name_ok("a set!") && !set_name_ok(&"a".repeat(65)));
        assert!(numbers_ok(Piece::Shadow, 100, 100, 50, 50) && !numbers_ok(Piece::Shadow, 100, 100, 51, 0) && !numbers_ok(Piece::Shadow, 100, 100, 10, 11));
        assert!(numbers_ok(Piece::Cursor, 32, 32, 31, 0) && !numbers_ok(Piece::Cursor, 32, 32, 32, 0));
        assert!(numbers_ok(Piece::Title, 10, 10, 0, 0) && !numbers_ok(Piece::Title, 10, 10, 1, 0));
        assert_eq!(bound(Piece::Title), (2048, 128));
        // The spinner's sheet: 11 cells of 92 pixels, under 4 MiB.
        let (width, height) = bound(Piece::Spinner);
        assert_eq!((width, height), (1012, 1012));
        assert!(width * height * 4 < 4 << 20);
        assert!(numbers_ok(Piece::Spinner, 352, 352, 0, 0) && !numbers_ok(Piece::Spinner, 352, 352, 1, 0));
    }
}
