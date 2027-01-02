//! The Node-API module Node loads (napi-rs): the protocol's calls over the core and a backend.
//!
//! Process model (specs/13-app-framework.md, section 4; docs/threads.md). The default (D76): the
//! launcher calls `run` on Node's main thread, where the backend's drawing loop blocks until the
//! window closes, and the app's JavaScript runs in a worker thread that calls `connect` and then
//! `apply` once per commit. The interface-thread model, an option: the launcher calls `runHere`
//! on the main thread, and the app's JavaScript runs on the drawing thread, Node's event loop run
//! from inside the drawing loop (`here.rs`). On Linux, with the backend built against the patched
//! renderer, `runOnThread` starts the drawing loop on a thread of the backend's own instead (the
//! single-context variant, kept for comparison).
//!
//! Batches and requests are decoded here, on the JavaScript thread, so the drawing thread never
//! parses JSON; events are encoded on the drawing thread and handed to JavaScript through a
//! thread-safe function.
//!
//! Environment: `KIT_INSPECT=PATH` serves the inspect interface (kit_core::inspect) on PATH;
//! `KIT_FONT_INTERFACE`, `KIT_FONT_CODE` and `KIT_FONT_SCRIPTS` name the font files
//! (kit_core::backend::Fonts);
//! `KIT_TITLE_BAR=hidden` opens the window without its title bar (kit_core::backend::TitleBar);
//! `KIT_MIN_SIZE=WxH` is the smallest the window may be made (kit_core::backend::min_size_from_env);
//! `KIT_RUNS_WITHOUT_WINDOW=1` keeps the process when its window closes, and with it
//! `KIT_WINDOWLESS=1` starts it with none (kit_core::backend::WindowSpec).

use std::ffi::OsString;
use std::os::unix::ffi::OsStringExt;
use std::sync::Arc;
use std::time::Duration;

use kit_core::backend::{Backend, Fonts, PlatformBehavior, TitleBar, WindowSpec};
use kit_core::protocol::{Event, Request, decode_batch_with};
use napi::bindgen_prelude::*;
use napi::threadsafe_function::{ThreadsafeFunction, ThreadsafeFunctionCallMode};
use napi_derive::napi;

/// A line goes to the log in one write (kit_core::lines).
macro_rules! eprintln {
    ($($part:tt)*) => { ::kit_core::lines::say(::std::format_args!($($part)*)) };
}

#[cfg(feature = "web")]
mod web;
mod apps;
mod terminal;
mod video;
mod file_requests;
mod password_calls;
mod folder_choice;
mod show_requests;
mod sqlite_keep_log;
mod filters;
#[cfg(feature = "test-hooks")]
mod test_surface;
mod here;
#[cfg(unix)]
mod fs;

/// The backend this module is built with: the one place that chooses it.
fn backend() -> &'static impl Backend {
    &kit_backend_rune::BACKEND
}

/// JavaScript thread: whether the logo key is Command here: on our desktop, unless the person chose
/// Control (`commandkey` tells a change).
#[napi]
pub fn is_command_logo() -> bool {
    is_our_desktop() && !kit_core::backend::is_control_chosen()
}

/// JavaScript thread: the accent in light, `#rrggbb`: the person's, or ours where the desktop gives
/// none (`accent` tells a change).
#[napi]
pub fn accent() -> String {
    let c = kit_backend_rune::accent::now();
    format!("#{:02x}{:02x}{:02x}", c.r, c.g, c.b)
}

/// Keeps who the compositor is, so that a later [`is_socket_peer`] of the desktop goes by it: called by
/// the launcher before any of the app's code runs, and before a handed-in display is taken.
#[napi]
pub fn keep_compositor() {
    kit_backend_rune::keep_compositor();
}

/// JavaScript thread: whether the other end of the connected Unix socket `fd` is the program expected,
/// as the system says it (T2884): `app`, the image's app of that id; without one, the desktop. No
/// wherever that cannot be told, and off Linux. It blocks for at most the look under a process's root.
#[napi]
pub fn is_socket_peer(fd: i32, app: Option<String>) -> bool {
    kit_backend_rune::is_socket_peer(fd, app.as_deref())
}

/// Whether this is a desktop that has a key for shortcuts of the person's choice
/// (`kit_core::backend::is_command_logo`). The environment is read once, for the window and for the
/// app's code.
fn is_our_desktop() -> bool {
    static IS: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *IS.get_or_init(|| kit_core::backend::is_command_logo(std::env::var("XDG_CURRENT_DESKTOP").ok().as_deref()))
}

fn window(title: String, width: f64, height: f64, args: Vec<String>) -> WindowSpec {
    WindowSpec {
        title,
        is_command_logo: is_our_desktop(),
        width: width as f32,
        height: height as f32,
        // The launcher sets it from the app's declaration (`kit.minSize`).
        min_size: kit_core::backend::min_size_from_env(),
        inspect: std::env::var("KIT_INSPECT").ok().filter(|s| !s.is_empty()),
        fonts: Fonts::from_env(),
        backend_args: args,
        platform: PlatformBehavior::from_env(),
        title_bar: TitleBar::from_env(),
        // The launcher sets these from the app's declaration (`kit` in package.json).
        app_id: std::env::var("KIT_APP_ID").ok().filter(|s| !s.is_empty()),
        shell: std::env::var("KIT_SHELL").is_ok_and(|v| v == "1"),
        runs_without_window: std::env::var("KIT_RUNS_WITHOUT_WINDOW").is_ok_and(|v| v == "1"),
        starts_windowless: std::env::var("KIT_WINDOWLESS").is_ok_and(|v| v == "1"),
        ends_when_hung: std::env::var("KIT_ENDS_WHEN_HUNG").is_ok_and(|v| v == "1") && std::env::var_os("WAYLAND_SOCKET").is_some(),
        // Our checks' only (docs/environment.md); the launcher keeps it from the app's code.
        test_shows_before_content: std::env::var("KIT_TEST_SHOW_BEFORE_CONTENT").is_ok_and(|v| v == "1"),
    }
}

/// Main thread, first thing after the module is loaded: the Vulkan loader closes no driver from
/// here on (kit_backend_rune::keep_graphics_drivers, T1887).
#[napi]
pub fn keep_graphics_drivers() {
    kit_backend_rune::keep_graphics_drivers()
}

/// Main thread: open the window and run the drawing loop until it closes. Blocks.
/// `args` are backend flags, passed through unchanged (diagnostics only).
#[napi]
pub fn run(title: String, width: f64, height: f64, args: Vec<String>) -> Result<()> {
    backend().run(window(title, width, height, args));
    Ok(())
}

/// Linux only, with the backend built against the patched renderer: start the drawing loop on
/// a thread of its own and return at once. Elsewhere, an error.
#[napi]
pub fn run_on_thread(title: String, width: f64, height: f64, args: Vec<String>) -> Result<()> {
    backend().run_detached(window(title, width, height, args)).map_err(Error::from_reason)
}

/// Main thread, while the main script runs: open the window and run the drawing loop here, with
/// the app's JavaScript on this same thread (`here.rs`). `start` loads the app once the window
/// exists; `drain` runs pending ticks and promise reactions (`process._tickCallback`). Blocks
/// until the window closes.
#[napi]
pub fn run_here(env: Env, title: String, width: f64, height: f64, args: Vec<String>, start: Function<(), ()>, drain: Function<(), ()>) -> Result<()> {
    let w = window(title, width, height, args);
    here::run_here(env.raw(), start.value().value, drain.value().value, move || backend().run(w)).map_err(Error::from_reason)
}

pub(crate) fn backend_ready(t: Duration) -> std::result::Result<(), String> {
    backend().wait_ready(t)
}

pub(crate) fn post_ui() -> kit_core::surface::PostUi {
    backend().post_ui().expect("the backend runs tasks on its thread")
}

type EventFn = ThreadsafeFunction<String, (), String, Status, false>;

/// JavaScript thread: register the event callback and wait (up to 10 s) for the window.
#[napi]
pub fn connect(env: Env, on_event: Function<String, ()>) -> Result<()> {
    // The app's program may have been loaded anew: what an earlier one asked for is nobody's now.
    kit_core::recovery_keys::forget_all();
    if here::connect(env.raw(), on_event.value().value) {
        backend().set_sink(Arc::new(|e: Event| here::deliver(e.encode())));
        return Ok(());
    }
    interactive_thread();
    let tsfn: Arc<EventFn> = Arc::new(on_event.build_threadsafe_function().callee_handled::<false>().build()?);
    backend().set_sink(Arc::new(move |e: Event| {
        tsfn.call(e.encode(), ThreadsafeFunctionCallMode::NonBlocking);
    }));
    // The worker's environment is torn down when its thread ends, however it ends (an uncaught
    // error, `process.exit`, being terminated): the window must not go on drawing as if the app
    // were there. The main thread's JavaScript cannot tell it, as it is held in `run`.
    env.add_env_cleanup_hook((), |_| backend().app_gone("its environment was torn down"))?;
    backend().wait_ready(Duration::from_secs(10)).map_err(Error::from_reason)
}

/// Any thread: the wall clock in milliseconds, the same one the backend stamps with, so that the
/// app's times for a drag's input compare with the backend's (docs/protocol.md, "Drag delay").
/// JavaScript's own wall clock (`performance.timeOrigin + performance.now()`) runs apart from it
/// by a few milliseconds, which once made a stage come out negative.
#[napi]
pub fn now() -> f64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs_f64() * 1000.0).unwrap_or(0.0)
}

/// JavaScript thread: the app has reached the `ping` numbered `seq` (docs/threads.md, "Busy
/// state").
#[napi]
pub fn pong(seq: f64) {
    backend().pong(seq as u64)
}

// The shared styles of the interface on this thread (kit_core::styles): one table per
// JavaScript thread, so a worker started again begins with an empty one. A picture's batch
// shares the window's table: both are decoded on the thread that encoded them.
thread_local! {
    static STYLES: std::cell::RefCell<kit_core::styles::StyleTable> = Default::default();
}

/// JavaScript thread: one commit. Decoded here, applied before the next frame. Returns the
/// number of ops.
#[napi]
pub fn apply(batch: String) -> Result<u32> {
    let b = STYLES.with(|t| decode_batch_with(&mut t.borrow_mut(), &batch)).map_err(Error::from_reason)?;
    let n = b.ops.len() as u32;
    backend().submit(b).map_err(Error::from_reason)?;
    Ok(n)
}

/// JavaScript thread: bytes an image element draws from (`kit_core::image`, `docs/images.md`),
/// handed over once beside the batches and named by `id` in its `image` prop. Copied here, so
/// the interface may let its buffer go.
#[napi]
pub fn put_bytes(id: f64, data: napi::bindgen_prelude::Uint8Array) {
    kit_core::image::put_bytes(id as u64, std::sync::Arc::from(&data[..]));
}

/// JavaScript thread: no element uses the bytes under `id` any more.
#[napi]
pub fn drop_bytes(id: f64) {
    kit_core::image::drop_bytes(id as u64);
}

/// JavaScript's hold on pixels decoded elsewhere (`kit_core::image::put_pixels`, docs/images.md),
/// until it lets go of them or is collected; what draws them has its own.
#[napi(custom_finalize)]
pub struct HeldPixels(Option<std::sync::Arc<kit_core::image::Pixels>>);

#[napi]
impl HeldPixels {
    /// The engine is told of their size: it sees only a small object, and would collect a hundred
    /// large pictures no sooner than a hundred small ones.
    fn new(env: &Env, p: std::sync::Arc<kit_core::image::Pixels>) -> Result<Self> {
        env.adjust_external_memory(p.rgba.len() as i64)?;
        Ok(Self(Some(p)))
    }

    /// Their number in an `image` prop or a record; 0 once released.
    #[napi(getter)]
    pub fn id(&self) -> f64 {
        self.0.as_ref().map_or(0.0, |p| p.id as f64)
    }

    #[napi]
    pub fn release(&mut self, env: &Env) -> Result<()> {
        if let Some(p) = self.0.take() {
            env.adjust_external_memory(-(p.rgba.len() as i64))?;
        }
        Ok(())
    }
}

impl ObjectFinalize for HeldPixels {
    fn finalize(mut self, env: Env) -> Result<()> {
        self.release(&env)
    }
}

/// JavaScript thread: a picture's pixels, checked and copied here once, so the interface may let its
/// array go; or the kind of failure they are refused for.
#[napi]
pub fn put_pixels(env: &Env, width: f64, height: f64, rgba: napi::bindgen_prelude::Uint8Array) -> Result<Either<HeldPixels, String>> {
    match kit_core::image::put_pixels(width, height, &rgba[..]) {
        Ok(p) => Ok(Either::A(HeldPixels::new(env, p)?)),
        Err(kind) => Ok(Either::B(kind.name().to_string())),
    }
}

/// JavaScript thread, synchronous: the pixels of one of the interface's own drawings, `side` a side,
/// from the SVG that our code wrote for it (`kit_backend_rune::draw_own_svg`). Never for a file or for
/// bytes that came from outside, which the confined helper decodes: a text longer than our drawings
/// are is refused.
#[napi]
pub fn draw_own_svg(env: &Env, svg: String, side: u32) -> Result<HeldPixels> {
    HeldPixels::new(env, kit_backend_rune::draw_own_svg(&svg, side).map_err(Error::from_reason)?)
}

/// Any thread, synchronous: values the drawing thread publishes (docs/protocol.md, requests).
#[napi]
pub fn request(json: String) -> Result<String> {
    let r = Request::decode(&json).map_err(Error::from_reason)?;
    backend().request(r).map(|v| v.to_string()).map_err(Error::from_reason)
}

/// The app's JavaScript makes what the next frame shows, so its thread is scheduled as the
/// drawing thread is: on macOS at the interactive quality of service, ahead of background work
/// (a worker thread starts at the default class, which shares the cores with every build and
/// indexer on the machine; the drawing thread is raised by the backend). On Linux it asks for short
/// turns, as the drawing thread does, and is given a fast core while the app is in front
/// (kit_core::turns).
fn interactive_thread() {
    #[cfg(target_os = "linux")]
    kit_core::turns::ask_for_short_turns();
    #[cfg(target_os = "linux")]
    kit_core::turns::javascript_runs_here();
    #[cfg(target_os = "macos")]
    {
        unsafe extern "C" {
            fn pthread_set_qos_class_self_np(class: u32, relative_priority: i32) -> i32;
        }
        /// `QOS_CLASS_USER_INTERACTIVE` of `<sys/qos.h>`.
        const QOS_CLASS_USER_INTERACTIVE: u32 = 0x21;
        // SAFETY: changes only the calling thread's scheduling class.
        unsafe {
            pthread_set_qos_class_self_np(QOS_CLASS_USER_INTERACTIVE, 0);
        }
    }
}

/// A picture rendered off screen (`kit_core::picture`): premultiplied B, G, R, A bytes.
#[napi(object)]
pub struct RenderedPicture {
    pub width: u32,
    pub height: u32,
    pub pixels: Buffer,
}

/// JavaScript thread: renders a tree off screen (docs/pictures.md). `batch` holds the whole
/// tree's operations, decoded here with this thread's shared styles; the picture renders on the
/// backend's own thread, and the promise settles with it or is rejected with `"KIND: DETAIL"`.
/// Nothing of Node's own thread pool waits for it.
#[napi(ts_return_type = "Promise<RenderedPicture>")]
pub fn render_picture<'a>(env: &'a Env, spec: String, batch: String) -> Result<Object<'a>> {
    let (deferred, promise) = env.create_deferred::<RenderedPicture, _>()?;
    // The batch first, always: the styles it shares are then known to the window's later batches
    // whatever becomes of the picture.
    let b = STYLES.with(|t| decode_batch_with(&mut t.borrow_mut(), &batch)).map_err(|e| format!("failed: {e}"));
    let decoded = b.and_then(|b| kit_core::picture::Spec::decode(&spec).map(|spec| (spec, b)).map_err(|f| f.message()));
    match decoded {
        Err(message) => deferred.reject(Error::from_reason(message)),
        Ok((spec, b)) => backend().render_picture(
            spec,
            b,
            Box::new(move |r| match r {
                Ok(p) => deferred.resolve(move |_env| Ok(RenderedPicture { width: p.width, height: p.height, pixels: p.pixels.into() })),
                Err(f) => deferred.reject(Error::from_reason(f.message())),
            }),
        ),
    }
    Ok(promise)
}

/// JavaScript thread: serve as the desktop's painter under `set` (`kit_core::painter`,
/// docs/painter.md). Each event (a piece asked for, a piece that failed, the link's end) is
/// handed to `on_event` as JSON. The callback keeps Node's loop alive while the link lasts.
/// `display`: the shell's connection as the launcher took it (owned from here on); none, the
/// environment's `WAYLAND_SOCKET`.
#[napi]
pub fn painter_serve(set: String, on_event: Function<String, ()>, display: Option<i32>) -> Result<()> {
    let tsfn: Arc<EventFn> = Arc::new(on_event.build_threadsafe_function().callee_handled::<false>().build()?);
    backend()
        .painter_serve(
            &set,
            display,
            Arc::new(move |e: kit_core::painter::Event| {
                tsfn.call(e.encode(), ThreadsafeFunctionCallMode::NonBlocking);
            }),
        )
        .map_err(Error::from_reason)
}

/// JavaScript thread: name another set while serving.
#[napi]
pub fn painter_set(set: String) -> Result<()> {
    backend().painter_set(&set).map_err(Error::from_reason)
}

/// JavaScript thread: the answer to the piece numbered `serial`: its tree's batch (decoded here
/// with this thread's shared styles, as a picture's is) and its two numbers in points, or, with
/// `batch` undefined, the reason it cannot be painted.
#[napi]
pub fn painter_answer(serial: u32, batch: Option<String>, a: f64, b: f64, reason: Option<String>) {
    let answer = match batch {
        Some(batch) => STYLES
            .with(|t| decode_batch_with(&mut t.borrow_mut(), &batch))
            .map(|batch| kit_core::painter::Answer { batch, a: a as f32, b: b as f32 })
            .map_err(|e| format!("the piece's tree: {e}")),
        None => Err(reason.unwrap_or_else(|| "the painter gave no tree".into())),
    };
    backend().painter_answer(serial, answer)
}

/// Main thread, before the app's code runs (docs/app-structure.md, "Launches"): `paths`, this
/// start's own open (made absolute by the launcher, nothing folded, each its bytes; none: activate);
/// `windowless`, a start with no launch of its own; `is_single`, the app is its id's one process
/// (not a second instance for tests, nor macOS yet). Answers "first" (go on), "forwarded" (the
/// running app has the launch: exit 0), "yielded" (the app's own unit found its name held by
/// another process, said in one line: exit 0, T579), or throws with the reason (exit non-zero,
/// nothing sent).
/// An open is checked against what the app declares it opens (`KIT_OPENS`, and where,
/// `KIT_OPENS_WITHIN`; kit_core::opens) first, by the rules an open on the bus is checked by: one refused starts nothing and sends
/// nothing (T558). `from_bus`: started by the session's bus for a call it holds (`--from-bus`):
/// the call is the launch, and "answered" (exit 0, nothing shown) when it was refused.
#[napi]
pub fn claim_instance(id: Option<String>, paths: Vec<Uint8Array>, windowless: bool, is_single: bool, from_bus: Option<bool>) -> Result<String> {
    if from_bus == Some(true) {
        if !paths.is_empty() {
            return Err(Error::from_reason("--from-bus takes its launch from the bus's call, not from --open"));
        }
        let otherwise = (!windowless).then_some(kit_core::launch::Launch::Activate);
        return answer(backend().claim(id.as_deref(), kit_core::backend::Start::FromBus { otherwise }, is_single));
    }
    let own = match (windowless, paths.is_empty()) {
        (true, true) => None,
        (true, false) => return Err(Error::from_reason("--open names what to show, and --windowless shows nothing")),
        (false, true) => Some(kit_core::launch::Launch::Activate),
        (false, false) => {
            // A path is absolute by now; what is not came after `--uris`, as written.
            let flag = if paths.iter().all(|p| p.starts_with(b"/")) { "--open" } else { "--uris" };
            let refused = |r: kit_core::launch::Refusal| Error::from_reason(format!("{flag}: {}", r.message()));
            let paths: Vec<OsString> = paths.iter().map(|p| OsString::from_vec(p.to_vec())).collect();
            Some(kit_core::opens::Opens::from_env().check_own(&paths).map_err(refused)?)
        }
    };
    answer(backend().claim(id.as_deref(), kit_core::backend::Start::Own(own), is_single))
}

/// The variables this start's token came in, and any left by the program that started this one:
/// the launcher takes them out of the environment once `claim_instance` has read it (T511).
#[napi]
pub fn token_variables() -> Vec<String> {
    kit_core::launch::TOKEN_VARIABLES.map(str::to_string).to_vec()
}

/// The thread that loads the app's code, once it has (`true`) or once it has failed to (`false`,
/// before `exitNow`): the launches the bus handed this start meanwhile are answered (T714).
#[napi]
pub fn app_loaded(is_loaded: bool) {
    backend().app_loaded(is_loaded)
}

/// The app's thread, once an error that nothing caught has taken its whole tree down (a built app):
/// with no window of it on screen the process ends with status 1, saying `error`; with one, this
/// returns and nothing changes (T306).
#[napi]
pub fn app_failed(error: String, has_drawn: bool) {
    backend().app_failed(&error, has_drawn)
}

/// Main thread, in the process an app's unit runs as it stops (`kit-react did-not-start`; T714):
/// answers what the session's bus holds for `id` when the unit's last run was not seen to start.
/// Throws with the reason when it could not. The caller then ends the process at once with
/// `exitNow`, and writes nothing before: the name may be held until it ends.
#[napi]
pub fn did_not_start(id: String) -> Result<()> {
    backend().did_not_start(&id).map_err(Error::from_reason)
}

fn answer(claim: kit_core::backend::Claim) -> Result<String> {
    match claim {
        kit_core::backend::Claim::First => Ok("first".into()),
        kit_core::backend::Claim::Forwarded => Ok("forwarded".into()),
        kit_core::backend::Claim::Answered => Ok("answered".into()),
        kit_core::backend::Claim::Yielded(why) => {
            eprintln!("kit-react start: {why}");
            Ok("yielded".into())
        }
        kit_core::backend::Claim::Refused(why) => Err(Error::from_reason(why)),
    }
}

/// JavaScript thread: the app has finished what it does on `closing` (its handlers have settled):
/// the process may end now, before the bound (kit_core::backend::CLOSING_BOUND).
#[napi]
pub fn closing_done() {
    backend().closing_done()
}

/// JavaScript thread: a write of a database begins (`true`) or is over; a process that is ending
/// waits for it (kit_core::apps::writing). Here rather than a request: it must be known while the
/// write holds this thread.
#[napi]
pub fn writing(begins: bool) {
    kit_core::apps::writing(begins)
}

/// Marks an inherited descriptor close-on-exec (`FD_CLOEXEC`), so that no program the process
/// starts holds it: a shell piece's display connection and the compositor's feed
/// (docs/shell-surfaces.md, "What a piece hands its children"). The launcher calls it in the main
/// thread before anything else can start a child. Node marks inherited descriptors so at its own
/// start today (seen on Linux, T431); this does not rely on it. False when the descriptor is not
/// open, or on a system without descriptors.
#[napi]
pub fn close_on_exec(fd: i32) -> bool {
    #[cfg(unix)]
    {
        // SAFETY: `fcntl` with F_GETFD and F_SETFD reads and sets one descriptor's flags; a number
        // that is not an open descriptor makes it fail with EBADF, which is returned as false.
        unsafe {
            let flags = libc::fcntl(fd, libc::F_GETFD);
            flags >= 0 && libc::fcntl(fd, libc::F_SETFD, flags | libc::FD_CLOEXEC) == 0
        }
    }
    #[cfg(not(unix))]
    {
        let _ = fd;
        false
    }
}

/// Closes the process to the person's other programs, for good: none can stop it to look in it, open
/// its descriptors or read its memory, and it leaves no core dump (`PR_SET_DUMPABLE`). For the piece
/// that draws the locked screen, whose line to the compositor another could else speak on
/// (docs/shell-surfaces.md, "The locked screen"; T2218). False where it cannot be done.
#[napi]
pub fn close_to_others() -> bool {
    #[cfg(target_os = "linux")]
    {
        // SAFETY: it sets one flag of this process, and takes no pointer.
        unsafe { libc::prctl(libc::PR_SET_DUMPABLE, 0, 0, 0, 0) == 0 }
    }
    #[cfg(not(target_os = "linux"))]
    {
        false
    }
}

/// Dev setting (T343): on a platform whose spell checker cannot be asked which words it accepts
/// (macOS), the English autocorrect word list stands in for the dictionary while `on`, so that
/// the rule can be tried by typing in the canvas; it is loaded here. Never on our OS. Set from the
/// canvas; not an interface to write an app against, and removed once macOS has a correction of its
/// own (D216).
#[napi]
pub fn dev_autocorrect_stand_in(on: bool) {
    kit_autocorrect::set_dev_stand_in(on);
    if on && !cfg!(target_os = "linux") {
        let _ = kit_autocorrect::Library::global().words("en-US");
    }
}

/// Quit the app: its process ends, with status 0, after its `closing` (reason `quit`).
#[napi]
pub fn quit() {
    backend().quit()
}

/// Any thread: end the process at once with `status`, after the caller has written why (a start
/// whose app cannot load, T384: `packages/cli/node/start-failure.mjs`). Closing the window would
/// end it with 0, and a worker's `process.exit` ends only its thread. `_exit`, not
/// `std::process::exit`: the teardown that `exit` runs on the calling thread can fault while
/// another thread still uses what it tears down, as `kit_backend_rune::shell::unavailable` says.
#[napi]
pub fn exit_now(status: i32) {
    unsafe extern "C" {
        fn _exit(status: i32) -> !;
    }
    // SAFETY: `_exit` is in every C library this builds against, takes any status, and does not
    // return.
    unsafe { _exit(status) }
}
