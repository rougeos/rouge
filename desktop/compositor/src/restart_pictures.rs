//! The pictures of the windows that are kept over a restart (T426, T2695;
//! kit/docs/proposals/restoring-apps.md, "The picture of each window"). They are
//! not shown yet, and no build for people keeps one: where they are kept, so that
//! no other program of the person's can read them, is not settled (`Store`).
//!
//! - **When:** as the login service says that the machine restarts or shuts down,
//!   and at no other end. The word taken back, the person's box without its tick or
//!   the setting off clears them at once.
//! - **Which:** windows that come back, of an app that came through Flatpak's sandbox
//!   and whose launcher file was read and names neither a web browser nor security,
//!   and that is not on our own list. No dialog, no menu (only the window's own
//!   surfaces are drawn), nothing minimized or hidden with its app, nothing that is
//!   hidden from captures. In any doubt there is none.
//! - **What:** the app's own surfaces, without frame or shadow, drawn at half the
//!   size by the card, so that only a quarter is copied out of it. All are drawn and
//!   asked for first, and read after, so that the card works on them side by side.
//!   Packed as PNG; what is covered (a password field) is painted over before that.
//! - **Bounds:** `AN_APP` and `APP_BYTES` for one app, `ALL_BYTES` on the disk and
//!   `UNPACKED` in memory for all, the front ones first; one no larger than half of
//!   its screen each way. The size at the head of a file is checked before anything
//!   is unpacked.
//! - **The end** gives it `WITHIN`. What is not written by then has no picture.
//! - **At the next start** each is read, and its file removed as it is, before the
//!   first app is started; then the whole store is emptied. From then on a picture is
//!   in memory alone, until its window is there or its entry is gone.
//! - **The disk** is a thread's of its own, which does one thing at a time in the order
//!   it is told: nothing of the person's disk is waited for on the compositor's loop.

use std::{
    collections::HashMap,
    io::{self, Cursor},
    sync::{
        Arc,
        atomic::{AtomicU64, Ordering},
        mpsc,
    },
    thread,
    time::{Duration, Instant},
};

use smithay::{
    backend::{
        allocator::Fourcc,
        renderer::{
            Bind, ExportMem, ImportAll, Offscreen, Renderer, Texture,
            damage::OutputDamageTracker,
            element::{Kind, surface::render_elements_from_surface_tree},
        },
    },
    desktop::Window,
    reexports::{
        calloop::channel::{Event, channel},
        wayland_server::Resource,
    },
    utils::{Buffer as BufferCoords, Logical, Physical, Rectangle, Size, Transform},
};

use crate::{
    app_scale::{AppSurface, Placed},
    entries::Entry,
    state::{ClientState, Comp},
};

/// What the end gives the pictures, from its word on.
pub const WITHIN: Duration = Duration::from_secs(1);
/// The pictures of one app.
const AN_APP: usize = 16;
const APP_BYTES: usize = 50 << 20;
/// Packed, all together.
const ALL_BYTES: usize = 200 << 20;
/// Unpacked, all together.
const UNPACKED: usize = 256 << 20;
/// The longest side of one, whatever a file says.
const SIDE_MAX: u32 = 8192;

/// The apps that keep passwords or codes and whose launcher files do not say so
/// (kit/docs/proposals/hidden-from-captures.md, "Which apps have no kept picture").
const OURS: [&str; 7] = [
    "com.bitwarden.desktop",
    "org.gnome.World.Secrets",
    "com.belmoussaoui.Authenticator",
    "com.yubico.yubioath",
    "io.ente.auth",
    "com.authy.Authy",
    "org.keepassxc.KeePassXC",
];

/// Whether an app's launcher file, by its two lines, lets it be pictured: not a web
/// browser, nor one that offers to open web links, nor one of security.
pub fn is_kind_pictured(categories: &str, types: &str) -> bool {
    let has = |list: &str, one: &str| list.split(';').any(|v| v.trim() == one);
    !has(categories, "WebBrowser") && !has(categories, "Security") && !has(types, "x-scheme-handler/http") && !has(types, "x-scheme-handler/https")
}

/// What a capture shows of a window. A stand-in until the mark of T2694 is here,
/// which answers the same.
#[derive(Debug, Default)]
pub struct Shows {
    pub is_hidden: bool,
    /// What is covered, in points from the corner of the window's geometry.
    pub covered: Vec<Rectangle<i32, Logical>>,
}

fn captures_show(_: &Window) -> Shows {
    Shows::default()
}

/// What is known of a window, for whether it has a picture.
#[derive(Debug, Default)]
pub struct Facts<'a> {
    /// Its app's id as its sandbox says it. None: no sandbox, or one that says none.
    pub app: Option<&'a str>,
    /// What its launcher file allows. None: it is not read yet, or could not be.
    pub is_kind_pictured: Option<bool>,
    pub is_dialog: bool,
    /// Minimized, by itself or with its app.
    pub is_minimized: bool,
    pub is_hidden_from_captures: bool,
}

pub fn is_pictured(f: &Facts<'_>) -> bool {
    f.app.is_some_and(|app| !OURS.contains(&app)) && f.is_kind_pictured == Some(true) && !f.is_dialog && !f.is_minimized && !f.is_hidden_from_captures
}

/// A picture as it was read out of the card: RGBA, rows from the top.
#[derive(Clone, PartialEq, Eq)]
pub struct Raw {
    pub size: (u32, u32),
    pub pixels: Vec<u8>,
}

/// (Never the pixels, in any log.)
impl std::fmt::Debug for Raw {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "a picture of {} by {}", self.size.0, self.size.1)
    }
}

/// Paints over what is covered, in the picture's pixels, with a flat gray.
pub fn cover(raw: &mut Raw, covered: &[Rectangle<i32, Physical>]) {
    let whole = Rectangle::<i32, Physical>::from_size((raw.size.0 as i32, raw.size.1 as i32).into());
    for part in covered.iter().filter_map(|r| r.intersection(whole)) {
        for y in part.loc.y..part.loc.y + part.size.h {
            let at = (y as usize * raw.size.0 as usize + part.loc.x as usize) * 4;
            for px in raw.pixels[at..at + part.size.w as usize * 4].chunks_exact_mut(4) {
                px.copy_from_slice(&[128, 128, 128, 255]);
            }
        }
    }
}

pub fn pack(raw: &Raw) -> Result<Vec<u8>, String> {
    crate::render::encode_png(raw.size.0, raw.size.1, &raw.pixels)
}

/// The picture in `bytes`, if it is one of ours and no larger than `most` each way
/// and `room` bytes unpacked: both are seen at its head, before anything is unpacked.
pub fn unpack(bytes: &[u8], most: (u32, u32), room: usize) -> Result<Raw, String> {
    let said = |e: png::DecodingError| e.to_string();
    let mut decoder = png::Decoder::new_with_limits(Cursor::new(bytes), png::Limits { bytes: 1 << 20 });
    let head = decoder.read_header_info().map_err(said)?;
    let (w, h) = (head.width, head.height);
    if head.color_type != png::ColorType::Rgba || head.bit_depth != png::BitDepth::Eight {
        return Err("it is not of our kind".into());
    }
    let length = (w as usize).saturating_mul(h as usize).saturating_mul(4);
    if w > most.0.min(SIDE_MAX) || h > most.1.min(SIDE_MAX) || length > room {
        return Err(format!("it says that it is {w} by {h}, which is past the bounds"));
    }
    let mut reader = decoder.read_info().map_err(said)?;
    let mut pixels = vec![0; length];
    reader.next_frame(&mut pixels).map_err(said)?;
    Ok(Raw { size: (w, h), pixels })
}

/// Where the pictures lie between an end and the next start. Which one a build for
/// people has is not settled, and it has none until it is: who may read it is the
/// whole question. Each call may wait for a disk.
pub trait Store: Send {
    /// A new picture under a number that was never used. Nothing of it stays if it fails.
    fn put(&mut self, number: u64, bytes: &[u8]) -> io::Result<()>;
    /// The picture, which is gone from the store whatever this returns.
    fn take(&mut self, number: u64) -> io::Result<Option<Vec<u8>>>;
    /// Nothing is left.
    fn clear(&mut self) -> io::Result<()>;
}

/// The checks' store: a folder of files that any program of the person's can read,
/// which is why no build for people has it.
#[cfg(any(test, feature = "test-hooks"))]
pub mod folder {
    use std::{
        fs::{self, OpenOptions},
        io::{self, Read, Write},
        os::unix::fs::{DirBuilderExt, OpenOptionsExt},
        path::{Path, PathBuf},
    };

    use super::Store;

    /// No file of ours is longer.
    const FILE_MAX: u64 = 64 << 20;

    pub struct Folder(PathBuf);

    impl Folder {
        pub fn new(dir: PathBuf) -> io::Result<Folder> {
            fs::DirBuilder::new().recursive(true).mode(0o700).create(&dir)?;
            Ok(Folder(dir))
        }
    }

    /// `write` puts it into the new file: a part of one is not left.
    pub(super) fn write_new(path: &Path, write: impl FnOnce(&mut fs::File) -> io::Result<()>) -> io::Result<()> {
        let mut file = OpenOptions::new().write(true).create_new(true).mode(0o600).open(path)?;
        let written = write(&mut file);
        if written.is_err() {
            fs::remove_file(path)?;
        }
        written
    }

    impl Store for Folder {
        fn put(&mut self, number: u64, bytes: &[u8]) -> io::Result<()> {
            write_new(&self.0.join(number.to_string()), |file| file.write_all(bytes))
        }

        fn take(&mut self, number: u64) -> io::Result<Option<Vec<u8>>> {
            let path = self.0.join(number.to_string());
            let file = OpenOptions::new().read(true).custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK).open(&path);
            // Removed before a byte is read: whatever happens then, it is gone.
            match fs::remove_file(&path) {
                Err(e) if e.kind() != io::ErrorKind::NotFound => return Err(e),
                _ => {}
            }
            let file = match file {
                Ok(file) => file,
                Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(None),
                Err(e) => return Err(e),
            };
            if !file.metadata()?.is_file() {
                return Err(io::ErrorKind::InvalidData.into());
            }
            let mut bytes = Vec::new();
            file.take(FILE_MAX + 1).read_to_end(&mut bytes)?;
            if bytes.len() as u64 > FILE_MAX { Err(io::ErrorKind::FileTooLarge.into()) } else { Ok(Some(bytes)) }
        }

        fn clear(&mut self) -> io::Result<()> {
            let mut failed = Ok(());
            for entry in fs::read_dir(&self.0)? {
                if let Err(e) = entry.and_then(|entry| fs::remove_file(entry.path())) {
                    failed = Err(e);
                }
            }
            failed
        }
    }
}

/// One picture on its way to the store.
pub struct Taken {
    pub number: u64,
    pub app: String,
    pub raw: Arc<Raw>,
    pub covered: Vec<Rectangle<i32, Physical>>,
}

enum Job {
    /// Packed and put, the front one first, after all that is there is cleared.
    Write { of: u64, until: Instant, pictures: Vec<Taken> },
    /// Each is taken, then the store is cleared.
    Read { numbers: Vec<u64>, most: (u32, u32) },
    Clear,
}

enum Reply {
    Wrote { of: u64 },
    Read(Vec<(u64, Raw)>),
}

/// What the thread does. `now`: the number of the write that still counts; an older
/// one stops where it is, since what it would write is cleared behind it.
fn write(store: &mut dyn Store, of: u64, now: &AtomicU64, until: Instant, pictures: Vec<Taken>) {
    if let Err(e) = store.clear() {
        tracing::warn!("the pictures of before are not all removed: {e}");
    }
    let mut apps: HashMap<String, (usize, usize)> = HashMap::new();
    let mut all = 0;
    for Taken { number, app, raw, covered } in pictures {
        if now.load(Ordering::Relaxed) != of || Instant::now() >= until {
            return;
        }
        let mut raw = Arc::unwrap_or_clone(raw);
        cover(&mut raw, &covered);
        let Ok(bytes) = pack(&raw) else { continue };
        let (count, of_app) = apps.entry(app).or_default();
        if *count >= AN_APP || *of_app + bytes.len() > APP_BYTES || all + bytes.len() > ALL_BYTES {
            continue;
        }
        match store.put(number, &bytes) {
            Ok(()) => (*count, *of_app, all) = (*count + 1, *of_app + bytes.len(), all + bytes.len()),
            Err(e) => tracing::warn!("a window's picture is not kept: {e}"),
        }
    }
}

fn read(store: &mut dyn Store, numbers: &[u64], most: (u32, u32)) -> Vec<(u64, Raw)> {
    let mut all = Vec::new();
    let mut room = UNPACKED;
    for number in numbers {
        let read = store.take(*number).map_err(|e| e.to_string());
        match read.and_then(|bytes| bytes.map(|b| unpack(&b, most, room)).transpose()) {
            Ok(Some(raw)) => {
                room -= raw.pixels.len();
                all.push((*number, raw));
            }
            Ok(None) => {}
            Err(e) => tracing::warn!("a window's picture cannot be read, and is removed: {e}"),
        }
    }
    if let Err(e) = store.clear() {
        tracing::warn!("the pictures are not all removed: {e}");
    }
    all
}

/// The compositor's part.
#[derive(Default)]
pub struct Pictures {
    /// None: there is no store, and no picture is taken.
    jobs: Option<mpsc::Sender<Job>>,
    now: Arc<AtomicU64>,
    /// Those of the last session, by their numbers, until their windows are there.
    held: HashMap<u64, Arc<Raw>>,
    /// The write that is not done, and until when it is waited for.
    writing: Option<Instant>,
    /// The store has not yet been read and emptied.
    is_reading: bool,
    /// There may be something in the store that this run wrote.
    is_written: bool,
}

impl Pictures {
    pub fn is_on(&self) -> bool {
        self.jobs.is_some()
    }

    /// Until when the end still waits for them.
    pub fn due(&self, now: Instant) -> Option<Instant> {
        self.writing.filter(|until| now < *until)
    }

    pub fn is_reading(&self) -> bool {
        self.is_reading
    }

    fn send(&mut self, job: Job) {
        if let Some(jobs) = &self.jobs {
            let _ = jobs.send(job);
        }
    }

    /// The last session's, of the entries that still want theirs, the front one first.
    pub fn read(&mut self, numbers: Vec<u64>, most: (u32, u32)) {
        // (An end that came before the record was read has written its own over the
        // last session's, and those stay for the next start.)
        if self.is_written {
            return;
        }
        self.is_reading = self.is_on();
        self.send(Job::Read { numbers, most });
    }

    /// What this run wrote is not wanted any more: the word was taken back, or the
    /// person wants none.
    pub fn clear(&mut self) {
        if std::mem::take(&mut self.is_written) {
            self.now.fetch_add(1, Ordering::Relaxed);
            self.writing = None;
            self.send(Job::Clear);
        }
    }

    /// The person wants none at all: what is in memory too.
    pub fn forget(&mut self) {
        self.clear();
        self.held = HashMap::new();
    }

    /// Frees what no entry waits for any more.
    pub fn follow(&mut self, entries: &[Entry]) {
        if !self.held.is_empty() {
            self.held.retain(|number, _| entries.iter().any(|e| e.picture == Some(*number) && !e.is_aside()));
            self.held.shrink_to_fit();
        }
    }

    pub fn held(&self, number: u64) -> Option<Arc<Raw>> {
        self.held.get(&number).cloned()
    }

    pub fn write(&mut self, pictures: Vec<Taken>, until: Instant) {
        let of = self.now.fetch_add(1, Ordering::Relaxed) + 1;
        (self.writing, self.is_written) = (Some(until), true);
        self.send(Job::Write { of, until, pictures });
    }

    /// For the check (control.rs, `test_places`).
    pub fn report(&self) -> serde_json::Value {
        let mut held: Vec<_> = self.held.iter().map(|(n, raw)| (*n, raw.size.0, raw.size.1)).collect();
        held.sort_unstable();
        serde_json::json!({"is_on": self.is_on(), "held": held, "writing": self.writing.is_some(), "reading": self.is_reading})
    }
}

/// A number for a file, never used again. 0: none could be had.
fn number() -> u64 {
    let mut bytes = [0u8; 8];
    // SAFETY: writes at most the length of the array into it.
    let got = unsafe { libc::getrandom(bytes.as_mut_ptr().cast(), bytes.len(), 0) };
    if got == 8 { u64::from_ne_bytes(bytes) } else { 0 }
}

/// What is to be drawn of one window.
struct Want {
    window: Window,
    at: Placed,
    size: Size<i32, Physical>,
    scale: f64,
}

/// What the card said, and how long it took: for `kept_cost`, the check's measure.
pub struct Drawn {
    pub pictures: Vec<Option<Raw>>,
    /// Until all were drawn and asked for, without a wait for the card.
    pub asked: Duration,
    /// Then until all were in our memory.
    pub read: Duration,
}

/// Draws each window and asks for its pixels, and only then reads them, so that the
/// card works on them side by side. What is not read by `until` has none.
fn draw<R, T>(r: &mut R, wants: &[Want], until: Instant) -> Drawn
where
    R: Renderer + ImportAll + ExportMem + Offscreen<T> + Bind<T>,
    R::TextureId: Clone + Texture + Send + 'static,
{
    let t0 = Instant::now();
    let asked: Vec<_> = wants
        .iter()
        .map(|want| {
            if Instant::now() >= until {
                return None;
            }
            let surface = want.window.toplevel()?.wl_surface().clone();
            let elements: Vec<AppSurface<R>> = render_elements_from_surface_tree(r, &surface, want.at.surfaces, want.at.scale, 1.0, Kind::Unspecified)
                .into_iter()
                .map(|e| AppSurface::new(e, want.at.k))
                .collect();
            let mut target: T = r.create_buffer(Fourcc::Abgr8888, (want.size.w, want.size.h).into()).ok()?;
            let mut fb = r.bind(&mut target).ok()?;
            OutputDamageTracker::new(want.size, want.scale, Transform::Normal).render_output(r, &mut fb, 0, &elements, crate::leaving::CLEAR).ok()?;
            let region = Rectangle::<i32, BufferCoords>::from_size((want.size.w, want.size.h).into());
            r.copy_framebuffer(&fb, region, Fourcc::Abgr8888).ok()
        })
        .collect();
    let t1 = Instant::now();
    let pictures = asked
        .iter()
        .zip(wants)
        .map(|(mapping, want)| {
            if Instant::now() >= until {
                return None;
            }
            let pixels = r.map_texture(mapping.as_ref()?).ok()?.to_vec();
            Some(Raw { size: (want.size.w as u32, want.size.h as u32), pixels })
        })
        .collect();
    Drawn { pictures, asked: t1 - t0, read: t1.elapsed() }
}

impl Comp {
    /// Where and how large the picture of a window is drawn: half of its pixels
    /// each way, and no more than half of its screen's.
    fn picture_want(&self, w: &Window) -> Option<Want> {
        let screen = self.window_screen(w);
        let area = self.space.output_geometry(&self.screens[screen].output)?;
        let scale = self.draw_scale(screen) / 2.0;
        let most: Size<i32, Physical> = area.size.to_physical_precise_round(scale);
        let size: Size<i32, Physical> = crate::shape::geometry(w).size.to_physical_precise_round(scale);
        let size: Size<i32, Physical> = (size.w.min(most.w), size.h.min(most.h)).into();
        let at = Placed::new((0, 0).into(), crate::shape::sane_rect(w.geometry()).loc, (0, 0).into(), scale, crate::app_scale::of_window(w), (0, 0).into());
        (size.w > 0 && size.h > 0).then(|| Want { window: w.clone(), at, size, scale })
    }

    fn draw_pictures(&mut self, wants: &[Want], until: Instant) -> Drawn {
        use crate::{backend::{Backend, Headless, HeadlessGfx}, udev::ScreenRenderer};
        use smithay::backend::renderer::{gles::GlesTexture, pixman::PixmanRenderer};
        type Image = smithay::reexports::pixman::Image<'static, 'static>;
        match &mut self.backend {
            Backend::Headless(Headless { gfx: HeadlessGfx::Gles { renderer, .. }, .. }) => draw::<_, GlesTexture>(renderer, wants, until),
            Backend::Headless(Headless { gfx: HeadlessGfx::Pixman { renderer }, .. }) => draw::<PixmanRenderer, Image>(renderer, wants, until),
            Backend::Udev(u) => match &mut u.renderer {
                ScreenRenderer::Gles(r) => draw::<_, GlesTexture>(r, wants, until),
                ScreenRenderer::Pixman(r) => draw::<PixmanRenderer, Image>(r, wants, until),
            },
        }
    }

    /// The app of a window as its sandbox says it, and whether it has a picture.
    fn picture_app(&self, w: &Window) -> Option<String> {
        let client = w.toplevel()?.wl_surface().client()?;
        let sandbox = client.get_data::<ClientState>()?.app.clone()?;
        let id = sandbox.id.as_deref();
        let is_pictured = is_pictured(&Facts {
            app: id,
            is_kind_pictured: self.translate.is_kind_pictured(&sandbox),
            is_dialog: crate::dialogs::parent_of(w).is_some(),
            is_minimized: self.is_minimized(w),
            is_hidden_from_captures: captures_show(w).is_hidden,
        });
        if is_pictured { id.map(str::to_string) } else { None }
    }

    /// The pictures for an end that restarts or shuts down the machine: of the open
    /// windows that the record keeps, and of those that still wait, whose pictures
    /// are in memory. Each entry is given its number, or none.
    pub(crate) fn pictures_take(&mut self, entries: &mut [Entry], open: &[(Window, Entry)]) {
        // (A second word of the same end changes nothing: what was taken stays, though
        // the apps may be going by now.)
        if !self.restart_pictures.is_on() || self.restart_pictures.is_written {
            return;
        }
        let until = Instant::now() + WITHIN;
        let mut wants = Vec::new();
        let mut of = Vec::new();
        let mut taken = Vec::new();
        for (n, entry) in entries.iter_mut().enumerate() {
            let before = entry.picture.take();
            let window = open.iter().find(|(_, o)| o.app == entry.app && o.name == entry.name).map(|(w, _)| w);
            match window {
                Some(w) => {
                    let Some(app) = self.picture_app(w) else { continue };
                    let Some(want) = self.picture_want(w) else { continue };
                    wants.push(want);
                    of.push((n, app));
                }
                None => {
                    let Some(raw) = before.and_then(|b| self.restart_pictures.held(b)) else { continue };
                    entry.picture = before;
                    // (Covered when it was first written.)
                    taken.push((n, Taken { number: before.unwrap_or(0), app: entry.app.clone(), raw, covered: Vec::new() }));
                }
            }
        }
        let drawn = self.draw_pictures(&wants, until);
        for ((raw, want), (n, app)) in drawn.pictures.into_iter().zip(&wants).zip(of) {
            let (Some(raw), number @ 1..) = (raw, number()) else { continue };
            let covered = captures_show(&want.window).covered.iter().map(|r| r.to_f64().to_physical(want.scale).to_i32_up()).collect();
            entries[n].picture = Some(number);
            taken.push((n, Taken { number, app, raw: Arc::new(raw), covered }));
        }
        // The front one first.
        taken.sort_by_key(|(n, _)| *n);
        self.restart_pictures.write(taken.into_iter().map(|(_, t)| t).collect(), until);
    }

    /// The most that one picture may be: half of the largest screen.
    pub(crate) fn picture_most(&self) -> (u32, u32) {
        let halves = self.screens.ids().filter_map(|screen| {
            let area = self.space.output_geometry(&self.screens[screen].output)?;
            let most: Size<i32, Physical> = area.size.to_physical_precise_round(self.draw_scale(screen) / 2.0);
            Some((most.w.max(0) as u32 + 1, most.h.max(0) as u32 + 1))
        });
        halves.fold((0, 0), |a, b| (a.0.max(b.0), a.1.max(b.1)))
    }

    /// The checks' measure of what an end would do with the open windows, all of them
    /// whatever their apps, `copies` times each: nothing is kept, and no pixel is
    /// written. What is written to `dir` to time the disk is that many bytes of noise.
    #[cfg(feature = "test-hooks")]
    pub(crate) fn pictures_cost(&mut self, copies: u32, dir: &std::path::Path) -> Result<serde_json::Value, String> {
        let windows: Vec<Window> = self.windows().rev().cloned().collect();
        let wants: Vec<Want> = windows.iter().flat_map(|w| (0..copies.clamp(1, 64)).filter_map(|_| self.picture_want(w))).take(64).collect();
        let ms = |t: Duration| t.as_secs_f64() * 1000.0;
        let t0 = Instant::now();
        let drawn = self.draw_pictures(&wants, t0 + Duration::from_secs(30));
        let pictures: Vec<Raw> = drawn.pictures.into_iter().flatten().collect();
        let t1 = Instant::now();
        let lengths: Vec<usize> = pictures.iter().filter_map(|raw| pack(raw).ok()).map(|p| p.len()).collect();
        let pack_ms = ms(t1.elapsed());
        let mut store = folder::Folder::new(dir.join("kept-cost")).map_err(|e| e.to_string())?;
        let t2 = Instant::now();
        for (n, length) in lengths.iter().enumerate() {
            // (Bytes that a disk cannot pack, as ours are packed already.)
            let mut state = n as u64 + 1;
            let noise: Vec<u8> = (0..*length).map(|_| { state ^= state << 13; state ^= state >> 7; state ^= state << 17; state as u8 }).collect();
            store.put(n as u64, &noise).map_err(|e| e.to_string())?;
        }
        // (The noise is made within it: a little more than the writing alone.)
        let write_ms = ms(t2.elapsed());
        let t3 = Instant::now();
        // SAFETY: syncfs reads a descriptor that is open for the call.
        let synced = std::fs::File::open(dir).and_then(|d| if unsafe { libc::syncfs(std::os::fd::AsRawFd::as_raw_fd(&d)) } == 0 { Ok(()) } else { Err(io::Error::last_os_error()) });
        let sync_ms = ms(t3.elapsed());
        synced.map_err(|e| e.to_string())?;
        store.clear().map_err(|e| e.to_string())?;
        let _ = std::fs::remove_dir(dir.join("kept-cost"));
        Ok(serde_json::json!({
            "sizes": pictures.iter().map(|p| p.size).collect::<Vec<_>>(),
            "copied_bytes": pictures.iter().map(|p| p.pixels.len()).sum::<usize>(),
            "packed_bytes": lengths.iter().sum::<usize>(),
            "asked_ms": ms(drawn.asked), "read_ms": ms(drawn.read), "pack_ms": pack_ms, "write_ms": write_ms, "syncfs_ms": sync_ms,
        }))
    }
}

/// Starts the thread of the store.
pub fn start(state: &mut Comp, mut store: Box<dyn Store>) -> io::Result<()> {
    let (ask, asked) = mpsc::channel::<Job>();
    let (tell, told) = channel();
    state
        .handle
        .insert_source(told, |event, _, state| {
            if let Event::Msg(reply) = event {
                state.pictures_told(reply);
            }
        })
        .map_err(|e| io::Error::other(e.to_string()))?;
    let now = state.restart_pictures.now.clone();
    thread::Builder::new().name("pictures".into()).spawn(move || {
        for job in asked {
            let reply = match job {
                Job::Write { of, until, pictures } => {
                    write(store.as_mut(), of, &now, until, pictures);
                    Reply::Wrote { of }
                }
                Job::Read { numbers, most } => Reply::Read(read(store.as_mut(), &numbers, most)),
                Job::Clear => {
                    if let Err(e) = store.clear() {
                        tracing::warn!("the pictures are not removed: {e}");
                    }
                    continue;
                }
            };
            if tell.send(reply).is_err() {
                return;
            }
        }
    })?;
    state.restart_pictures.jobs = Some(ask);
    Ok(())
}

impl Comp {
    fn pictures_told(&mut self, reply: Reply) {
        match reply {
            Reply::Wrote { of } => {
                if of == self.restart_pictures.now.load(Ordering::Relaxed) {
                    self.restart_pictures.writing = None;
                }
            }
            Reply::Read(all) => {
                self.restart_pictures.is_reading = false;
                self.restart_pictures.held = all.into_iter().map(|(n, raw)| (n, Arc::new(raw))).collect();
                self.pictures_follow();
            }
        }
        self.restore_changed();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn raw(w: u32, h: u32) -> Raw {
        Raw { size: (w, h), pixels: (0..w * h * 4).map(|n| (n % 251) as u8).collect() }
    }

    /// A folder of the test's own, gone as it is dropped.
    struct Dir(std::path::PathBuf);

    impl Dir {
        fn new() -> Dir {
            let dir = std::env::temp_dir().join(format!("rouge-pictures-{}", number()));
            std::fs::create_dir_all(&dir).unwrap();
            Dir(dir)
        }

        fn files(&self) -> Vec<String> {
            let mut all: Vec<String> = std::fs::read_dir(&self.0).unwrap().map(|e| e.unwrap().file_name().into_string().unwrap()).collect();
            all.sort();
            all
        }
    }

    impl Drop for Dir {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    fn taken(number: u64, app: &str) -> Taken {
        Taken { number, app: app.into(), raw: Arc::new(raw(8, 4)), covered: Vec::new() }
    }

    fn folder(dir: &Dir) -> folder::Folder {
        folder::Folder::new(dir.0.clone()).unwrap()
    }

    #[test]
    fn browsers_and_password_managers_are_not_pictured() {
        assert!(is_kind_pictured("GTK;Utility;TerminalEmulator;", "text/plain;"));
        assert!(!is_kind_pictured("Network;WebBrowser;", ""));
        assert!(!is_kind_pictured("Utility;Security;", ""));
        assert!(!is_kind_pictured("Network;", "text/html;x-scheme-handler/https;"));
        assert!(!is_kind_pictured("Network;", "x-scheme-handler/http"));
        let good = Facts { app: Some("org.example.Mail"), is_kind_pictured: Some(true), ..Facts::default() };
        assert!(is_pictured(&good));
        for not in [
            Facts { app: None, ..good },
            Facts { app: Some("com.bitwarden.desktop"), ..good },
            Facts { is_kind_pictured: Some(false), ..good },
            Facts { is_kind_pictured: None, ..good },
            Facts { is_dialog: true, ..good },
            Facts { is_minimized: true, ..good },
            Facts { is_hidden_from_captures: true, ..good },
        ] {
            assert!(!is_pictured(&not), "{not:?}");
        }
    }

    #[test]
    fn a_picture_is_read_as_it_was_and_checked_at_its_head_first() {
        let one = raw(30, 20);
        let packed = pack(&one).unwrap();
        assert_eq!(unpack(&packed, (30, 20), 2400).unwrap(), one);
        assert!(unpack(&packed, (29, 20), 2400).unwrap_err().contains("past the bounds"));
        assert!(unpack(&packed, (30, 19), 2400).unwrap_err().contains("past the bounds"));
        assert!(unpack(&packed, (30, 20), 2399).unwrap_err().contains("past the bounds"));
        assert!(unpack(&packed[..packed.len() / 2], (30, 20), 2400).is_err());
        assert!(unpack(b"no picture", (30, 20), 2400).is_err());
    }

    #[test]
    fn what_is_covered_is_painted_over() {
        let mut one = raw(4, 3);
        cover(&mut one, &[Rectangle::new((2, 1).into(), (9, 1).into()), Rectangle::new((-3, -3).into(), (2, 2).into())]);
        let was = raw(4, 3);
        for (n, px) in one.pixels.chunks_exact(4).enumerate() {
            let is_covered = n / 4 == 1 && n % 4 >= 2;
            assert_eq!(px, if is_covered { &[128, 128, 128, 255][..] } else { &was.pixels[n * 4..n * 4 + 4] }, "pixel {n}");
        }
    }

    #[test]
    fn a_picture_is_gone_from_the_disk_as_it_is_read() {
        let dir = Dir::new();
        let mut store = folder(&dir);
        write(&mut store, 1, &AtomicU64::new(1), Instant::now() + WITHIN, vec![taken(1, "a"), taken(2, "b"), taken(3, "c")]);
        assert_eq!(dir.files(), ["1", "2", "3"]);
        assert!(store.take(1).unwrap().is_some());
        assert_eq!(dir.files(), ["2", "3"]);
        // One that nobody wants goes with the rest.
        let all = read(&mut store, &[2, 9], (100, 100));
        assert_eq!((all.len(), all[0].0, dir.files().len()), (1, 2, 0));
    }

    #[test]
    fn one_that_cannot_be_read_is_removed() {
        let dir = Dir::new();
        let mut store = folder(&dir);
        std::fs::write(dir.0.join("1"), b"no picture").unwrap();
        std::fs::create_dir(dir.0.join("out")).unwrap();
        std::os::unix::fs::symlink("out", dir.0.join("2")).unwrap();
        assert!(read(&mut store, &[1, 2], (100, 100)).is_empty());
        assert_eq!(dir.files(), ["out"]);
    }

    #[test]
    fn a_write_that_fails_leaves_no_part_of_it() {
        use std::io::Write;
        let dir = Dir::new();
        let full = folder::write_new(&dir.0.join("1"), |file| {
            file.write_all(b"half of it")?;
            Err(io::Error::from_raw_os_error(libc::ENOSPC))
        });
        assert_eq!(full.unwrap_err().raw_os_error(), Some(libc::ENOSPC));
        assert!(dir.files().is_empty(), "{:?}", dir.files());
    }

    #[test]
    fn what_is_late_or_called_off_is_not_written_and_each_app_has_its_share() {
        let dir = Dir::new();
        let mut store = folder(&dir);
        write(&mut store, 1, &AtomicU64::new(2), Instant::now() + WITHIN, vec![taken(1, "a")]);
        write(&mut store, 2, &AtomicU64::new(2), Instant::now(), vec![taken(2, "a")]);
        assert!(dir.files().is_empty());
        let many = (1..=20).map(|n| taken(n, "a")).chain([taken(30, "b")]).collect();
        write(&mut store, 2, &AtomicU64::new(2), Instant::now() + WITHIN, many);
        assert_eq!(dir.files().len(), AN_APP + 1);
        // The next end's take the place of all of them.
        write(&mut store, 3, &AtomicU64::new(3), Instant::now() + WITHIN, vec![taken(40, "a")]);
        assert_eq!(dir.files(), ["40"]);
    }

    #[test]
    fn memory_is_freed_as_no_entry_waits() {
        let entry = |picture| Entry { picture, aside: None, ..crate::entries::longest().swap_remove(0) };
        let mut p = Pictures::default();
        p.held = [1, 2, 3].into_iter().map(|n| (n, Arc::new(raw(1, 1)))).collect();
        let aside = Entry { aside: Some(1), ..entry(Some(2)) };
        p.follow(&[entry(Some(1)), aside, entry(None)]);
        assert_eq!(p.held.keys().collect::<Vec<_>>(), [&1]);
        p.follow(&[]);
        assert!(p.held.is_empty());
    }
}
