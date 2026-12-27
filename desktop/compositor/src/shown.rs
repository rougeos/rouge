//! T2131, a trial that never lands: a second picture beside the screen's own, for somebody who is
//! shown a window or the screen. It answers what such a picture costs, whether a browser reads a
//! buffer that we made, and how little has to be said between us and the process that speaks
//! PipeWire (`Line`, test/shown/line.h). No PipeWire here: a connection to it is a plain socket.
//!
//! - **Where**: after the screen's own frame is handed in, headless with OpenGL ES alone.
//! - **When**: something was drawn, at most 60 a second, a buffer is free, and the longest recent
//!   time fits before the next pass begins (`Pace::next_pass`). A picture left out is owed: it is
//!   tried again, or the last change before a rest would never be shown; and after `OWED` it is
//!   begun with room or without, or under steady work there would be none.
//! - **How large**: with the rules it starts at half its size, and is whole once the times say that
//!   whole ones are short enough. Whole ones that turn out long go back to half, for good.
//! - **Whose the buffers are**: we make three and keep them. Each is free, being drawn, or the
//!   reader's until it says that it is not.

use std::{
    cell::Cell,
    collections::{HashMap, VecDeque},
    fs::File,
    io,
    os::fd::{AsFd, AsRawFd, BorrowedFd, FromRawFd, OwnedFd},
    os::unix::process::CommandExt,
    process::{Child, Command, Stdio},
    sync::{Arc, mpsc},
    time::{Duration, Instant},
};

use serde_json::{Value, json};
use smithay::{
    backend::{
        allocator::{
            Buffer as _, Fourcc, Modifier,
            dmabuf::{AsDmabuf, Dmabuf},
            gbm::{GbmAllocator, GbmBufferFlags, GbmDevice},
        },
        egl::fence::EGLFence,
        renderer::{
            Bind, Blit, ExportMem, Offscreen, TextureFilter,
            damage::OutputDamageTracker,
            gles::{GlesMapping, GlesRenderbuffer, GlesRenderer},
        },
    },
    desktop::Window,
    reexports::calloop::{
        Interest, Mode, PostAction, RegistrationToken,
        channel::{Event, channel},
        generic::Generic,
        timer::{TimeoutAction, Timer},
    },
    utils::{Buffer as BufferCoords, Physical, Rectangle, Size, Transform},
};

use crate::{
    backend::{Backend, Headless, HeadlessGfx},
    render::{BG, SceneInput, ShrinkCache, scene_for_picture, window_alone},
    scene_input,
    screens::ScreenId,
    state::Comp,
};

/// The time between two pictures, at least.
const EACH: Duration = Duration::from_nanos(1_000_000_000 / 60);
/// A picture that takes the card longer than this is made at half its size.
const LONG: Duration = Duration::from_millis(3);
/// How long a picture's time counts as recent. By time and not by number: one slow picture that
/// does not fit any more would else keep every later one from being begun, and measured.
const RECENT: Duration = Duration::from_secs(2);
/// The longest that a picture is left out.
const OWED: Duration = Duration::from_millis(60);
/// How many pictures at half the size say what a whole one takes: four times as long, at most.
const FIRST: usize = 5;
/// The largest picture of a whole screen.
const MOST: (i32, i32) = (3840, 2160);
const FORMAT: Fourcc = Fourcc::Xrgb8888;
const BUFFERS: usize = 3;

// The line's words (test/shown/line.h).
const SOURCE: u32 = 1;
const MADE: u32 = 2;
const READY: u32 = 3;
const NODE: u32 = 11;
const LAYOUT: u32 = 12;
const FREE: u32 = 13;
const READ: u32 = 14;

#[derive(Clone, Copy, PartialEq, Debug, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum What {
    /// One window, by its id.
    Window(u64),
    /// The screen: the finished frame copied, made smaller on the way.
    Copy,
    /// The screen drawn a second time from its elements, without the pointer.
    Again,
}

/// How a picture gets into plain memory, for a reader that cannot take the card's.
#[derive(Clone, Copy, PartialEq, Debug, Default, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Memory {
    /// It does not: the buffer is the card's.
    #[default]
    Card,
    /// The card writes it out, and we copy that, on this thread.
    Here,
    /// The same, but a thread of its own copies: this one only maps what the card wrote, and lets it go.
    Elsewhere,
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Whose {
    Free,
    Drawn,
    Reader,
}

/// Memory that a reader maps: a file of its own, mapped here for writing.
struct Plain {
    file: OwnedFd,
    at: *mut u8,
    len: usize,
}

impl Plain {
    fn new(len: usize) -> io::Result<Plain> {
        // SAFETY: a new descriptor that we own, and a mapping of `len` bytes that `drop` takes back.
        unsafe {
            let fd = libc::memfd_create(c"rouge-picture".as_ptr(), libc::MFD_CLOEXEC);
            if fd < 0 {
                return Err(io::Error::last_os_error());
            }
            let file = OwnedFd::from_raw_fd(fd);
            if libc::ftruncate(fd, len as libc::off_t) < 0 {
                return Err(io::Error::last_os_error());
            }
            let at = libc::mmap(std::ptr::null_mut(), len, libc::PROT_READ | libc::PROT_WRITE, libc::MAP_SHARED | libc::MAP_POPULATE, fd, 0);
            if at == libc::MAP_FAILED {
                return Err(io::Error::last_os_error());
            }
            Ok(Plain { file, at: at.cast(), len })
        }
    }

    fn fill(&self, from: &[u8]) {
        // SAFETY: `at` is ours for `len` bytes, and `from` lies elsewhere. Written while the buffer is no reader's.
        unsafe { std::ptr::copy_nonoverlapping(from.as_ptr(), self.at, from.len().min(self.len)) };
    }
}

/// What the card wrote, on its way into a reader's memory by another thread.
struct Copying {
    buffer: usize,
    from: *const [u8],
    into: Arc<Plain>,
    /// Keeps `from` mapped. It comes back to this thread, which lets it go.
    _written: GlesMapping,
}

// SAFETY: the other thread reads `from`, which is mapped as long as `_written` lives, and writes what `into` maps. It
// touches `_written` not at all.
unsafe impl Send for Copying {}

impl Drop for Plain {
    fn drop(&mut self) {
        // SAFETY: what `new` mapped.
        unsafe { libc::munmap(self.at.cast(), self.len) };
    }
}

enum Store {
    Card(Dmabuf),
    /// Drawn into the card's own buffer, then written out into memory.
    Plain(GlesRenderbuffer, Arc<Plain>),
}

struct Buffer {
    store: Store,
    whose: Whose,
}

/// One picture on its way: known in full once the card is done.
struct Begun {
    buffer: usize,
    /// The set of buffers it belongs to: a set made meanwhile has others.
    set: u32,
    at: Instant,
    /// What it took this thread to hand it in.
    hand_in: Duration,
    /// When the card was done with the screen's own frame before it.
    written_out: Option<GlesMapping>,
}

pub struct Shown {
    screen: ScreenId,
    what: What,
    memory: Memory,
    /// Whether the two rules hold: begun only if it fits, and at half size where it takes long.
    has_rules: bool,
    /// How long a reader of our own keeps a picture; with a line, it is the app's.
    hold: Duration,
    gbm: Option<GbmAllocator<File>>,
    /// The layouts that the reader takes, or all that we draw into.
    layouts: Vec<Modifier>,
    full: Size<i32, Physical>,
    /// The size that a picture starts with.
    start: Size<i32, Physical>,
    size: Size<i32, Physical>,
    buffers: Vec<Buffer>,
    set: u32,
    cache: ShrinkCache,
    last_begun: Option<Instant>,
    /// Since when a picture is owed.
    owed: Option<Instant>,
    /// The window shown has drawn since its last picture.
    is_changed: bool,
    /// At half the size because nothing was measured yet.
    is_first: bool,
    again: Option<RegistrationToken>,
    recent: VecDeque<(Instant, Duration)>,
    own: VecDeque<Duration>,
    /// When the card was done with the last work we know of.
    card_done: Option<Instant>,
    /// The thread that copies: it ends with this.
    copier: mpsc::Sender<Copying>,
    line: Option<Line>,
    log: Log,
}

#[derive(Default)]
struct Log {
    /// ms: begun, handed in, the card's own time for it, until it was done, and its width.
    pictures: Vec<[f64; 5]>,
    /// ms on this thread for a picture written out into memory, or on another for one copied there.
    copies: Vec<f64>,
    /// ms on this thread for one written out: what it takes to map it, and the copy where that is ours.
    mapped: Vec<f64>,
    /// Begun without room, because it was owed too long.
    no_room: u32,
    /// Left out: no time before the next pass, no buffer.
    no_time: u32,
    no_buffer: u32,
    failed: Option<String>,
}

/// The passes of the trial's own log, with a second picture or without.
#[derive(Default)]
pub struct Passes {
    is_on: bool,
    /// Begun, the refresh it was for, the card done with it.
    seen: VecDeque<(Instant, Option<Instant>, Option<Instant>)>,
}

/// When a fence was signaled: its own word (the kernel's sync files), not when we woke for it.
fn signaled_at(fence: BorrowedFd<'_>) -> Instant {
    #[repr(C)]
    struct Fence {
        names: [u8; 64],
        status: i32,
        flags: u32,
        at_ns: u64,
    }
    #[repr(C)]
    struct Info {
        name: [u8; 32],
        status: i32,
        flags: u32,
        count: u32,
        pad: u32,
        fences: u64,
    }
    const FILE_INFO: libc::c_ulong = 0xc038_3e04; // _IOWR('>', 4, struct sync_file_info)
    let now = Instant::now();
    let mut each: [Fence; 8] = std::array::from_fn(|_| Fence { names: [0; 64], status: 0, flags: 0, at_ns: 0 });
    let mut info = Info { name: [0; 32], status: 0, flags: 0, count: 8, pad: 0, fences: each.as_mut_ptr() as u64 };
    let mut clock = libc::timespec { tv_sec: 0, tv_nsec: 0 };
    // SAFETY: both structures are as linux/sync_file.h has them, and `fences` has room for `count`.
    let is_told = unsafe { libc::ioctl(fence.as_raw_fd(), FILE_INFO as _, &mut info) == 0 && libc::clock_gettime(libc::CLOCK_MONOTONIC, &mut clock) == 0 };
    let at = each[..(info.count as usize).min(8)].iter().map(|f| f.at_ns).max().filter(|at| is_told && *at > 0);
    let clock = clock.tv_sec as u64 * 1_000_000_000 + clock.tv_nsec as u64;
    at.and_then(|at| now.checked_sub(Duration::from_nanos(clock.saturating_sub(at)))).unwrap_or(now)
}

fn ms(d: Duration) -> f64 {
    d.as_secs_f64() * 1000.0
}

/// How far `a` is after `b`, below nothing if it is before.
fn after(a: Instant, b: Instant) -> f64 {
    ms(a.saturating_duration_since(b)) - ms(b.saturating_duration_since(a))
}

impl Shown {
    /// The longest recent time, from the hand-in to the card's word.
    fn longest(&self, now: Instant) -> Duration {
        self.recent.iter().filter(|(at, _)| now.saturating_duration_since(*at) < RECENT).map(|(_, took)| *took).max().unwrap_or_default()
    }

    /// The buffers for `size`, in a layout that the reader takes. An error: none could be made.
    fn make(&mut self, r: &mut GlesRenderer) -> Result<(), String> {
        self.buffers.clear();
        self.set += 1;
        let (w, h) = (self.size.w, self.size.h);
        for _ in 0..BUFFERS {
            let store = match (self.memory, &mut self.gbm) {
                (Memory::Here | Memory::Elsewhere, _) => {
                    let into = r.create_buffer(Fourcc::Abgr8888, (w, h).into()).map_err(|e| format!("a buffer of the card's own: {e}"))?;
                    Store::Plain(into, Arc::new(Plain::new(w as usize * h as usize * 4).map_err(|e| format!("memory: {e}"))?))
                }
                (_, None) => return Err("no card to make a buffer on".into()),
                // The check's: a card that makes none (test/shown/card-check.py, `--none-made`).
                _ if std::env::var_os("ROUGE_SHOWN_NONE_MADE").is_some() => return Err("none is made, as asked".into()),
                (_, Some(gbm)) => {
                    // The first is the test, for all three: made, handed out, and drawn into.
                    let of = self.buffers.first().and_then(|b: &Buffer| if let Store::Card(d) = &b.store { Some(vec![d.format().modifier]) } else { None });
                    let made = gbm
                        .create_buffer_with_flags(w as u32, h as u32, FORMAT, of.as_ref().unwrap_or(&self.layouts), GbmBufferFlags::RENDERING)
                        .map_err(|e| format!("a buffer of {w} x {h}: {e}"))?;
                    let mut dmabuf = made.export().map_err(|e| format!("handing out a buffer: {e}"))?;
                    r.bind(&mut dmabuf).map_err(|e| format!("drawing into it: {e}"))?;
                    Store::Card(dmabuf)
                }
            };
            self.buffers.push(Buffer { store, whose: Whose::Free });
        }
        Ok(())
    }

    fn told_as(&self) -> String {
        match self.buffers.first().map(|b| &b.store) {
            Some(Store::Card(d)) => format!("{:?} {:#x}, {} plane(s)", d.format().code, u64::from(d.format().modifier), d.num_planes()),
            Some(Store::Plain(..)) => "plain memory".into(),
            None => "none made".into(),
        }
    }

    /// Draw into buffer `i`. The fence that says when the card is done, if it tells.
    fn draw(&mut self, h: &mut Headless, input: &SceneInput<'_>, i: usize) -> Result<(Option<OwnedFd>, Option<GlesMapping>), String> {
        let size = self.size;
        let scale = input.output.current_scale().fractional_scale() * size.w as f64 / self.full.w as f64;
        let (r, frame) = h.gles_and_frame(self.screen).ok_or("OpenGL ES alone")?;
        let elems = match self.what {
            What::Copy => Vec::new(),
            What::Again => scene_for_picture(r, input, &mut self.cache, scale, size),
            What::Window(id) => window_alone(r, input, id, scale).ok_or("no such window")?.0,
        };
        let store = &mut self.buffers[i].store;
        let mut target = match store {
            Store::Card(d) => r.bind(d),
            Store::Plain(b, _) => r.bind(b),
        }
        .map_err(|e| e.to_string())?;
        let sync = if self.what == What::Copy {
            let from = r.bind(frame).map_err(|e| e.to_string())?;
            let filter = if size == self.full { TextureFilter::Nearest } else { TextureFilter::Linear };
            r.blit(&from, &mut target, Rectangle::from_size(self.full), Rectangle::from_size(size), filter).map_err(|e| e.to_string())?
        } else {
            let mut whole = OutputDamageTracker::new(size, scale, Transform::Normal);
            whole.render_output(r, &mut target, 0, &elems, BG).map_err(|e| format!("{e:?}"))?.sync
        };
        if self.memory == Memory::Card {
            let fence = sync.export();
            if fence.is_none() {
                // Nothing to wait for beside everything else, which is not to say that it is done: here, then.
                sync.wait().map_err(|e| format!("{e:?}"))?;
            }
            return Ok((fence, None));
        }
        let all = Rectangle::<i32, BufferCoords>::from_size((size.w, size.h).into());
        let written = r.copy_framebuffer(&target, all, FORMAT).map_err(|e| format!("writing out: {e}"))?;
        let fence = EGLFence::create(r.egl_context().display()).ok();
        // SAFETY: the context is current in there; a fence is on its way only once it is flushed.
        r.with_context(|gl| unsafe { gl.Flush() }).map_err(|e| e.to_string())?;
        Ok((fence.and_then(|f| f.export().ok()), Some(written)))
    }
}

impl Comp {
    /// The control command `show`: a picture beside the screen's, for a reader of our own that
    /// keeps each for `hold_ms`, or for the apps that ask at the socket `ask`.
    pub fn show_picture(&mut self, what: What, memory: Memory, has_rules: bool, is_half: bool, hold_ms: u64, picture: Option<String>, asked: Option<String>) -> Result<Value, String> {
        self.show_end();
        let screen = self.main_screen();
        let full = self.picture_size(screen, what)?;
        let Backend::Headless(h) = &mut self.backend else { return Err("headless alone".into()) };
        let HeadlessGfx::Gles { renderer, node } = &mut h.gfx else { return Err("OpenGL ES alone".into()) };
        // A card that the compositor does not draw with, for the check with the kernel's own (test/shown/pack/job.sh).
        let named = std::env::var_os("ROUGE_SHOWN_CARD").map(std::path::PathBuf::from);
        let gbm = match named.or_else(|| node.and_then(|n| n.dev_path())) {
            Some(path) => {
                let card = File::options().read(true).write(true).open(&path).map_err(|e| format!("the card's node: {e}"))?;
                Some(GbmAllocator::new(GbmDevice::new(card).map_err(|e| format!("GBM: {e}"))?, GbmBufferFlags::RENDERING))
            }
            None => None,
        };
        let layouts: Vec<Modifier> = renderer.egl_context().dmabuf_render_formats().iter().filter(|f| f.code == FORMAT).map(|f| f.modifier).collect();
        let start = if is_half || has_rules { half(full) } else { full };
        let (copier, work) = mpsc::channel::<Copying>();
        let (tell, told) = channel::<(f64, Copying)>();
        let added = self.handle.insert_source(told, |event, _, state| {
            if let (Event::Msg((took, copy)), Some(s)) = (event, &mut state.shown)
                // (Other buffers may have been made meanwhile.)
                && s.buffers.get(copy.buffer).is_some_and(|b| matches!(&b.store, Store::Plain(_, p) if Arc::ptr_eq(p, &copy.into)))
            {
                s.log.copies.push(took);
                state.show_ready(copy.buffer);
            }
        });
        added.map_err(|e| e.to_string())?;
        let copy_all = move || {
            for c in work {
                let from = Instant::now();
                // SAFETY: mapped as long as `c` lives (`Copying`).
                c.into.fill(unsafe { &*c.from });
                if tell.send((ms(from.elapsed()), c)).is_err() {
                    return;
                }
            }
        };
        std::thread::Builder::new().name("shown-copy".into()).spawn(copy_all).map_err(|e| e.to_string())?;
        let mut shown = Shown {
            screen,
            what,
            memory: if gbm.is_none() && memory == Memory::Card { Memory::Elsewhere } else { memory },
            has_rules,
            hold: Duration::from_millis(hold_ms),
            gbm,
            layouts,
            full,
            start,
            size: start,
            buffers: Vec::new(),
            set: 0,
            cache: ShrinkCache::default(),
            last_begun: None,
            owed: None,
            is_changed: false,
            is_first: has_rules,
            again: None,
            recent: VecDeque::new(),
            own: VecDeque::new(),
            card_done: None,
            copier,
            line: None,
            log: Log::default(),
        };
        if let (Some(picture), Some(path)) = (picture, asked) {
            shown.line = Some(Line::new(self, picture, &path).map_err(|e| format!("{path}: {e}"))?);
        } else {
            shown.make(renderer)?;
        }
        let told = json!({"size": [shown.size.w, shown.size.h], "buffers": shown.told_as()});
        self.shown = Some(shown);
        self.passes = Passes { is_on: true, ..Default::default() };
        self.schedule_redraw();
        Ok(told)
    }

    /// No second picture any more. The passes are still logged.
    pub fn show_end(&mut self) {
        let Some(mut s) = self.shown.take() else { return };
        if let Some(again) = s.again.take() {
            self.handle.remove(again);
        }
        if let Some(line) = s.line.take() {
            line.end(self);
        }
    }

    /// The person's Stop: this app's picture is over, and the next may ask.
    pub fn show_stop(&mut self) {
        self.on_line(|line, state| line.over(state));
    }

    /// The control command `shown`: what was read since it was last asked.
    pub fn shown_report(&mut self) -> Value {
        self.passes.is_on = true;
        let seen = std::mem::take(&mut self.passes.seen);
        let first = seen.front().map(|(at, ..)| *at);
        let passes: Vec<Value> = seen
            .into_iter()
            .filter_map(|(at, aimed, done)| Some(json!([after(at, first?), after(done?, at), aimed.map(|aimed| after(done.unwrap(), aimed))])))
            .collect();
        let picture = self.shown.as_mut().map(|s| {
            let log = std::mem::take(&mut s.log);
            json!({
                "size": [s.size.w, s.size.h], "buffers": s.told_as(), "pictures": log.pictures, "copies": log.copies, "mapped": log.mapped, "no_room": log.no_room,
                "no_time": log.no_time, "no_buffer": log.no_buffer, "lent": s.buffers.iter().filter(|b| b.whose == Whose::Reader).count(), "failed": log.failed, "is_read": s.line.as_ref().is_none_or(|l| l.is_read),
            })
        });
        json!({"passes": passes, "picture": picture})
    }

    /// The control command `shown_picture`: what lies in the last buffer that the card was done with.
    pub fn shown_picture(&mut self) -> Result<(u32, u32, Vec<u8>), String> {
        let s = self.shown.as_mut().ok_or("nothing is shown")?;
        let Backend::Headless(Headless { gfx: HeadlessGfx::Gles { renderer: r, .. }, .. }) = &mut self.backend else { return Err("OpenGL ES alone".into()) };
        let store = &mut s.buffers.iter_mut().find(|b| b.whose == Whose::Reader).ok_or("no picture yet")?.store;
        let target = match store {
            Store::Card(d) => r.bind(d),
            Store::Plain(b, _) => r.bind(b),
        }
        .map_err(|e| e.to_string())?;
        Ok((s.size.w as u32, s.size.h as u32, crate::render::read_back(r, &target, s.size)?))
    }

    fn picture_size(&self, screen: ScreenId, what: What) -> Result<Size<i32, Physical>, String> {
        let output = &self.screens[screen].output;
        let scale = output.current_scale().fractional_scale();
        match what {
            What::Window(id) => {
                let w = self.space.all().find(|w| crate::state::win_id(w) == id).ok_or("no such window")?;
                let at = crate::render::window_box(&self.space, &self.frame_draws, w).ok_or("a window with no place")?;
                Ok(at.size.to_physical_precise_round(scale))
            }
            _ => {
                let px = output.current_mode().ok_or("a screen with no size")?.size;
                let down = (MOST.0 as f64 / px.w as f64).min(MOST.1 as f64 / px.h as f64).min(1.0);
                // (A copy is made smaller by the card; drawn again, the elements are, at a scale that fits.)
                Ok(if down < 1.0 { half(px) } else { px })
            }
        }
    }

    /// A pass's own log: begun at `began`, for the refresh at `aimed`; and the card's word for it.
    pub fn pass_aimed(&mut self, began: Instant, aimed: Option<Instant>) {
        if self.passes.is_on {
            if self.passes.seen.len() == 4096 {
                self.passes.seen.pop_front();
            }
            self.passes.seen.push_back((began, aimed, None));
        }
    }

    /// The card is done with the pass begun at `began`, by its fence or, with none, by now.
    pub fn pass_signaled(&mut self, began: Instant, fence: Option<BorrowedFd<'_>>) {
        if !self.passes.is_on {
            return;
        }
        let at = fence.map_or_else(Instant::now, signaled_at);
        if let Some(pass) = self.passes.seen.iter_mut().rev().find(|(b, ..)| *b == began) {
            pass.2 = Some(at);
        }
        if let Some(s) = &mut self.shown {
            s.card_done = Some(s.card_done.map_or(at, |was| was.max(at)));
        }
    }

    /// The screen's pass is over: the second picture, if it is its turn. A window that is covered draws with nothing
    /// new on the screen.
    pub fn show_after(&mut self, screen: ScreenId, drawn: bool) {
        if self.shown.as_ref().is_some_and(|s| s.screen == screen && (drawn || s.is_changed)) {
            self.show_next();
        }
    }

    /// The window has drawn. `has_pass`: a screen's pass comes for it, and the picture after that; there is none for a
    /// window on another desktop.
    pub fn show_commit(&mut self, window: &Window, has_pass: bool) {
        let Some(s) = self.shown.as_mut().filter(|s| matches!(s.what, What::Window(id) if id == crate::state::win_id(window))) else { return };
        s.is_changed = true;
        if !has_pass {
            self.show_later(Duration::ZERO);
        }
    }

    fn show_later(&mut self, wait: Duration) {
        let Some(s) = &mut self.shown else { return };
        s.owed.get_or_insert_with(Instant::now);
        if s.again.is_none() {
            let timer = self.handle.insert_source(Timer::from_duration(wait), |_, _, state| {
                if let Some(s) = &mut state.shown {
                    s.again = None;
                    if s.owed.is_some() {
                        state.show_next();
                    }
                }
                TimeoutAction::Drop
            });
            s.again = timer.ok();
        }
    }

    fn show_next(&mut self) {
        let now = Instant::now();
        let Some(s) = &self.shown else { return };
        let screen = s.screen;
        if let What::Window(id) = s.what
            && s.line.is_some()
            && !self.space.all().any(|w| crate::state::win_id(w) == id)
        {
            return self.show_stop();
        }
        if s.buffers.is_empty() || s.line.as_ref().is_some_and(|l| !l.is_read) || self.lock.cover(1.0).is_some() {
            return;
        }
        // A pass comes a little early or late: half a refresh is not worth leaving one out.
        let frame = self.frame_duration(screen);
        if let Some(wait) = s.last_begun.and_then(|at| (at + EACH).checked_duration_since(now)).filter(|wait| *wait > frame / 2) {
            return self.show_later(wait);
        }
        let is_overdue = s.owed.is_some_and(|since| now.saturating_duration_since(since) >= OWED);
        let has_room = self.screens[screen].pace.next_pass(now, frame).is_none_or(|next| now + s.longest(now) <= next);
        if s.has_rules && !has_room && !is_overdue {
            self.shown.as_mut().unwrap().log.no_time += 1;
            return self.show_later(frame);
        }
        let Some(i) = s.buffers.iter().position(|b| b.whose == Whose::Free) else {
            let s = self.shown.as_mut().unwrap();
            s.log.no_buffer += 1;
            s.owed.get_or_insert(now); // `show_free` tries again
            return;
        };
        let mut s = self.shown.take().unwrap();
        let input = scene_input!(self, screen, None);
        let Backend::Headless(h) = &mut self.backend else { return };
        let drawn = s.draw(h, &input, i);
        let begun = Begun { buffer: i, set: s.set, at: now, hand_in: now.elapsed(), written_out: None };
        (s.last_begun, s.owed, s.is_changed) = (Some(now), None, false);
        s.log.no_room += u32::from(s.has_rules && !has_room);
        match drawn {
            Ok((fence, written_out)) => {
                s.buffers[i].whose = Whose::Drawn;
                let what = s.what;
                self.shown = Some(s);
                if let What::Window(id) = what {
                    self.answer_pictured(id);
                }
                self.show_when_done(Begun { written_out, ..begun }, fence);
            }
            Err(e) => {
                tracing::warn!("a second picture: {e}");
                s.log.failed = Some(e);
                self.shown = Some(s);
            }
        }
    }

    /// The card's word is waited for beside everything else, never here.
    fn show_when_done(&mut self, begun: Begun, fence: Option<OwnedFd>) {
        let mut begun = Some(begun);
        let Some(fence) = fence else { return self.show_done(begun.take().unwrap(), Instant::now()) };
        let waits = self.handle.insert_source(Generic::new(fence, Interest::READ, Mode::OneShot), move |_, fence, state| {
            if let Some(begun) = begun.take() {
                state.show_done(begun, signaled_at(fence.as_fd()));
            }
            Ok(PostAction::Remove)
        });
        if let Err(e) = waits {
            tracing::error!("a second picture's fence cannot be waited for: {e}");
        }
    }

    fn show_done(&mut self, begun: Begun, done: Instant) {
        let start = self.start;
        let Some(s) = &mut self.shown else { return };
        if begun.set != s.set {
            return;
        }
        // The card had the screen's own frame before it: its time for this one begins after that.
        let from = s.card_done.filter(|at| *at < done).map_or(begun.at, |at| at.max(begun.at));
        let own = done.saturating_duration_since(from);
        let until = done.saturating_duration_since(begun.at);
        s.card_done = Some(done);
        s.log.pictures.push([after(begun.at, start), ms(begun.hand_in), ms(own), ms(until), s.size.w as f64]);
        let i = begun.buffer;
        s.buffers[i].whose = Whose::Reader;
        let (mut busy, mut copy) = (Duration::ZERO, None);
        if let (Some(written), Store::Plain(_, plain)) = (begun.written_out, &s.buffers[i].store) {
            let from = Instant::now();
            let Backend::Headless(Headless { gfx: HeadlessGfx::Gles { renderer, .. }, .. }) = &mut self.backend else { return };
            match renderer.map_texture(&written).map(std::ptr::from_ref) {
                Ok(bytes) if s.memory == Memory::Elsewhere => copy = Some(Copying { buffer: i, from: bytes, into: plain.clone(), _written: written }),
                // SAFETY: `written` lives, so it is mapped.
                Ok(bytes) => plain.fill(unsafe { &*bytes }),
                Err(e) => s.log.failed = Some(format!("reading back: {e}")),
            }
            busy = from.elapsed();
            if copy.is_none() {
                s.log.copies.push(ms(busy));
            }
            s.log.mapped.push(ms(busy));
        }
        // What this thread does with it counts: the screen's next frame waits for that as it does for the card.
        s.recent.retain(|(at, _)| begun.at.saturating_duration_since(*at) < RECENT);
        s.recent.push_back((begun.at, until + busy));
        s.own.push_back(own + busy);
        if s.own.len() > 30 {
            s.own.pop_front();
        }
        if s.has_rules && s.own.len() >= if s.is_first { FIRST } else { 30 } {
            let mut own: Vec<Duration> = s.own.iter().copied().collect();
            own.sort();
            let middle = own[own.len() / 2];
            let size = match s.is_first {
                true if middle * 4 <= LONG => s.full,
                false if middle > LONG => half(s.full),
                _ => s.size,
            };
            s.is_first = false;
            if size != s.size {
                s.size = size;
                s.own.clear();
                s.recent.clear();
                return self.show_made_again();
            }
        }
        match copy {
            Some(copy) => _ = s.copier.send(copy), // it comes back to `show_ready`
            None => self.show_ready(i),
        }
    }

    /// Buffer `i` holds a finished picture: it is the reader's.
    fn show_ready(&mut self, i: usize) {
        let Some(s) = &self.shown else { return };
        if let Some(line) = &s.line {
            return line.tell(&[READY, i as u32, 0], &[]);
        }
        let set = s.set;
        let _ = self.handle.insert_source(Timer::from_duration(s.hold), move |_, _, state| {
            state.show_free(set, i);
            TimeoutAction::Drop
        });
    }

    /// The reader has given buffer `i` back.
    fn show_free(&mut self, set: u32, i: usize) {
        let Some(s) = &mut self.shown else { return };
        if set != s.set || i >= s.buffers.len() {
            return;
        }
        s.buffers[i].whose = Whose::Free;
        if s.owed.is_some() && s.again.is_none() {
            self.show_next();
        }
    }

    /// The size has changed: other buffers; with a line, the app is asked about them again.
    fn show_made_again(&mut self) {
        // The picture that was in the old ones is not shown to anybody any more.
        self.show_later(Duration::ZERO);
        let Some(s) = &mut self.shown else { return };
        if let Some(line) = &mut s.line {
            s.buffers.clear();
            s.set += 1;
            line.offer(s.size, &s.layouts, s.gbm.is_some());
            return;
        }
        let Backend::Headless(Headless { gfx: HeadlessGfx::Gles { renderer, .. }, .. }) = &mut self.backend else { return };
        if let Err(e) = s.make(renderer) {
            tracing::warn!("a second picture: {e}");
            s.log.failed = Some(e);
        }
    }
}

fn half(size: Size<i32, Physical>) -> Size<i32, Physical> {
    (size.w / 2, size.h / 2).into()
}

// ---------------------------------------------------------------------------
// The line to the picture process, and the one to the portal's side
// ---------------------------------------------------------------------------

/// One app's picture. (The trial shows the same source to one app at a time.)
pub struct Line {
    program: String,
    /// The portal's side, once it has come.
    portal: Option<OwnedFd>,
    process: Option<(OwnedFd, Child, RegistrationToken)>,
    session: String,
    /// The process's connection to PipeWire: a plain socket, opened by us. How a picture ends is
    /// described elsewhere.
    connection: Option<OwnedFd>,
    kept: HashMap<String, Option<OwnedFd>>,
    offered: Size<i32, Physical>,
    is_read: bool,
    rate: Cell<u32>,
}

fn send(to: BorrowedFd<'_>, bytes: &[u8], fds: &[BorrowedFd<'_>]) -> io::Result<()> {
    let raw: Vec<i32> = fds.iter().map(|f| f.as_raw_fd()).collect();
    let mut control = [0u64; 16];
    let mut io = libc::iovec { iov_base: bytes.as_ptr() as *mut _, iov_len: bytes.len() };
    // SAFETY: `msg` points at `io` and `control`, which outlive the call; the control message is
    // within `control` (at most 12 descriptors), and is as cmsg(3) has it.
    unsafe {
        let mut msg: libc::msghdr = std::mem::zeroed();
        (msg.msg_iov, msg.msg_iovlen) = (&mut io, 1);
        if !raw.is_empty() {
            let len = std::mem::size_of_val(&raw[..]);
            msg.msg_control = control.as_mut_ptr().cast();
            msg.msg_controllen = libc::CMSG_SPACE(len as u32) as _;
            let head = libc::CMSG_FIRSTHDR(&msg);
            ((*head).cmsg_level, (*head).cmsg_type, (*head).cmsg_len) = (libc::SOL_SOCKET, libc::SCM_RIGHTS, libc::CMSG_LEN(len as u32) as _);
            std::ptr::copy_nonoverlapping(raw.as_ptr().cast::<u8>(), libc::CMSG_DATA(head), len);
        }
        if libc::sendmsg(to.as_raw_fd(), &msg, libc::MSG_NOSIGNAL | libc::MSG_DONTWAIT) < 0 {
            return Err(io::Error::last_os_error());
        }
    }
    Ok(())
}

/// One packet. Empty: the other end has gone.
fn receive(from: BorrowedFd<'_>) -> Vec<u8> {
    let mut bytes = vec![0u8; 4096];
    // SAFETY: at most `len` bytes are written into `bytes`.
    let n = unsafe { libc::recv(from.as_raw_fd(), bytes.as_mut_ptr().cast(), bytes.len(), libc::MSG_DONTWAIT) };
    bytes.truncate(n.max(0) as usize);
    bytes
}

/// A socket that keeps its packets apart, at `path`: listening, or connected.
fn listening(path: &str) -> io::Result<OwnedFd> {
    let _ = std::fs::remove_file(path);
    // SAFETY: a descriptor of our own, and an address within `sun_path`.
    unsafe {
        let fd = libc::socket(libc::AF_UNIX, libc::SOCK_SEQPACKET | libc::SOCK_CLOEXEC | libc::SOCK_NONBLOCK, 0);
        if fd < 0 {
            return Err(io::Error::last_os_error());
        }
        let fd = OwnedFd::from_raw_fd(fd);
        let mut at: libc::sockaddr_un = std::mem::zeroed();
        at.sun_family = libc::AF_UNIX as _;
        if path.len() >= at.sun_path.len() {
            return Err(io::Error::other("a path too long"));
        }
        std::ptr::copy_nonoverlapping(path.as_ptr(), at.sun_path.as_mut_ptr().cast(), path.len());
        let len = std::mem::size_of::<libc::sockaddr_un>() as u32;
        if libc::bind(fd.as_raw_fd(), (&raw const at).cast(), len) < 0 || libc::listen(fd.as_raw_fd(), 4) < 0 {
            return Err(io::Error::last_os_error());
        }
        Ok(fd)
    }
}

impl Line {
    fn new(state: &mut Comp, program: String, path: &str) -> io::Result<Line> {
        let source = Generic::new(listening(path)?, Interest::READ, Mode::Level);
        let added = state.handle.insert_source(source, |_, listener, state| {
            // SAFETY: a new descriptor, ours.
            let portal = unsafe {
                let fd = libc::accept4(listener.as_raw_fd(), std::ptr::null_mut(), std::ptr::null_mut(), libc::SOCK_CLOEXEC);
                if fd < 0 {
                    return Ok(PostAction::Continue);
                }
                OwnedFd::from_raw_fd(fd)
            };
            state.portal_came(portal);
            Ok(PostAction::Continue)
        });
        added.map_err(|e| io::Error::other(e.to_string()))?;
        Ok(Line {
            program,
            portal: None,
            process: None,
            session: String::new(),
            connection: None,
            kept: HashMap::new(),
            offered: Size::default(),
            is_read: false,
            rate: Cell::new(60),
        })
    }

    fn tell(&self, words: &[u32], fds: &[BorrowedFd<'_>]) {
        let Some((line, ..)) = &self.process else { return };
        let bytes: Vec<u8> = words.iter().flat_map(|w| w.to_ne_bytes()).collect();
        if let Err(e) = send(line.as_fd(), &bytes, fds) {
            tracing::warn!("the picture process is not told: {e}");
        }
    }

    fn tell_portal(&self, text: &str, fds: &[BorrowedFd<'_>]) {
        if let Some(portal) = &self.portal {
            let _ = send(portal.as_fd(), text.as_bytes(), fds);
        }
    }

    fn offer(&mut self, size: Size<i32, Physical>, layouts: &[Modifier], is_card: bool) {
        self.offered = size;
        // The implicit layout means something to this driver alone: it is not offered.
        let layouts: Vec<u64> = layouts.iter().filter(|m| **m != Modifier::Invalid && is_card).map(|m| u64::from(*m)).take(300).collect();
        let mut words = vec![SOURCE, size.w as u32, size.h as u32, self.rate.get(), layouts.len() as u32];
        words.extend(layouts.iter().flat_map(|m| [FORMAT as u32, *m as u32, (*m >> 32) as u32]));
        self.tell(&words, &[]);
    }

    /// The whole of it goes: `show_end`.
    fn end(mut self, state: &mut Comp) {
        self.over(state);
    }

    /// This app's picture is over. How a picture ends is described elsewhere.
    fn over(&mut self, state: &mut Comp) {
        self.is_read = false;
        let Some((line, mut child, token)) = self.process.take() else { return };
        state.handle.remove(token);
        drop(line);
        // (Reaped beside everything else: it ends by itself, as its line has.)
        std::thread::spawn(move || child.wait());
        let session = std::mem::take(&mut self.session);
        self.kept.insert(session.clone(), self.connection.take());
        self.tell_portal(&format!("over {session}"), &[]);
    }
}

impl Comp {
    /// `f` on the line, which is taken out for as long.
    fn on_line<T>(&mut self, f: impl FnOnce(&mut Line, &mut Comp) -> T) -> Option<T> {
        let mut line = self.shown.as_mut()?.line.take()?;
        let done = f(&mut line, self);
        self.shown.as_mut()?.line = Some(line);
        Some(done)
    }

    fn portal_came(&mut self, portal: OwnedFd) {
        let Ok(watched) = portal.try_clone() else { return };
        let _ = self.handle.insert_source(Generic::new(watched, Interest::READ, Mode::Level), |_, fd, state| {
            let bytes = receive(fd.as_fd());
            let text = String::from_utf8_lossy(&bytes).into_owned();
            state.portal_said(&text);
            Ok(if text.is_empty() { PostAction::Remove } else { PostAction::Continue })
        });
        self.on_line(|line, _| {
            line.portal = Some(portal);
            for session in line.kept.keys() {
                line.tell_portal(&format!("over {session}"), &[]);
            }
        });
    }

    fn portal_said(&mut self, text: &str) {
        match text.split_once(' ') {
            Some(("ask", session)) => {
                let started = self.on_line(|line, state| line.start(state, session));
                if let Some(Err(e)) = started {
                    tracing::warn!("the picture process does not start: {e}");
                    self.on_line(|line, _| line.tell_portal(&format!("over {session}"), &[]));
                    return;
                }
                let Some(s) = &mut self.shown else { return };
                (s.size, s.is_first, s.buffers) = (s.start, s.has_rules, Vec::new());
                s.own.clear();
                s.recent.clear();
                s.set += 1;
                self.show_made_again();
            }
            Some(("closed", session)) => {
                self.on_line(|line, state| {
                    if line.session == session {
                        line.over(state);
                    }
                    line.kept.remove(session);
                });
            }
            _ => {
                self.on_line(|line, state| {
                    line.portal = None;
                    line.over(state);
                });
            }
        }
    }

    fn picture_said(&mut self) {
        let Some(line) = self.shown.as_ref().and_then(|s| s.line.as_ref()) else { return };
        let Some((fd, ..)) = &line.process else { return };
        let bytes = receive(fd.as_fd());
        let words: Vec<u32> = bytes.chunks_exact(4).map(|w| u32::from_ne_bytes(w.try_into().unwrap())).collect();
        match words[..] {
            [NODE, node] => {
                let size = line.offered;
                let fds: Vec<_> = line.connection.iter().map(|c| c.as_fd()).collect();
                line.tell_portal(&format!("stream {} {node} {} {}", line.session, size.w, size.h), &fds);
            }
            [LAYOUT, _, n, ref layouts @ ..] => {
                let layouts = layouts.chunks_exact(2).take(n as usize).map(|m| Modifier::from(m[0] as u64 | (m[1] as u64) << 32)).collect();
                self.picture_agreed(layouts);
            }
            [FREE, i] => {
                if let Some(set) = self.shown.as_ref().map(|s| s.set) {
                    self.show_free(set, i as usize);
                }
            }
            [READ, is_read] => {
                self.on_line(|line, _| line.is_read = is_read != 0);
                self.show_later(Duration::ZERO);
            }
            _ => {
                // Its end: it has gone by itself.
                self.on_line(|line, state| line.over(state));
            }
        }
    }

    /// The app takes these layouts (none: plain memory). One is made to test it, then three; what
    /// cannot be made ends in plain memory.
    fn picture_agreed(&mut self, layouts: Vec<Modifier>) {
        let Some(s) = &mut self.shown else { return };
        let Backend::Headless(Headless { gfx: HeadlessGfx::Gles { renderer, .. }, .. }) = &mut self.backend else { return };
        s.memory = if layouts.is_empty() || s.gbm.is_none() { Memory::Elsewhere } else { Memory::Card };
        let all = std::mem::replace(&mut s.layouts, layouts);
        let mut made = s.make(renderer);
        if let (Err(e), Memory::Card) = (&made, s.memory) {
            tracing::warn!("a picture in plain memory: {e}");
            s.memory = Memory::Elsewhere;
            made = s.make(renderer);
        }
        s.layouts = all;
        if let Err(e) = made {
            s.log.failed = Some(e);
            return;
        }
        let mut words = Vec::new();
        let mut fds = Vec::new();
        for b in &s.buffers {
            match &b.store {
                Store::Card(d) => {
                    let m = u64::from(d.format().modifier);
                    if words.is_empty() {
                        words.extend([MADE, 1, FORMAT as u32, m as u32, (m >> 32) as u32, BUFFERS as u32, d.num_planes() as u32]);
                    }
                    words.extend(d.offsets().zip(d.strides()).flat_map(|(o, s)| [o, s]));
                    fds.extend(d.handles());
                }
                Store::Plain(_, p) => {
                    if words.is_empty() {
                        words.extend([MADE, 0, FORMAT as u32, 0, 0, BUFFERS as u32, 1]);
                    }
                    words.extend([0, s.size.w as u32 * 4]);
                    fds.push(p.file.as_fd());
                }
            }
        }
        tracing::info!("a second picture's buffers: {}", s.told_as());
        if let Some(line) = &s.line {
            line.tell(&words, &fds);
        }
        // They are the reader's until it gives each to us for the first time.
        for b in &mut s.buffers {
            b.whose = Whose::Reader;
        }
    }
}

impl Line {
    fn start(&mut self, state: &mut Comp, session: &str) -> io::Result<()> {
        self.over(state);
        let at = format!("{}/pipewire-0", std::env::var("XDG_RUNTIME_DIR").unwrap_or_default());
        let connection = OwnedFd::from(std::os::unix::net::UnixStream::connect(at)?);
        let mut pair = [0i32; 2];
        // SAFETY: two new descriptors, ours.
        let (ours, theirs) = unsafe {
            if libc::socketpair(libc::AF_UNIX, libc::SOCK_SEQPACKET | libc::SOCK_CLOEXEC, 0, pair.as_mut_ptr()) < 0 {
                return Err(io::Error::last_os_error());
            }
            (OwnedFd::from_raw_fd(pair[0]), OwnedFd::from_raw_fd(pair[1]))
        };
        let given = [theirs.as_raw_fd(), connection.as_raw_fd()];
        let mut cmd = Command::new(&self.program);
        cmd.args(given.map(|fd| fd.to_string())).stdin(Stdio::null());
        crate::session::unblock_signals_in_child(&mut cmd);
        // SAFETY: only async-signal-safe calls between fork and exec.
        unsafe {
            cmd.pre_exec(move || {
                for fd in given {
                    if libc::fcntl(fd, libc::F_SETFD, 0) < 0 {
                        return Err(io::Error::last_os_error());
                    }
                }
                Ok(())
            });
        }
        let child = cmd.spawn()?;
        let watched = ours.try_clone()?;
        let token = state
            .handle
            .insert_source(Generic::new(watched, Interest::READ, Mode::Level), |_, _, state| {
                state.picture_said();
                Ok(PostAction::Continue)
            })
            .map_err(|e| io::Error::other(e.to_string()))?;
        self.process = Some((ours, child, token));
        self.session = session.to_string();
        self.connection = Some(connection);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use smithay::reexports::drm::{self, buffer::Buffer as _, control::Device as _};

    struct Card(File);
    impl AsFd for Card {
        fn as_fd(&self) -> BorrowedFd<'_> {
            self.0.as_fd()
        }
    }
    impl drm::Device for Card {}
    impl drm::control::Device for Card {}

    /// Asked 20 ms after the card was done, the fence still says when that was. With the kernel's vgem, whose fences a
    /// program ends (test/shown/pack/job.sh).
    #[test]
    #[ignore = "needs vgem's node in ROUGE_SHOWN_CARD"]
    fn a_fence_says_when_the_card_was_done() {
        let path = std::env::var_os("ROUGE_SHOWN_CARD").expect("ROUGE_SHOWN_CARD");
        let card = Card(File::options().read(true).write(true).open(path).unwrap());
        let picture = card.create_dumb_buffer((64, 64), drm::buffer::DrmFourcc::Xrgb8888, 32).unwrap();
        let fd = card.buffer_to_prime_fd(picture.handle(), drm::CLOEXEC | drm::RDWR).unwrap();
        let mut attach = [u32::from(picture.handle()), 1, 0, 0];
        let mut export = [1u32, u32::MAX];
        // SAFETY: vgem's "attach a fence" and the kernel's "the buffer's fences as a file": 16 and 8 bytes, as given.
        let fence = unsafe {
            assert_eq!(libc::ioctl(card.0.as_raw_fd(), 0xc010_6441u64 as _, attach.as_mut_ptr()), 0, "{}", io::Error::last_os_error());
            assert_eq!(libc::ioctl(fd.as_raw_fd(), 0xc008_6202u64 as _, export.as_mut_ptr()), 0, "{}", io::Error::last_os_error());
            OwnedFd::from_raw_fd(export[1] as i32)
        };
        std::thread::sleep(Duration::from_millis(5));
        let end = [attach[2], 0];
        // SAFETY: vgem's "the fence has ended": 8 bytes, as given.
        unsafe { assert_eq!(libc::ioctl(card.0.as_raw_fd(), 0x4008_6442u64 as _, end.as_ptr()), 0, "{}", io::Error::last_os_error()) };
        let ended = Instant::now();
        std::thread::sleep(Duration::from_millis(20));
        let told = signaled_at(fence.as_fd());
        assert!(after(ended, told).abs() < 1.0, "{} ms from the end", after(told, ended));
    }
}
