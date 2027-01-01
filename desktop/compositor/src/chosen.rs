//! The picture that the person has chosen as the wallpaper (T1528), from its file to the pixels that
//! wallpaper.rs shows.
//!
//! - **The choice** is a line of the desktop's own settings: `~/config/desktop/wallpaper.json`,
//!   `{"picture":"NAME"}`, where NAME is a copy in the folder `wallpapers` beside it. The system
//!   helper makes both (desktop/system/helper/src/wallpaper.rs), and we read them only. The name has no
//!   slash and no dot, so no other file can be meant. No file, or no key: the gradient.
//! - **The picture is never decoded here.** The base's picture helper does it (os/docs/picture-helper.md),
//!   in a sandbox of its own: it is given the open copy, and asked for exactly the pixels of a pass,
//!   covered and cropped at the middle.
//! - **Its answer is believed only when it is whole**: the size that was asked for, every byte and not
//!   one more, and an end without failure. It comes through a pipe into memory of ours, so that
//!   nobody can change or shorten it once it was checked, as shared memory could be.
//! - **On a thread of its own**, one picture at a time. What is no longer wanted (another choice,
//!   another size) is ended. The compositor's loop takes the finished pixels, and hands them to the
//!   renderer in parts between frames (wallpaper.rs).
//! - **A choice is shown** when every screen's picture of it is on the card (`wallpaper_settle`), by a
//!   fade (wallpaper.rs). The session's first is shown as each comes, with none.
//! - **A picture that does not come** is said once in the log and not asked for again until another is
//!   chosen. Another choice than the one shown changes nothing then: the one shown stays. The
//!   session's first gives the gradient, and one size of several the picture there is, stretched.
//!
//! The sign-in screen starts none of this, and the locked screen shows none of it (lock.rs).

use std::{
    ffi::OsString,
    fs::File,
    io::{self, BufRead, BufReader, Read},
    os::{fd::AsRawFd, unix::fs::OpenOptionsExt},
    path::{Path, PathBuf},
    process::{ChildStdout, Command, Stdio},
    sync::{
        Arc,
        atomic::{AtomicU64, Ordering},
        mpsc,
    },
    thread,
    time::{Duration, Instant},
};

use smithay::{
    reexports::calloop::{
        channel::{Event, Sender, channel},
        timer::{TimeoutAction, Timer},
    },
    utils::{Physical, Size},
};

use crate::{
    screens::{SCREENS_MAX, ScreenId},
    shortcut_key,
    state::Comp,
    test_hooks::{self, Hook},
    wallpaper::{Coarse, FADE_END, Wallpaper, mean, over_gradient, share_at},
};

const NAME: &str = "wallpaper.json";
const COPIES: &str = "wallpapers";
const HELPER: &str = "/usr/libexec/rouge/picture-helper";
/// The kinds of pictures taken, as in desktop/system/helper/src/wallpaper.rs.
const KINDS: &str = "jpeg,png,webp,avif,jxl,tiff,bmp,gif";
/// The most the helper gives: a side, and pixels in all.
const SIDE_MOST: f64 = 8192.0;
const PIXELS_MOST: f64 = (32 << 20) as f64;
/// The longest first line of its answer, with its newline.
const LINE_MOST: u64 = 1024;
/// It ends by itself after 10 seconds. This is for one that does not.
const TIME: Duration = Duration::from_secs(15);
/// How long a picture that nobody wants any more may go on.
const LOOK: Duration = Duration::from_millis(100);
/// The helper's words for an error (os/docs/picture-helper.md, "Errors").
const WORDS: [&str; 9] = ["unsupported", "damaged", "noSuchPage", "tooLarge", "outOfTime", "cannotConfine", "locked", "badRequest", "failed"];
/// Between two parts given to the renderer: whatever else is due comes first.
const PART_PAUSE: Duration = Duration::from_millis(1);

/// One picture asked of the thread.
struct Ask {
    turn: u64,
    /// The copy; None: the gradient, after a picture.
    name: Option<String>,
    px: Size<i32, Physical>,
    /// The session's first is wanted soon; any other leaves the processors to what is shown.
    is_first: bool,
}

/// A finished picture: XRGB8888, `size` pixels with nothing between the rows.
pub struct Loaded {
    pub name: Option<String>,
    /// The pass it was asked for.
    pub px: Size<i32, Physical>,
    pub size: (i32, i32),
    pub pixels: Vec<u8>,
    /// Its mean, and its colors by place (wallpaper.rs).
    pub color: [u8; 3],
    pub coarse: Coarse,
    took: Duration,
}

/// Every ask that is still wanted has one.
struct Answer {
    turn: u64,
    made: Result<Loaded, Unmade>,
}

struct Unmade {
    why: String,
    /// The file names another by now.
    is_replaced: bool,
}

/// What is followed, and how far it is. `Default`: nothing is.
#[derive(Default)]
pub struct Chosen {
    asks: Option<mpsc::Sender<Ask>>,
    /// The number of the last ask: an answer to an earlier one is not wanted any more.
    turn: Arc<AtomicU64>,
    /// What the file names.
    said: Option<String>,
    /// The file has been heard at all.
    is_heard: bool,
    /// This choice is a change the person can watch, and comes by a fade: not the session's first,
    /// and not one made while every screen was dark.
    fades: bool,
    /// The same, or None once it could not be made: what is shown or about to be.
    name: Option<String>,
    /// The size asked for, until its picture is shown.
    under_way: Option<Size<i32, Physical>>,
    /// The sizes that could not be made of `name`.
    failed: Vec<Size<i32, Physical>>,
    /// The passes' sizes when they were last looked at, the main screen's first.
    sizes: [Option<Size<i32, Physical>>; SCREENS_MAX],
    /// The parts' timer is set.
    is_giving: bool,
    pause: Duration,
    /// For the control socket: pictures shown and failed since the start, and what the last took to be
    /// made (the helper's work and ours on it).
    pub loads: u64,
    pub failures: u64,
    pub load_ms: f64,
}

/// What `file` names. None: it cannot be taken, and what was understood before stays.
fn named(file: &Path) -> Option<Option<String>> {
    match shortcut_key::object(file).ok()?.and_then(|file| file.get("picture").cloned()) {
        None | Some(serde_json::Value::Null) => Some(None),
        Some(serde_json::Value::String(name)) if is_name(&name) => Some(Some(name)),
        Some(_) => None,
    }
}

/// The names that the system helper gives.
fn is_name(name: &str) -> bool {
    name.len() == 16 && name.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
}

/// The size asked of the helper for a pass of `px` pixels: the same, or what it gives at most, in
/// the pass's shape.
fn asked(px: Size<i32, Physical>) -> (i32, i32) {
    let (w, h) = (px.w.max(1) as f64, px.h.max(1) as f64);
    let by = (SIDE_MOST / w.max(h)).min((PIXELS_MOST / (w * h)).sqrt()).min(1.0);
    let side = |v: f64| ((v * by) as i32).max(1);
    (side(w), side(h))
}

/// Takes the person's choice from now on. `folder`: instead of the person's, and `wait`: how long a
/// disk takes to be read (both the check's).
pub fn start(state: &mut Comp, folder: Option<OsString>, wait: Duration) -> io::Result<()> {
    let folder = match folder {
        Some(folder) => PathBuf::from(folder),
        None => PathBuf::from(std::env::var_os("HOME").ok_or(io::ErrorKind::NotFound)?).join("config/desktop"),
    };
    let helper = test_hooks::var_os(Hook::PictureHelper).map_or_else(|| HELPER.into(), PathBuf::from);
    state.wallpaper.chosen.pause = test_hooks::parsed(Hook::WallpaperPartMs).map_or(PART_PAUSE, Duration::from_millis);
    let (tell, told) = channel::<Option<String>>();
    state
        .handle
        .insert_source(told, |event, _, state| {
            if let Event::Msg(name) = event {
                state.wallpaper_choose(name);
            }
        })
        .map_err(|e| io::Error::other(e.to_string()))?;
    let (give, given) = channel::<Answer>();
    state
        .handle
        .insert_source(given, |event, _, state| {
            if let Event::Msg(answer) = event {
                state.wallpaper_answer(answer);
            }
        })
        .map_err(|e| io::Error::other(e.to_string()))?;
    let (ask, asks) = mpsc::channel();
    let turn = state.wallpaper.chosen.turn.clone();
    let from = folder.clone();
    thread::Builder::new().name("wallpaper".into()).spawn(move || serve(&from, &helper, asks, &turn, &give))?;
    thread::Builder::new().name("wallpaper-choice".into()).spawn(move || shortcut_key::follow(&folder, NAME, wait, &tell, named))?;
    state.wallpaper.chosen.asks = Some(ask);
    Ok(())
}

/// The thread's work: one ask after another, until nobody is left to ask.
fn serve(folder: &Path, helper: &Path, asks: mpsc::Receiver<Ask>, turn: &AtomicU64, give: &Sender<Answer>) {
    for ask in asks {
        let is_over = || turn.load(Ordering::Relaxed) != ask.turn;
        if is_over() {
            continue;
        }
        let from = Instant::now();
        let size = if ask.name.is_some() { asked(ask.px) } else { (ask.px.w, ask.px.h) };
        let pixels = match &ask.name {
            Some(name) => picture(&folder.join(COPIES).join(name), helper, size, ask.is_first, &is_over),
            // The gradient is what is seen through a picture that is clear all over.
            None => room(size).map(|mut pixels| {
                pixels.resize(bytes(size), 0);
                pixels
            }),
        };
        let pixels = pixels.map(|mut pixels| {
            over_gradient(&mut pixels, size.0 as usize, size.1 as usize);
            pixels
        });
        let made = match pixels {
            Ok(pixels) => Ok(Loaded { color: mean(&pixels), coarse: Coarse::of(&pixels, (size.0 as usize, size.1 as usize)), name: ask.name, px: ask.px, size, pixels, took: from.elapsed() }),
            Err(why) => {
                // A copy goes when another is chosen, which the loop hears a moment later: it is given that.
                let is_replaced = ask.name.is_some() && named(&folder.join(NAME)).is_some_and(|name| name != ask.name);
                let end = Instant::now() + LOOK;
                while is_replaced && !is_over() && Instant::now() < end {
                    thread::sleep(Duration::from_millis(5));
                }
                Err(Unmade { why, is_replaced })
            }
        };
        if !is_over() && give.send(Answer { turn: ask.turn, made }).is_err() {
            return;
        }
    }
}

fn bytes(size: (i32, i32)) -> usize {
    size.0 as usize * size.1 as usize * 4
}

/// Memory for a picture of `size`, and a byte. It is always asked for as more than 32 MB, of which
/// nothing is taken that is not used: so much the C library gets from the system by itself, and
/// gives back as it is let go of. Less, it would keep for the next picture (mallopt(3),
/// M_MMAP_THRESHOLD).
fn room(size: (i32, i32)) -> Result<Vec<u8>, String> {
    let mut pixels = Vec::new();
    pixels.try_reserve_exact((bytes(size) + 1).max(33 << 20)).map_err(|_| "no memory for it")?;
    Ok(pixels)
}

/// The copy's picture at exactly `size` pixels, as the helper answers it (RGBA, the alpha straight).
/// An error is a word or a few for the log.
fn picture(copy: &Path, helper: &Path, size: (i32, i32), is_first: bool, is_over: &dyn Fn() -> bool) -> Result<Vec<u8>, String> {
    let file = File::options()
        .read(true)
        .custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK | libc::O_NOCTTY)
        .open(copy)
        .map_err(|e| format!("the desktop's copy cannot be opened: {}", e.kind()))?;
    if !file.metadata().is_ok_and(|m| m.is_file()) {
        return Err("the desktop's copy is not a file".into());
    }
    let mut cmd = Command::new(helper);
    cmd.args(["--fill", &format!("{}x{}", size.0, size.1), "--kinds", KINDS]);
    if !is_first {
        cmd.arg("--background");
    }
    cmd.env_clear().stdin(file).stdout(Stdio::piped()).stderr(Stdio::null());
    crate::session::unblock_signals_in_child(&mut cmd);
    crate::clients::limit_in_child(&mut cmd);
    let mut child = cmd.spawn().map_err(|e| format!("the picture helper does not start: {}", e.kind()))?;
    let until = Instant::now() + TIME;
    let answer = match child.stdout.take() {
        Some(from) => read_answer(Until { from, until, is_over }, size),
        None => Err("the picture helper has no output".into()),
    };
    // An end of its own, after all of a picture, while somebody still wants that; else ours. (Its
    // output is closed by now, by which it also ends.)
    let status = loop {
        match child.try_wait() {
            Ok(None) if answer.is_ok() && Instant::now() < until && !is_over() => thread::sleep(Duration::from_millis(2)),
            Ok(None) | Err(_) => {
                let _ = child.kill();
                break child.wait();
            }
            Ok(Some(status)) => break Ok(status),
        }
    };
    let pixels = answer?;
    if status.is_ok_and(|s| s.success()) { Ok(pixels) } else { Err("the picture helper ended as a failure".into()) }
}

/// The helper's output, read until `until` at the latest, and no longer than somebody wants it.
struct Until<'a> {
    from: ChildStdout,
    until: Instant,
    is_over: &'a dyn Fn() -> bool,
}

impl Read for Until<'_> {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        loop {
            let left = self.until.saturating_duration_since(Instant::now());
            if left.is_zero() || (self.is_over)() {
                return Err(io::ErrorKind::TimedOut.into());
            }
            let mut fd = libc::pollfd { fd: self.from.as_raw_fd(), events: libc::POLLIN, revents: 0 };
            // SAFETY: one pollfd of ours, and its count.
            match unsafe { libc::poll(&mut fd, 1, left.min(LOOK).as_millis() as libc::c_int + 1) } {
                0 => {}
                1.. => return self.from.read(buf),
                _ => {
                    let e = io::Error::last_os_error();
                    if e.kind() != io::ErrorKind::Interrupted {
                        return Err(e);
                    }
                }
            }
        }
    }
}

/// The pixels of a whole answer of `size` (os/docs/picture-helper.md, "What a caller must do").
fn read_answer(from: impl Read, size: (i32, i32)) -> Result<Vec<u8>, String> {
    let unread = |e: io::Error| format!("the picture helper's answer is not read: {}", e.kind());
    let mut from = BufReader::new(from);
    let mut line = Vec::new();
    from.by_ref().take(LINE_MOST).read_until(b'\n', &mut line).map_err(unread)?;
    if line.last() != Some(&b'\n') {
        return Err("the picture helper's answer has no first line".into());
    }
    let says: serde_json::Value = serde_json::from_slice(&line).map_err(|_| "the picture helper's first line is not understood")?;
    if says["protocol"] != 1 {
        return Err("the picture helper speaks another protocol".into());
    }
    if !says["error"].is_null() {
        // One of its words alone: anything else can come from the file.
        return Err(WORDS.into_iter().find(|word| says["error"] == *word).unwrap_or("failed").into());
    }
    if says["width"] != size.0 || says["height"] != size.1 || says["color"] != "srgb" {
        return Err("the picture helper answers another picture than asked".into());
    }
    let (whole, mut pixels) = (bytes(size), room(size)?);
    // One byte more than there may be: there must be none.
    from.take(whole as u64 + 1).read_to_end(&mut pixels).map_err(unread)?;
    if pixels.len() != whole {
        return Err("the picture helper's answer is not one whole picture".into());
    }
    Ok(pixels)
}

impl Wallpaper {
    /// Pictures of what is chosen are shown or wait to be, and not those of another choice alone.
    fn is_shown(&self) -> bool {
        self.pictures.iter().chain(&self.next).any(|p| p.name == self.chosen.name)
    }

    /// The chosen picture is still to come, and none is shown meanwhile.
    pub fn is_awaited(&self) -> bool {
        self.chosen.name.is_some() && !self.has_pictures()
    }

    fn has(&self, px: Size<i32, Physical>) -> bool {
        self.pictures.iter().chain(&self.next).any(|p| p.name == self.chosen.name && p.px == px)
    }

    /// Lets go of the pictures of sizes that no screen has any more. While a size has none of its own the
    /// largest stays, which is what is shown there (`at`): so nothing on a screen changes by this. With
    /// no screen lit, all stay for the next one.
    fn keep(&mut self, sizes: &[Option<Size<i32, Physical>>]) {
        if sizes.iter().all(Option::is_none) {
            return;
        }
        self.next.retain(|p| sizes.contains(&Some(p.px)));
        let is_missing = sizes.iter().flatten().any(|px| self.pictures.iter().all(|p| p.px != *px));
        let largest = self.largest().filter(|_| is_missing).map(|p| p.px);
        self.pictures.retain(|p| sizes.contains(&Some(p.px)) || largest == Some(p.px));
    }

    /// Ends what is under way: the helper, and a picture that the renderer has a part of.
    fn stop(&mut self) {
        self.chosen.turn.fetch_add(1, Ordering::Relaxed);
        self.chosen.under_way = None;
        self.coming = None;
    }
}

impl Comp {
    /// What the file says now.
    fn wallpaper_choose(&mut self, name: Option<String>) {
        let is_seen = !self.lock.is_shut() && self.screens.ids().any(|s| !self.screens[s].is_dark);
        let c = &mut self.wallpaper.chosen;
        let was_heard = std::mem::replace(&mut c.is_heard, true);
        if c.said == name {
            return;
        }
        c.fades = was_heard && is_seen;
        tracing::info!("wallpaper: {}", if name.is_some() { "a picture is chosen" } else { "the gradient is chosen" });
        c.said = name.clone();
        self.wallpaper_show(name);
    }

    /// Shows the copy `name` as soon as it is made; None: the gradient.
    fn wallpaper_show(&mut self, name: Option<String>) {
        let c = &mut self.wallpaper.chosen;
        (c.name, c.failed) = (name, Vec::new());
        if c.name.is_none() {
            self.wallpaper.shown_without.take();
        }
        self.wallpaper.stop();
        // One picture waits at most: the last one chosen.
        self.wallpaper.next.clear();
        self.wallpaper_next();
    }

    /// Shows what waits, once it may be: the pictures of another size of the choice shown at once,
    /// those of another choice when all have come and no fade goes on.
    fn wallpaper_settle(&mut self) {
        let w = &mut self.wallpaper;
        let Some(name) = w.next.first().map(|p| p.name.clone()) else { return };
        let shown = w.pictures.first().and_then(|p| p.name.clone());
        if name == shown && !w.pictures.is_empty() {
            w.pictures.append(&mut w.next);
        } else if !w.chosen.fades {
            // As each comes.
            w.pictures.retain(|p| p.name == name);
            w.pictures.append(&mut w.next);
        } else if w.chosen.under_way.is_some() || w.fade.is_some() {
            return;
        } else {
            let is_faded = self.wallpaper_may_fade();
            self.wallpaper.swap(is_faded);
            if is_faded {
                self.wallpaper_fade_began();
            }
        }
        self.wallpaper_color();
        self.schedule_redraw();
    }

    /// Whether a change is to be watched.
    fn wallpaper_may_fade(&self) -> bool {
        // (A window over all of a screen hides its wallpaper.)
        let is_covered = |s: ScreenId| self.windows_shown(s).any(|w| matches!(crate::mode::mode_of(w), crate::mode::Mode::Fullscreen { .. }));
        !self.reduced_motion
            && !self.lock.is_shut()
            && !self.is_behind()
            && !self.unused.is_off()
            && self.screens.ids().any(|s| !self.screens[s].is_dark && !is_covered(s))
    }

    /// The fade's frames are the screens'; its end is by a timer too, for a screen that draws none.
    fn wallpaper_fade_began(&mut self) {
        let Some(turn) = self.wallpaper.fade.as_ref().map(|f| f.turn) else { return };
        let timer = self.handle.insert_source(Timer::from_duration(FADE_END), move |_, _, state| {
            if state.wallpaper.fade.as_ref().is_some_and(|f| f.turn == turn) && state.wallpaper.held.is_none() {
                state.wallpaper_fade_over();
            }
            TimeoutAction::Drop
        });
        if let Err(e) = timer {
            tracing::warn!("wallpaper: no timer for the fade ({e}): it comes at once");
            self.wallpaper.end_fade();
        }
    }

    /// Before each pass: the fade as far as it is by now.
    pub fn wallpaper_step(&mut self) {
        let w = &mut self.wallpaper;
        let Some(fade) = &mut w.fade else { return };
        let share = share_at(w.held.unwrap_or_else(|| fade.since.elapsed()));
        if share >= 1.0 && w.held.is_none() {
            self.wallpaper_fade_over();
        } else if share != fade.share {
            fade.at(share);
            // The materials' fills with it. No frame is asked for here: the one that is being made
            // has them, and the screens that draw ask for their next (`wallpaper_fades`).
            let main = self.pass_size(self.main_screen()).unwrap_or_default();
            self.wallpaper.color = self.wallpaper.color_at(main);
            self.tint = crate::fill::Tint { by: self.wallpaper.color, turn: self.tint.turn.wrapping_add(1) };
        }
    }

    /// Whether the next frame differs from this one for a fade.
    pub fn wallpaper_fades(&self) -> bool {
        self.wallpaper.fade.is_some() && self.wallpaper.held.is_none()
    }

    fn wallpaper_fade_over(&mut self) {
        self.wallpaper.end_fade();
        self.wallpaper_color();
        self.schedule_redraw();
        // What was chosen meanwhile.
        self.wallpaper_settle();
    }

    /// The check's: every fade held at `t` after its start, or let run, the one held from its start.
    pub fn hold_wallpaper(&mut self, t: Option<Duration>) {
        self.wallpaper.held = t;
        if t.is_none()
            && let Some(fade) = &mut self.wallpaper.fade
        {
            fade.since = Instant::now();
            self.wallpaper_fade_began();
        }
        self.schedule_redraw();
    }

    /// Asks for the next picture that a screen has none for. One at a time: each is as large as the
    /// screen, and ours until the renderer has it.
    fn wallpaper_next(&mut self) {
        let sizes = self.wallpaper_sizes();
        let w = &mut self.wallpaper;
        w.chosen.sizes = sizes;
        w.keep(&sizes);
        // The gradient is made by the first frame that shows it; after a picture it comes the same way as one.
        if w.chosen.name.is_none() && !w.has_pictures() && w.fade.is_none() {
            return;
        }
        let is_wanted = |px: &Size<i32, Physical>| sizes.contains(&Some(*px));
        match w.chosen.under_way {
            Some(px) if is_wanted(&px) => return,
            Some(_) => w.stop(),
            None => {}
        }
        let next = sizes.iter().flatten().find(|px| !w.has(**px) && !w.chosen.failed.contains(px)).copied();
        let Some(px) = next else { return };
        let turn = w.chosen.turn.fetch_add(1, Ordering::Relaxed) + 1;
        let ask = Ask { turn, name: w.chosen.name.clone(), px, is_first: !w.has_pictures() };
        if w.chosen.asks.as_ref().is_some_and(|asks| asks.send(ask).is_ok()) {
            w.chosen.under_way = Some(px);
        }
    }

    /// The pixels of each screen's pass, the main screen's first, each size once.
    fn wallpaper_sizes(&self) -> [Option<Size<i32, Physical>>; SCREENS_MAX] {
        let mut sizes = [None; SCREENS_MAX];
        let mut n = 0;
        for screen in self.screens.ids().filter(|s| !self.screens[*s].is_dark) {
            let px = self.pass_size(screen);
            if px.is_some() && !sizes.contains(&px) {
                sizes[n] = px;
                n += 1;
            }
        }
        sizes
    }

    /// Before each pass: a screen, its size or its scale can be new, and what is drawn before the
    /// picture of that size has come is the one there is, stretched. Nothing is done here but asking.
    pub fn wallpaper_look(&mut self) {
        if self.wallpaper.chosen.asks.is_some() && self.wallpaper_sizes() != self.wallpaper.chosen.sizes {
            self.wallpaper_next();
            self.wallpaper_settle();
            // Another screen can be the main one.
            self.wallpaper_color();
        }
    }

    /// The thread has answered.
    fn wallpaper_answer(&mut self, answer: Answer) {
        if answer.turn != self.wallpaper.chosen.turn.load(Ordering::Relaxed) || self.wallpaper.chosen.under_way.is_none() {
            return;
        }
        match answer.made {
            // It is asked for again: by then another is chosen, or this one is the choice after all.
            Err(Unmade { is_replaced: true, .. }) => {
                self.wallpaper.stop();
                self.wallpaper_next();
            }
            Err(Unmade { why, .. }) => self.wallpaper_failed(&why),
            Ok(loaded) => {
                self.wallpaper.coming = Some(loaded.into());
                if std::mem::replace(&mut self.wallpaper.chosen.is_giving, true) {
                    return;
                }
                let timer = self.handle.insert_source(Timer::immediate(), |_, _, state| {
                    let is_more = state.wallpaper_part();
                    state.wallpaper.chosen.is_giving = is_more;
                    if is_more { TimeoutAction::ToDuration(state.wallpaper.chosen.pause) } else { TimeoutAction::Drop }
                });
                if let Err(e) = timer {
                    self.wallpaper.chosen.is_giving = false;
                    self.wallpaper_failed(&format!("no timer: {e}"));
                }
            }
        }
    }

    /// Gives the renderer the next part of the picture that is coming. False: there is no more.
    fn wallpaper_part(&mut self) -> bool {
        match self.backend.wallpaper_part(&mut self.wallpaper) {
            Ok(None) => self.wallpaper.coming.is_some(),
            Ok(Some(loaded)) => {
                self.wallpaper_came(&loaded);
                false
            }
            Err(why) => {
                self.wallpaper_failed(&format!("the renderer does not take it: {why}"));
                false
            }
        }
    }

    /// The renderer has all of a picture, and the next frame shows it.
    fn wallpaper_came(&mut self, loaded: &Loaded) {
        let c = &mut self.wallpaper.chosen;
        c.under_way = None;
        c.loads += 1;
        c.load_ms = loaded.took.as_secs_f64() * 1000.0;
        tracing::info!("wallpaper: {} of {}x{} in {:.0} ms", if loaded.name.is_some() { "the picture" } else { "the gradient" }, loaded.size.0, loaded.size.1, c.load_ms);
        if let Some(late) = self.wallpaper.shown_without.take() {
            tracing::info!("wallpaper: the desktop was shown {:.0} ms before its picture", late.elapsed().as_secs_f64() * 1000.0);
        }
        self.wallpaper_next();
        self.wallpaper_settle();
    }

    /// One color for all windows, whatever screen they are on: that of the main screen's picture.
    fn wallpaper_color(&mut self) {
        let main = self.pass_size(self.main_screen()).unwrap_or_default();
        self.wallpaper.color = self.wallpaper.color_at(main);
        // (Another picture, though its mean be the same.)
        self.set_tint_anew(self.wallpaper.color);
    }

    /// The picture under way does not come.
    fn wallpaper_failed(&mut self, why: &str) {
        let Some(px) = self.wallpaper.chosen.under_way else { return };
        self.wallpaper.stop();
        self.wallpaper.chosen.failures += 1;
        if self.wallpaper.is_shown() {
            tracing::warn!("wallpaper: no picture of {}x{} ({why}): the one there is, stretched", px.w, px.h);
            self.wallpaper.chosen.failed.push(px);
            self.wallpaper_next();
            self.wallpaper_settle();
            // The screens can be others since the last look.
            self.wallpaper_color();
            self.schedule_redraw();
        } else if self.wallpaper.chosen.fades && self.wallpaper.chosen.name.is_some() {
            tracing::warn!("wallpaper: the chosen picture is not shown ({why}): the one there is stays");
            let w = &mut self.wallpaper;
            w.chosen.name = w.pictures.first().and_then(|p| p.name.clone());
            w.chosen.failed = Vec::new();
            w.shown_without.take();
            self.wallpaper_next();
        } else {
            tracing::warn!("wallpaper: the chosen picture is not shown ({why}): the gradient instead");
            if self.wallpaper.chosen.name.is_some() {
                self.wallpaper_show(None);
            } else {
                // The gradient itself, after a picture: the next frame makes it.
                self.wallpaper.pictures.clear();
                self.wallpaper_color();
                self.schedule_redraw();
            }
        }
    }

    /// The pixels of a screen's pass: the shrink way's picture, or the screen's own.
    fn pass_size(&self, screen: ScreenId) -> Option<Size<i32, Physical>> {
        crate::render::pass_size(&self.screens[screen].output, self.draw_scale(screen), self.max_texture)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_file_names_a_copy_and_nothing_else() {
        let file = std::env::temp_dir().join(format!("rouge-wallpaper-{}", std::process::id()));
        let copy = |name: &str| Some(Some(name.to_string()));
        for (text, name) in [
            (r#"{"picture":"18a5b0c2d3e4f501"}"#, copy("18a5b0c2d3e4f501")),
            (r#"{"picture":"18a5b0c2d3e4f501","later":1}"#, copy("18a5b0c2d3e4f501")),
            (r#"{"picture":null}"#, Some(None)),
            ("{}", Some(None)),
            (r#"{"picture":""}"#, None),
            (r#"{"picture":".."}"#, None),
            (r#"{"picture":"../screen"}"#, None),
            (r#"{"picture":"/etc/passwd"}"#, None),
            (r#"{"picture":"18A5B0C2D3E4F501"}"#, None),
            (r#"{"picture":"18a5b0c2d3e4f50\u0000"}"#, None),
            (r#"{"picture":"18a5"}"#, None),
            (r#"{"picture":"18a5b0c2d3e4f5011"}"#, None),
            (r#"{"picture":18}"#, None),
            ("{", None),
            ("[]", None),
        ] {
            std::fs::write(&file, text).unwrap();
            assert_eq!(named(&file), name, "{text}");
        }
        std::fs::remove_file(&file).unwrap();
        assert_eq!(named(&file), Some(None));
    }

    #[test]
    fn no_more_is_asked_than_the_helper_gives() {
        for (px, size) in [((3840, 2160), (3840, 2160)), ((1, 1), (1, 1)), ((8192, 4096), (8192, 4096)), ((4096, 8192), (4096, 8192)), ((16384, 4), (8192, 2)), ((16384, 1), (8192, 1))] {
            assert_eq!(asked(px.into()), size, "{px:?}");
        }
        for px in [(8192, 4608), (8192, 8192), (16384, 16384), (5793, 5793), (10240, 5760)] {
            let (w, h) = asked(px.into());
            assert!(w <= 8192 && h <= 8192 && w as i64 * h as i64 * 4 <= 128 << 20, "{px:?}: {w}x{h}");
            // Its shape, but for less than a pixel, and not much smaller than it may be.
            assert!((w as f64 * px.1 as f64 / px.0 as f64 - h as f64).abs() < 2.0, "{px:?}: {w}x{h}");
            assert!(w == 8192 || h == 8192 || w as i64 * h as i64 * 4 > 127 << 20, "{px:?}: {w}x{h}");
        }
    }

    #[test]
    fn a_picture_s_memory_is_a_mapping_of_its_own() {
        // (Above what mallopt(3) says of M_MMAP_THRESHOLD, which moves up to 32 MB by itself.)
        assert!(room((3840, 2160)).unwrap().capacity() > 32 << 20);
    }

    const GOOD: &str = "{\"protocol\":1,\"kind\":\"png\",\"width\":4,\"height\":3,\"color\":\"srgb\"}\n";

    fn answer(line: &str, pixels: usize) -> Result<Vec<u8>, String> {
        read_answer(&[line.as_bytes(), &vec![7; pixels][..]].concat()[..], (4, 3))
    }

    #[test]
    fn a_whole_answer_of_the_asked_size_is_taken() {
        assert_eq!(answer(GOOD, 48), Ok(vec![7; 48]));
    }

    #[test]
    fn any_other_answer_is_no_picture() {
        for (line, pixels) in [
            (GOOD, 47),
            (GOOD, 49),
            (GOOD, 0),
            (&GOOD.replace(":4,", ":3,"), 48),
            (&GOOD.replace(":4,", ":3,"), 36),
            (&GOOD.replace(":3,", ":4,"), 48),
            (&GOOD.replace(":4,", ":\"4\","), 48),
            (&GOOD.replace(":4,", ":4.5,"), 48),
            (&GOOD.replace(":4,", ":-4,"), 48),
            (&GOOD.replace("\"width\":4,", ""), 48),
            (&GOOD.replace("srgb", "p3"), 48),
            (&GOOD.replace("\"protocol\":1", "\"protocol\":2"), 48),
            (&GOOD.replace("\"kind\"", "\"error\""), 48),
            (GOOD.trim_end(), 48),
            ("", 0),
            ("\n", 48),
            ("[]\n", 48),
        ] {
            assert!(answer(line, pixels).is_err(), "{line:?} {pixels}");
        }
        assert!(answer(&format!("{}{GOOD}", " ".repeat(1024)), 48).is_err(), "a line too long");
    }

    #[test]
    fn the_log_has_the_helpers_word_alone() {
        assert_eq!(answer("{\"protocol\":1,\"error\":\"damaged\",\"detail\":\"from the file\"}\n", 0), Err("damaged".into()));
        for word in WORDS {
            assert_eq!(answer(&format!("{{\"protocol\":1,\"error\":\"{word}\"}}\n"), 0), Err(word.into()));
        }
        for word in ["\"beach\"", "\"\"", "\"a\\nb\"", "7", "\"\\u001b[2J\""] {
            assert_eq!(answer(&format!("{{\"protocol\":1,\"error\":{word}}}\n"), 0), Err("failed".into()), "{word}");
        }
    }

    /// The helper's place taken by a script: what it does as a program.
    fn run(script: &str, is_over: &dyn Fn() -> bool) -> Result<Vec<u8>, String> {
        static N: AtomicU64 = AtomicU64::new(0);
        let at = std::env::temp_dir().join(format!("rouge-picture-helper-{}-{}", std::process::id(), N.fetch_add(1, Ordering::Relaxed)));
        std::fs::create_dir(&at).unwrap();
        let (helper, copy) = (at.join("helper"), at.join("copy"));
        std::fs::write(&copy, format!("#!/bin/sh\n{script}\n")).unwrap();
        // Written by another program: a child that another test starts meanwhile would hold a file of
        // ours open for writing, and it could not be run.
        assert!(Command::new("/usr/bin/install").args(["-m", "700"]).args([&copy, &helper]).status().unwrap().success());
        let answer = picture(&copy, &helper, (4, 3), true, is_over);
        std::fs::remove_dir_all(&at).unwrap();
        answer
    }

    #[test]
    fn a_failure_after_a_whole_picture_is_no_picture() {
        let whole = format!("printf '%s\\n' '{}'; /usr/bin/head -c 48 /dev/zero", GOOD.trim_end());
        assert_eq!(run(&whole, &|| false), Ok(vec![0; 48]));
        assert!(run(&format!("{whole}; exit 3"), &|| false).is_err());
        assert!(run("exit 0", &|| false).is_err());
    }

    #[test]
    fn one_that_nobody_wants_is_ended() {
        // Before it has given anything, and after a whole picture.
        let whole = format!("printf '%s\\n' '{}'; /usr/bin/head -c 48 /dev/zero; exec /usr/bin/sleep 30 >&-", GOOD.trim_end());
        for script in ["exec /usr/bin/sleep 30", &whole] {
            let from = Instant::now();
            assert!(run(script, &|| from.elapsed() > Duration::from_millis(500)).is_err());
            assert!(from.elapsed() < Duration::from_secs(10), "{script}: {:?}", from.elapsed());
        }
    }

    #[test]
    fn a_copy_that_is_no_file_is_not_given_on() {
        let none = Path::new("/nonexistent/helper");
        assert!(picture(Path::new("/nonexistent/copy"), none, (4, 3), true, &|| false).unwrap_err().contains("cannot be opened"));
        assert!(picture(&std::env::temp_dir(), none, (4, 3), true, &|| false).unwrap_err().contains("not a file"));
        assert!(picture(Path::new("/dev/null"), none, (4, 3), true, &|| false).unwrap_err().contains("not a file"));
    }
}
