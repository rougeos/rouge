//! The web engine's program, over the Chromium Embedded Framework's off-screen ("windowless") mode. The
//! framework starts it and speaks to it over a line of ours (`kit_web::line`); nothing of the app is in it,
//! and nothing of Chromium in the app.
//!
//! It is a stand-in: our own embedding of Chromium will speak over the same line, so it replaces this
//! program and nothing else (`docs/web-view.md`). Nothing of the Embedded Framework appears outside it.
//!
//! What Chromium draws, says and asks for is sent, and what comes is done on Chromium's own thread, which
//! is this program's first.
//!
//! Its files (the library, the resources, `locales`; on macOS the framework, which holds them all) lie
//! beside the program. Chromium's other processes are this program too, started again with switches that
//! say which.
//!
//! **Chromium takes a picture's buffer back when its callback returns**, whether or not the app still
//! reads it, so a picture may change while it is shown. Preventing it would cost a copy of each. The app's
//! `picture-done` therefore only limits how many are on their way. On macOS the system knows who uses a
//! surface, and Chromium leaves one in use alone, most of the time.
//!
//! `KIT_WEB_FLAGS` has extra Chromium switches for a trial, separated by spaces.
//!
//! On Linux Chromium shuts each page's process in, or no page is shown (`walls.rs`).

mod download;
mod keys;
#[cfg(target_os = "macos")]
mod mac;
mod page;
mod paint;
mod profile;
mod stroke;
mod view;
#[cfg(target_os = "linux")]
mod walls;

use std::cell::RefCell;
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::{Arc, Mutex, OnceLock};

use cef::*;
use kit_core::surface::{Caret, Cursor, CursorPicture, Frame as Picture, FrameHandle, Layer, SurfaceSize, UiTask};
use kit_web::line::message::{Ended, Life, Profile, ToApp, ToEngine, cursor_parts};
#[cfg(target_os = "macos")]
use kit_web::line::Surface;
#[cfg(target_os = "linux")]
use kit_web::line::{HANDLES, Plane};
use kit_web::line::{Handle, Pixels};
use kit_web::serve::{Lender, MOMENTUM_ENDS, OPEN, OPEN_PAGES, PRESSES, Served, serve, shorten};
use kit_web::ViewOptions;

use crate::view::{CefView, Event, Events};

thread_local! {
    /// On Chromium's thread only. Never borrowed during a call into Chromium, which may call back.
    static PAGES: RefCell<HashMap<u32, Arc<CefView>>> = RefCell::default();
}

static SERVED: OnceLock<Arc<Served>> = OnceLock::new();
/// A task that hears what came is posted and has not begun.
static IS_POSTED: AtomicBool = AtomicBool::new(false);
/// The newest number of a page that a page opened: the engine's are even.
static OFFERED: AtomicU32 = AtomicU32::new(0);
static IS_ENDING: AtomicBool = AtomicBool::new(false);

fn main() {
    let program = std::env::current_exe().unwrap_or_default();
    let beside = program.parent().map(|p| p.to_string_lossy().into_owned()).unwrap_or_default();
    #[cfg(target_os = "macos")]
    let framework = format!("{beside}/Chromium Embedded Framework.framework");
    #[cfg(target_os = "macos")]
    if let Err(e) = mac::load(&framework) {
        eprintln!("kit-web-engine: {e}");
        std::process::exit(1);
    }
    let _ = api_hash(sys::CEF_API_VERSION_LAST, 0);
    let args = args::Args::new();
    let code = execute_process(Some(args.as_main_args()), Some(&mut page::PageApp::new()), std::ptr::null_mut());
    if code >= 0 {
        std::process::exit(code);
    }
    let main_thread = std::thread::current();
    let (served, folder) = match serve(move || {
        main_thread.unpark();
        wake();
    }) {
        Ok(served) => served,
        Err(e) => {
            eprintln!("kit-web-engine: {e}");
            std::process::exit(1);
        }
    };
    let _ = SERVED.set(served.clone());
    // Chromium reads the program's own arguments too.
    #[cfg(target_os = "linux")]
    let walls = walls::look(&beside, &std::env::args().skip(1).chain([trial_flags()]).collect::<Vec<_>>().join(" "));
    #[cfg(target_os = "linux")]
    if let walls::Walls::None(why) = walls {
        walls::refuse(&served, why);
        folder.remove();
        return;
    }
    // On macOS nothing is shut in yet.
    #[cfg(target_os = "macos")]
    let is_open = false;
    #[cfg(target_os = "linux")]
    let is_open = matches!(walls, walls::Walls::Down);
    if is_open {
        eprintln!("kit-web-engine: pages are not shut in here");
    }
    profile::keeps_in(&folder.path);
    #[cfg(target_os = "macos")]
    mac::install_app_protocol();
    let settings = Settings {
        no_sandbox: (cfg!(target_os = "macos") || is_open).into(),
        windowless_rendering_enabled: 1,
        #[cfg(target_os = "linux")]
        resources_dir_path: CefString::from(beside.as_str()),
        #[cfg(target_os = "linux")]
        locales_dir_path: CefString::from(format!("{beside}/locales").as_str()),
        #[cfg(target_os = "macos")]
        framework_dir_path: CefString::from(framework.as_str()),
        #[cfg(target_os = "macos")]
        browser_subprocess_path: CefString::from(&*program.to_string_lossy()),
        root_cache_path: CefString::from(folder.path.as_str()),
        // Its lines hold addresses and what pages write to their console.
        log_severity: LogSeverity::DISABLE,
        ..Default::default()
    };
    if initialize(Some(args.as_main_args()), Some(&settings), Some(&mut KitApp::new()), std::ptr::null_mut()) != 1 {
        eprintln!("kit-web-engine: the Embedded Framework did not start");
        std::process::exit(1);
    }
    if let Some(served) = SERVED.get() {
        let mut can = vec![MOMENTUM_ENDS.into(), PRESSES.into()];
        if is_open {
            can.push(OPEN_PAGES.into());
        }
        served.hello(can);
    }
    // What came before there was a thread to hear it.
    IS_POSTED.store(false, Ordering::Release);
    wake();
    run_message_loop();
    profile::let_go();
    shutdown();
    folder.remove();
}

/// A trial's switches, `KIT_WEB_FLAGS`. A package reads none: a switch can take the walls away.
fn trial_flags() -> String {
    #[cfg(target_os = "linux")]
    if walls::is_packaged() {
        return String::new();
    }
    std::env::var("KIT_WEB_FLAGS").unwrap_or_default()
}

wrap_app! {
    struct KitApp;
    impl App {
        fn on_before_command_line_processing(&self, _process_type: Option<&CefString>, command_line: Option<&mut CommandLine>) {
            let Some(cl) = command_line else { return };
            // The engine reads only the last `disable-features`, so there is one, with one value a system. On
            // Linux: a page has no window that could tell a scale, and with this feature on the engine asks one
            // anyway and draws at 1, whatever we answer (`screen_info` in view.rs).
            let off = if cfg!(target_os = "macos") { "disable-features=MacAppCodeSignClone" } else { "disable-features=WaylandFractionalScaleV1" };
            // Scroll bars that lie over the page and take no room, as ours do (docs/web-view.md, "Scroll bars"). On
            // Linux the engine's own are classic ones; on macOS it follows the system's setting by itself.
            let bars = cfg!(target_os = "linux").then_some("enable-features=OverlayScrollbar:mode/overlay");
            let extra = trial_flags();
            // Set for a program that takes the place of one that ended by itself.
            let card = SERVED.get().filter(|served| served.is_again()).map(|_| "disable-gpu");
            for s in ["no-startup-window", "noerrdialogs", "use-mock-keychain", off].into_iter().chain(bars).chain(card).chain(extra.split_whitespace()) {
                let s = s.trim_start_matches('-');
                match s.split_once('=') {
                    Some((k, v)) => cl.append_switch_with_value(Some(&k.into()), Some(&v.into())),
                    None => cl.append_switch(Some(&s.into())),
                }
            }
        }
    }
}

wrap_task! {
    struct Run { task: Arc<Mutex<Option<UiTask>>> }
    impl Task {
        fn execute(&self) {
            let task = self.task.lock().unwrap().take();
            if let Some(task) = task {
                task()
            }
        }
    }
}

/// Whether it will run: not before Chromium has started.
fn on_ui(task: UiTask) -> bool {
    post_task(ThreadId::UI, Some(&mut Run::new(Arc::new(Mutex::new(Some(task)))))) == 1
}

/// On Chromium's thread, no sooner than `wait` from now. Only there.
fn on_ui_later(wait: std::time::Duration, task: UiTask) {
    post_delayed_task(ThreadId::UI, Some(&mut Run::new(Arc::new(Mutex::new(Some(task))))), wait.as_millis().max(1) as i64);
}

/// Something came over the line. Any thread.
fn wake() {
    if !IS_POSTED.swap(true, Ordering::AcqRel) && !on_ui(Box::new(hear)) {
        IS_POSTED.store(false, Ordering::Release);
    }
}

/// What the framework gives as a text of its own.
fn string(s: &CefStringUserfree) -> String {
    CefString::from(s).to_string()
}

fn say(message: ToApp) {
    if let Some(served) = SERVED.get() {
        served.say(message, vec![]);
    }
}

fn hear() {
    IS_POSTED.store(false, Ordering::Release);
    let Some(served) = SERVED.get() else { return };
    for message in served.hear() {
        take(message);
    }
}

fn take(message: ToEngine) {
    match message {
        ToEngine::NewPage { page, address, transparent, rate, size, profile } => open(page, size, ViewOptions { url: address, profile, transparent, frame_rate: rate }),
        ToEngine::StillThere { mark } => say(ToApp::Here { mark }),
        ToEngine::End => end(),
        ToEngine::Save { download, path } => download::save(download, &path),
        ToEngine::Cancel { download } => download::cancel(download),
        ToEngine::Go { page, address } => _ = on(page).map(|v| v.go(&address)),
        ToEngine::Script { page, script } => _ = on(page).map(|v| v.script(&script)),
        ToEngine::Input { page, input } => _ = on(page).map(|v| v.input(input)),
        ToEngine::Close { page } => _ = on(page).map(|v| v.close()),
        ToEngine::Resize { page, size } => _ = on(page).map(|v| v.resized(size)),
        ToEngine::Do { page, what } => _ = on(page).map(|v| v.command(what)),
        ToEngine::Edit { page, edit } => _ = on(page).map(|v| v.edit(edit)),
        ToEngine::PictureDone { page, picture } => _ = on(page).map(|v| v.done(picture)),
        ToEngine::Show { page, on: is_shown } => _ = on(page).map(|v| v.show(is_shown)),
        ToEngine::Adopt { page, size } => _ = on(page).map(|v| v.adopt(size)),
        ToEngine::Watch { page } => _ = on(page).map(|v| v.watch()),
        ToEngine::Stroke { page, stroke, input } => _ = on(page).map(|v| v.stroke(stroke, input)),
        ToEngine::Press { page, press, input } => _ = on(page).map(|v| v.press(press, input)),
        // It asks no questions yet.
        ToEngine::Hello { .. } | ToEngine::Answer { .. } | ToEngine::Heard { .. } | ToEngine::Unknown => {}
    }
}

/// The view of this page, while there is one. On Chromium's thread only.
fn on(page: u32) -> Option<Arc<CefView>> {
    PAGES.with(|p| p.borrow().get(&page).cloned())
}

fn view(page: u32, size: SurfaceSize, options: ViewOptions) -> CefView {
    CefView::new(Sent { page, is_held: AtomicBool::new(false), lender: Mutex::default(), blocks: Mutex::default() }, size, events(page), options)
}

/// The view of a page that `opener` is about to open, under a number of the engine's own.
fn offered_view(size: SurfaceSize, opener: u32, profile: Profile, address: String, from_press: bool, is_nested: bool) -> Arc<CefView> {
    let page = OFFERED.fetch_add(2, Ordering::Relaxed) + 2;
    // In its opener's profile, where Chromium makes it.
    let options = ViewOptions { url: address.clone(), profile, transparent: false, frame_rate: 0 };
    Arc::new(view(page, size, options).offered(opener, address, from_press, is_nested))
}

/// A page that another may open and that Chromium has not made yet. It is counted into its profile already.
struct Coming {
    opener: u32,
    /// What Chromium calls it, of its opener.
    popup: i32,
    profile: Profile,
}

/// How long after its opener has closed one is still waited for. Chromium does not say of every one that it
/// gave up on that it did.
const COMES_WITHIN_MS: i64 = 10_000;

thread_local! {
    /// By the number that it is to have.
    static COMING: RefCell<HashMap<u32, Coming>> = RefCell::default();
}

/// Whether `opener` may open one more: as many wait for the app as the line takes, those that are not there
/// yet among them.
fn may_open(opener: u32) -> bool {
    let coming = COMING.with(|c| c.borrow().values().filter(|c| c.opener == opener).count());
    let there = PAGES.with(|p| p.borrow().values().filter(|v| v.waits_for(opener)).count());
    coming + there < OPEN
}

/// One is allowed. False when it may not be after all.
fn is_coming(page: u32, opener: u32, popup: i32, profile: &Profile) -> bool {
    let is_counted = profile::count(profile);
    if is_counted {
        COMING.with(|c| c.borrow_mut().insert(page, Coming { opener, popup, profile: profile.clone() }));
    }
    is_counted
}

/// Those of `opener` that will not come: all of them, or the one that Chromium calls `popup`.
fn will_not_come(opener: u32, popup: Option<i32>) {
    let gone: Vec<Profile> = COMING.with(|c| {
        let mut coming = c.borrow_mut();
        let pages: Vec<u32> = coming.iter().filter(|(_, c)| c.opener == opener && popup.is_none_or(|p| p == c.popup)).map(|(page, _)| *page).collect();
        pages.iter().filter_map(|page| coming.remove(page)).map(|c| c.profile).collect()
    });
    gone.iter().for_each(profile::leave);
}

/// The opener has closed. What it was opening may still come, for a while.
fn opener_closed(opener: u32) {
    if COMING.with(|c| c.borrow().values().any(|c| c.opener == opener)) {
        let mut task = Run::new(Arc::new(Mutex::new(Some(Box::new(move || will_not_come(opener, None)) as UiTask))));
        post_delayed_task(ThreadId::UI, Some(&mut task), COMES_WITHIN_MS);
    }
}

/// The page is there, and the app is asked whether it takes it. False when it may not be: it is then to be
/// closed, and it is one of its profile's pages until it has ([`closed`]).
fn say_offered(view: Arc<CefView>, context: Option<RequestContext>, opener: u32, address: &str, from_press: bool) -> bool {
    let page = view.page();
    if COMING.with(|c| c.borrow_mut().remove(&page)).is_none() {
        // Counted back meanwhile. With no store of its own it is in no profile, and is not kept.
        let Some(context) = context else { return false };
        profile::count_again(view.profile(), context);
    }
    PAGES.with(|p| p.borrow_mut().insert(page, view));
    // The line takes nothing more of one whose offer it did not take.
    let is_said = SERVED.get().is_some_and(|served| served.say(ToApp::Offered { page, opener, address: address.into(), from_press }, vec![]));
    if is_said {
        say(ToApp::State { page, life: Life::Live, address: None, title: String::new(), loading: true, can_back: false, can_forward: false, ended: None, shows_error: false });
    }
    is_said
}

fn open(page: u32, size: SurfaceSize, options: ViewOptions) {
    let profile: Profile = options.profile.clone();
    PAGES.with(|p| p.borrow_mut().insert(page, Arc::new(view(page, size, options))));
    profile::join(&profile, page);
}

/// Its profile's store takes pages.
fn start(page: u32, context: &mut RequestContext) {
    let view = PAGES.with(|p| p.borrow().get(&page).cloned());
    if let Some(view) = view.filter(|view| !view.open(context)) {
        say(ToApp::LoadFailed { page, address: view.address(), reason: "the web engine could not make the page".into() });
        closed(page);
    }
}

fn closed(page: u32) {
    let was_there = PAGES.with(|p| p.borrow_mut().remove(&page));
    if let Some(view) = was_there {
        say(ToApp::Closed { page });
        profile::leave(view.profile());
    }
    if IS_ENDING.load(Ordering::Acquire) && PAGES.with(|p| p.borrow().is_empty()) && !download::has_closing() {
        quit_message_loop();
    }
}

fn end() {
    if IS_ENDING.swap(true, Ordering::AcqRel) {
        return;
    }
    download::end();
    let views: Vec<_> = PAGES.with(|p| p.borrow().values().cloned().collect());
    if views.is_empty() && !download::has_closing() {
        quit_message_loop();
    }
    views.iter().for_each(|v| v.close());
}

/// What a page does, as its state whole each time.
fn events(page: u32) -> Events {
    struct Now {
        life: Life,
        address: Option<String>,
        title: String,
        loading: [bool; 3],
        shows_error: bool,
        /// Why the process is gone, while `life` says that it is.
        ended: Option<Ended>,
    }
    // Up to 2 MB, and it is said again with each change of the page.
    let short = |mut address: String| {
        shorten(&mut address);
        address
    };
    let now = Mutex::new(Now { life: Life::Live, address: None, title: String::new(), loading: [true, false, false], shows_error: false, ended: None });
    Box::new(move |event| {
        if matches!(event, Event::Loading { loading: false, .. }) {
            paint::loaded(page);
        }
        let mut n = now.lock().unwrap();
        match event {
            Event::Address(address) => n.address = Some(short(address)),
            Event::Title(title) => n.title = title,
            Event::Loading { loading, can_back, can_forward } => {
                n.loading = [loading, can_back, can_forward];
                if loading {
                    n.life = Life::Live;
                }
            }
            Event::Crashed(ended) => (n.life, n.ended, n.loading[0]) = (Life::Crashed, Some(ended), false),
            Event::ErrorPage(shows) => {
                if std::mem::replace(&mut n.shows_error, shows) == shows {
                    return;
                }
            }
            Event::LoadFailed { address, reason } => return say(ToApp::LoadFailed { page, address, reason }),
            Event::Closed => return closed(page),
        }
        let [loading, can_back, can_forward] = n.loading;
        let ended = n.ended.filter(|_| n.life == Life::Crashed);
        say(ToApp::State { page, life: n.life, address: n.address.clone(), title: n.title.clone(), loading, can_back, can_forward, ended, shows_error: n.shows_error });
    })
}

/// A view's surface: the app's, over the line.
struct Sent {
    page: u32,
    /// Nothing but its state may be said of a page that nobody has taken.
    is_held: AtomicBool,
    lender: Mutex<Lender>,
    /// Without a graphics card: the memory that pictures go in, and which picture is in it now.
    blocks: Mutex<Vec<Block>>,
}

struct Block {
    memory: Memory,
    size: (u32, u32),
    picture: Option<u64>,
}

impl Sent {
    fn present(&self, layer: Layer, frame: Picture<'_>) {
        let Some(served) = SERVED.get().filter(|_| !self.is_held()) else { return };
        let mut number = None;
        let size = (frame.width, frame.height);
        let is_sent = self.lender.lock().unwrap().send(served, self.page, layer, size, |picture| {
            number = Some(picture);
            match frame.handle {
                FrameHandle::Bgra { data, .. } => self.in_memory(data, size, picture),
                handle => on_card(&handle),
            }
        });
        if let (false, Some(picture)) = (is_sent, number) {
            // Its memory is free again, if it got any.
            self.done(picture);
        }
    }

    fn popup(&self, place: Option<[f32; 4]>) {
        if !self.is_held() {
            say(ToApp::Popup { page: self.page, place });
        }
    }

    fn cursor(&self, cursor: Cursor) {
        if !self.is_held() {
            say(ToApp::Cursor { page: self.page, cursor });
        }
    }

    fn cursor_picture(&self, picture: &CursorPicture) {
        if !self.is_held() {
            cursor_parts(self.page, picture).for_each(say);
        }
    }

    fn focus_next(&self, forward: bool) {
        if !self.is_held() {
            say(ToApp::FocusLeaves { page: self.page, forward });
        }
    }

    fn caret(&self, caret: Option<Caret>) {
        if !self.is_held() {
            say(ToApp::Caret { page: self.page, place: caret.map(|c| c.place), is_secret: caret.is_some_and(|c| c.is_secret) });
        }
    }

    fn is_held(&self) -> bool {
        self.is_held.load(Ordering::Relaxed)
    }

    /// What the page had selected, for a copy or a cut.
    fn copied(&self, ticket: u64, text: &str) {
        if let Some(served) = SERVED.get() {
            served.copied(self.page, ticket, text);
        }
    }

    fn done(&self, picture: u64) -> Option<Layer> {
        if let Some(block) = self.blocks.lock().unwrap().iter_mut().find(|b| b.picture == Some(picture)) {
            block.picture = None;
        }
        self.lender.lock().unwrap().done(picture)
    }

    /// The rows in a block that the app has given back, or in a new one.
    fn in_memory(&self, data: &[u8], size: (u32, u32), picture: u64) -> Option<(Pixels, Vec<Handle>)> {
        let mut blocks = self.blocks.lock().unwrap();
        // Those of an older size are of no more use.
        blocks.retain(|b| b.picture.is_some() || b.size == size);
        let free = match blocks.iter().position(|b| b.picture.is_none()) {
            Some(free) => free,
            None => {
                blocks.push(Block { memory: Memory::new(size)?, size, picture: None });
                blocks.len() - 1
            }
        };
        let block = &mut blocks[free];
        let lent = block.memory.with(data, size)?;
        block.picture = Some(picture);
        Some(lent)
    }
}

/// Memory that is lent to the app again and again.
#[cfg(target_os = "linux")]
struct Memory(std::fs::File);

#[cfg(target_os = "linux")]
impl Memory {
    fn new(_: (u32, u32)) -> Option<Memory> {
        // SAFETY: a name that ends in zero.
        let made = unsafe { libc::memfd_create(c"picture".as_ptr(), libc::MFD_CLOEXEC) };
        // SAFETY: just made, and nothing else holds it.
        (made >= 0).then(|| Memory(unsafe { std::os::fd::FromRawFd::from_raw_fd(made) }))
    }

    /// The rows in it, for the app.
    fn with(&self, data: &[u8], (width, _): (u32, u32)) -> Option<(Pixels, Vec<Handle>)> {
        std::os::unix::fs::FileExt::write_all_at(&self.0, data, 0).ok()?;
        Some((Pixels::Memory { stride: width * 4 }, vec![self.0.try_clone().ok()?.into()]))
    }
}

#[cfg(target_os = "macos")]
struct Memory(Surface);

#[cfg(target_os = "macos")]
impl Memory {
    fn new((width, height): (u32, u32)) -> Option<Memory> {
        Surface::new(width, height).map(Memory)
    }

    /// The rows in it, for the app.
    fn with(&self, data: &[u8], (width, height): (u32, u32)) -> Option<(Pixels, Vec<Handle>)> {
        let row = width as usize * 4;
        // The system may make its rows longer.
        self.0.rows(|rows| {
            let longer = rows.len() / height as usize;
            rows.chunks_mut(longer).zip(data.chunks(row)).for_each(|(to, from)| to[..row].copy_from_slice(from));
        })?;
        Some((Pixels::Surface, vec![self.0.right()?]))
    }
}

/// What the graphics card has drawn, for the app. Lent by Chromium for this call.
fn on_card(handle: &FrameHandle<'_>) -> Option<(Pixels, Vec<Handle>)> {
    match handle {
        #[cfg(target_os = "linux")]
        FrameHandle::Dmabuf { fourcc, modifier, planes } => {
            let planes = &planes[..planes.len().min(HANDLES)];
            // SAFETY: descriptors that are open for this call.
            let copies = planes.iter().map(|p| unsafe { std::os::fd::BorrowedFd::borrow_raw(p.fd) }.try_clone_to_owned());
            let copies = copies.collect::<std::io::Result<_>>().ok()?;
            let planes = planes.iter().map(|p| Plane { offset: p.offset, stride: p.stride }).collect();
            Some((Pixels::Card { fourcc: *fourcc, modifier: *modifier, planes }, copies))
        }
        #[cfg(target_os = "macos")]
        // SAFETY: a surface that lives for this call.
        FrameHandle::IoSurface(surface) => Some((Pixels::Surface, vec![unsafe { Surface::hold(*surface) }.right()?])),
        _ => None,
    }
}
