//! The Rune backend: the only crate that names Rune.
//!
//! It draws the core's tree with Rune and turns Rune's input into the core's events. Threads:
//! Rune's loop runs on the thread that calls [`RuneBackend::run`] (on macOS it must be the
//! process's main thread) and blocks there until the window closes; batches arrive from another
//! thread and are queued with Rune's `AppHandle::update_if`; events go out through the sink.
//! Springs, transitions, loops, hover and press states, scrolling, text editing and the
//! bindings all run on Rune's thread, so they keep going while the interface is busy.
//!
//! `docs/backend.md` describes the boundary with the core.

// The surface registry's `Sync` check walks the renderer's GPU types on Linux, deeper than the
// default limit of 128.
#![recursion_limit = "256"]

/// A line goes to the log in one write (kit_core::lines).
macro_rules! eprintln {
    ($($part:tt)*) => { ::kit_core::lines::say(::std::format_args!($($part)*)) };
}

mod activation;
mod autocorrect;
#[cfg(target_os = "linux")]
mod bus;
mod busy;
mod closing;
#[cfg(target_os = "linux")]
mod command_token;
mod content_size;
mod cut_text;
mod display_scale;
mod drags;
mod draggable;
mod first_content;
mod group_focus;
mod group_press;
mod caret;
mod host;
mod icons;
mod image;
mod inspect;
mod keys;
mod launches;
mod live;
mod material;
mod min_size;
mod motion;
mod multiline;
mod overlay;
mod paint;
#[cfg(target_os = "linux")]
mod painter;
mod paragraph;
mod picture;
#[cfg(feature = "overlay-surfaces")]
mod popups;
mod platform;
mod present;
mod pointer;
mod range;
mod rest;
mod scroll_bar;
mod scroll_fade;
mod edge_fade;
mod scroll_record;
pub mod surface;
mod system_menus;
mod resized;
mod rows;
mod scene;
mod shape;
mod shell;
#[cfg(target_os = "linux")]
mod start;
mod template;
mod unfinished;
mod view;
mod view_size;
mod window;
#[cfg(target_os = "linux")]
mod work_line;

use std::rc::Rc;
use std::sync::{Arc, Condvar, Mutex, OnceLock};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use kit_core::backend::{Backend, EventSink, WindowSpec};
use kit_core::protocol::{Batch, Event, Request};
use rune::{App, AppHandle, AppSpec, Tx};
use serde_json::{Value, json};

use view::Host;

// ---------------------------------------------------------------------------------------------
// Shared between the threads

static SINK: Mutex<Option<EventSink>> = Mutex::new(None);
pub(crate) static HANDLE: OnceLock<Handle> = OnceLock::new();

/// Where work for the drawing thread goes. In an app with a window its one state does it all. In an
/// app of shell surfaces the app's own state draws nothing, and what is about an element on the
/// screen is for the state of the surface that draws it (host.rs, shell.rs).
pub(crate) struct Handle {
    pub app: AppHandle<Host>,
}

impl Handle {
    /// What is the program's: `f` runs once, after the batches queued before it. When it returns
    /// true, all that is on the screen is drawn again.
    pub fn update_if(&self, f: impl FnOnce(&mut Host, &mut Tx) -> bool + Send + 'static) {
        self.app.update_if(move |h, tx| {
            let is_changed = f(h, tx);
            if is_changed && shell::active() {
                shell::redraw();
                return false;
            }
            is_changed
        });
    }

    /// What is an element's: `f` runs in the state that draws the one `find` gives, or in the app's
    /// own when nothing draws it.
    pub fn update_where(
        &self,
        find: impl FnOnce(&kit_core::tree::Tree) -> Option<kit_core::NodeId> + Send + 'static,
        f: impl FnOnce(&mut Host, &mut Tx) -> bool + Send + 'static,
    ) {
        if !shell::active() {
            return self.app.update_if(f);
        }
        self.app.update_if(move |h, tx| {
            let root = {
                let tree = h.tree();
                find(&tree).and_then(|id| tree.root_of(id))
            };
            match root.and_then(shell::drawing) {
                Some(o) => {
                    o.update_if(f);
                    false
                }
                None => f(h, tx),
            }
        });
    }

    /// `f` gives the elements that changed: the window, or the surfaces that draw them, are drawn
    /// again.
    pub fn redraw_changed(&self, f: impl FnOnce(&Host) -> Vec<kit_core::NodeId> + Send + 'static) {
        self.app.update_if(move |h, _tx| {
            let changed = f(h);
            if !shell::active() {
                return !changed.is_empty();
            }
            let roots: std::collections::HashSet<_> = {
                let tree = h.tree();
                changed.into_iter().filter_map(|id| tree.root_of(id)).collect()
            };
            for o in roots.into_iter().filter_map(shell::drawing) {
                o.update_if(|_, _| true);
            }
            false
        });
    }

    /// What each state has of its own: `f` runs in the window's, or in every surface's.
    pub fn update_each(&self, f: impl Fn(&mut Host, &mut Tx) -> bool + Clone + Send + 'static) {
        if !shell::active() {
            return self.app.update_if(f);
        }
        self.app.update_if(move |_h, _tx| {
            for o in shell::all() {
                o.update_if(f.clone());
            }
            false
        });
    }

    /// The look the app asked for in place of the system's (`None`: the system's again). Only the
    /// view runs again: dark variants and light-dark tokens resolve there.
    pub fn set_look(&self, dark: Option<bool>) {
        let scheme = scheme(dark);
        // The menus macOS shows (system_menus.rs) take the application's look, not the window's.
        if cfg!(target_os = "macos") {
            self.app.set_color_scheme(scheme);
        }
        self.app.update_if(move |s, _tx| {
            s.program.dark_override.set(dark);
            false
        });
        self.update_each(move |_s, tx| {
            // The window's own frame (the title bar on macOS) follows too.
            tx.set_color_scheme(scheme);
            // Lands at once, colours included, even if an animated batch is drawn
            // in the same frame (docs/protocol.md, "Motion").
            tx.instant();
            true
        });
    }

    pub fn quit(&self) {
        closing::quit_asked();
        self.app.quit()
    }
}

/// The renderer's word for the look the app asked for (`None`: the system's).
pub(crate) fn scheme(dark: Option<bool>) -> rune::ColorScheme {
    match dark {
        Some(true) => rune::ColorScheme::Dark,
        Some(false) => rune::ColorScheme::Light,
        None => rune::ColorScheme::System,
    }
}

enum Start {
    Waiting,
    Ready,
    Failed(String),
}
static START: (Mutex<Start>, Condvar) = (Mutex::new(Start::Waiting), Condvar::new());

fn set_start(s: Start) {
    let (m, c) = &START;
    *m.lock().unwrap() = s;
    c.notify_all();
}

/// An app's thread is connected and has not ended: something will answer an event.
pub(crate) fn connected() -> bool {
    SINK.lock().unwrap().is_some() && !busy::gone()
}

pub(crate) fn emit(e: Event) {
    let e = template::translate(e);
    rows::note_event(&e);
    if shell::active() {
        shell::note_used(&e);
    }
    let s = SINK.lock().unwrap().clone();
    if let Some(s) = s {
        let counted = busy::sent(&e);
        s(e);
        if counted {
            busy::trail();
        }
    }
}

/// With KIT_TRACE_WINDOW, a line on the app's log for each step of the window's state that the
/// backend sees (docs/environment.md): what happened, when, and `fields` (JSON members, or none).
pub(crate) fn trace_window(what: &str, fields: &str) {
    static ON: OnceLock<bool> = OnceLock::new();
    if *ON.get_or_init(|| std::env::var_os("KIT_TRACE_WINDOW").is_some()) {
        let comma = if fields.is_empty() { "" } else { "," };
        eprintln!(r#"{{"event":"trace-window","side":"backend","what":"{what}","at":{:.1}{comma}{fields}}}"#, now_ms());
    }
}

pub(crate) fn now_ms() -> f64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs_f64() * 1000.0).unwrap_or(0.0)
}

#[derive(Default, Clone, Copy)]
pub(crate) struct Stats {
    pub batches: u64,
    pub ops: u64,
    pub apply_us: f64,
    pub views: u64,
    pub view_us: f64,
    pub built: u64,
    pub last_view_us: f64,
    pub last_built: u64,
    pub last_apply_us: f64,
    pub last_ops: u64,
    /// The deleted nodes' entries removed from the backend's tables (host.rs, T541): how many
    /// times, for how many nodes, and the time it took in all and at most.
    pub forgets: u64,
    pub forgot_nodes: u64,
    pub forget_us: f64,
    pub max_forget_us: f64,
}
pub(crate) static STATS: Mutex<Stats> = Mutex::new(Stats {
    batches: 0,
    ops: 0,
    apply_us: 0.0,
    views: 0,
    view_us: 0.0,
    built: 0,
    last_view_us: 0.0,
    last_built: 0,
    last_apply_us: 0.0,
    last_ops: 0,
    forgets: 0,
    forgot_nodes: 0,
    forget_us: 0.0,
    max_forget_us: 0.0,
});
/// Whether an assistive client (a screen reader, an automation or window tool) is reading the
/// window's accessibility tree, as of the last view: the renderer keeps that tree up to date
/// only then, and doing so is part of every frame's cost (T075). `assistive` in the `stats`
/// request's answer.
pub(crate) static ASSISTIVE: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// The renderer's physics for one of the framework's scrolling physics (the default:
/// `ScrollPhysics::default()`), for the scroll replay example and its checks
/// (examples/scroll_trace.rs, tests/conformance/run.py `scroll-replay` and `mac-list`).
#[doc(hidden)]
pub fn scroll_physics(p: kit_core::backend::ScrollPhysics) -> rune::ScrollPhysics {
    platform::scroll_physics(p)
}

/// The same physics with a flick's glide launched as `launch` says (examples/scroll_trace.rs).
#[doc(hidden)]
pub fn with_launch(p: rune::ScrollPhysics, launch: kit_core::backend::GlideLaunch) -> rune::ScrollPhysics {
    platform::with_launch(p, launch)
}


/// Our scrolling on a window of the renderer's, of any state, as every app's window has it: the
/// default physics, the wheel, and on macOS the system's momentum dropped (platform.rs), for the
/// macOS flick check (examples/mac_flick.rs).
#[doc(hidden)]
pub fn with_our_scrolling<S: 'static>(app: rune::App<S>) -> rune::App<S> {
    platform::scrolling(app, kit_core::backend::ScrollPhysics::default()).on_window_event(platform::on_scroll_event::<S>)
}

/// Points one mouse-wheel line scrolls in the framework's own scrolling on macOS, shown at once
/// (no easing), for the same example and check.
#[doc(hidden)]
pub fn mac_wheel_line() -> f32 {
    platform::MAC_WHEEL_LINE
}

/// The app's JavaScript runs on the drawing thread (node-host's interface-thread model): a list
/// that asks for rows has its answer when `emit` returns, and does not wait.
pub fn set_js_on_interface_thread(on: bool) {
    rows::set_js_here(on);
}

/// JavaScript starts or ends a run on the interface thread (the busy watchdog, busy.rs).
pub fn js_enter() {
    busy::js_enter();
}

pub fn js_leave() {
    busy::js_leave();
}

// ---------------------------------------------------------------------------------------------
// The backend

/// The Rune backend. There is one per process (Rune runs one app loop per process).
pub struct RuneBackend;

pub static BACKEND: RuneBackend = RuneBackend;

/// Rune's own flags for a window spec: the backend's pass-through flags, plus Rune's inspect
/// socket next to ours when the inspect interface is asked for.
fn rune_args(w: &WindowSpec) -> Vec<String> {
    let mut args = w.backend_args.clone();
    if let Some(path) = &w.inspect {
        args.push("--inspect-socket".into());
        args.push(inspect::renderer_socket(path));
    }
    args
}

fn leak(s: String) -> &'static str {
    Box::leak(s.into_boxed_str())
}

/// A font file's bytes, read into the one allocation the renderer then keeps for as long as the app
/// runs. A `Vec` would be copied into it, and macOS 27 goes on counting the freed copy as the app's
/// (measured; macOS 15 does not, T653).
fn font_bytes(path: &str) -> std::io::Result<std::sync::Arc<[u8]>> {
    use std::io::Read;
    let mut file = std::fs::File::open(path)?;
    let size = usize::try_from(file.metadata()?.len()).map_err(std::io::Error::other)?;
    let mut bytes: std::sync::Arc<[u8]> = std::iter::repeat_n(0, size).collect();
    file.read_exact(std::sync::Arc::get_mut(&mut bytes).expect("no other holder yet"))?;
    Ok(bytes)
}

/// Registers the font files of one role and returns the first family they declare.
fn register_fonts(role: &str, files: &[String]) -> Option<String> {
    let mut first = None;
    for f in files {
        match font_bytes(f) {
            Ok(bytes) => {
                let families = rune::text::add_font(bytes);
                if families.is_empty() {
                    eprintln!("kit: {role} font {f}: not a font the renderer can read");
                }
                if first.is_none() {
                    first = families.into_iter().next();
                }
            }
            Err(e) => eprintln!("kit: {role} font {f}: {e}"),
        }
    }
    first
}

fn run_loop(w: WindowSpec) {
    if w.shell {
        // Exits with status 69 where no shell surface can be had, before anything opens.
        shell::start(w.app_id.clone());
    }
    if let Some(id) = &w.app_id {
        rune::set_app_id(id.clone());
    }
    // The application's own name for a screen reader, which else is the program file's: node, for
    // every app of ours (T981).
    #[cfg(target_os = "linux")]
    rune::rune_a11y::linux::set_app_name(w.title.clone());
    let title: &'static str = Box::leak(w.title.clone().into_boxed_str());
    let mut spec = AppSpec::<Host> { poll: Some(view::poll), on_key: Some(view::on_key), ..AppSpec::new(title, (w.width, w.height), Host::default, view::view) };
    // The smallest the window may be made: always kit's (min_size.rs), never the renderer's own
    // default.
    spec.min_size = Some(min_size::start(w.min_size, (w.width, w.height)));
    // The fonts of the two roles (kit_core::backend::Fonts), registered before the window opens
    // so the first frame uses them. Monospace text is shaped with ligatures off by the renderer.
    let interface = register_fonts("interface", &w.fonts.interface);
    let code = register_fonts("code", &w.fonts.code);
    if interface.is_some() || code.is_some() {
        let (sans, mono) = spec.families;
        spec.families = (
            interface.map(|f| leak(format!("{f}, {sans}, sans-serif"))).unwrap_or(sans),
            code.map(|f| leak(format!("{f}, {mono}, monospace"))).unwrap_or(mono),
        );
    }
    let _ = picture::FAMILIES.set(spec.families);
    // Each drawn frame is sampled for the lists' empty slots and its time (rows.rs), and
    // recorded with the scrolling (scroll_record.rs).
    // Presence is opt-in (docs/backend.md, "Motion"): an element that does not ask for an
    // entrance or exit, ours or one the renderer builds for us, appears and leaves at once.
    // Scene elements are drawn by our own GPU code on the renderer's device (scene.rs); a frame
    // without one is the renderer's own pass.
    // A fallback font that is not cached (a script no loaded font covers) loads before the frame
    // that needs it is drawn: the first frame shows the text in it, never missing-glyph boxes
    // that a later frame corrects (D70; the renderer's patch, patches/rune; T356).
    // Square selection highlights (paint::selection_look), set before the first frame.
    paint::selection_look();
    let app = App::new(spec).presence_opt_in(true).fallback_fonts_before_drawing(true).effect_compositor(scene::Scenes::default());
    // The app's last moment as its process ends (closing.rs, docs/app-structure.md): a close the
    // person asked for is noted for the reason, and the renderer waits for the app's answer to
    // `closing` before its fast exit. Its own timeout is a margin past ours, which closing.rs keeps.
    let app = app
        .on_close_request(closing::close_requested)
        .on_quit_request(unfinished::quit_requested)
        .on_quit_cleanup(closing::CLEANUP_WITHIN, closing::cleanup);
    // An app of shell surfaces opens no window: its own state applies the batches and draws
    // nothing, and each surface has a state of its own (shell.rs).
    // Any other's window presents nothing until it has content (first_content.rs, T590), but
    // under our checks' variable for a window shown before its content.
    first_content::set_holds(!w.shell && !w.test_shows_before_content);
    first_content::set_opening_size((w.width, w.height));
    let app = if w.shell {
        app.windowless().on_displays(shell::displays_changed)
    } else if w.test_shows_before_content {
        app
    } else {
        app.hold_first_present(None)
    };
    // An app that runs without a window keeps its process and its state when its window closes,
    // and gives back the window's drawing parts until it opens one again (closing.rs; T486). It
    // starts with none when asked (`kit-react start --windowless`).
    closing::RUNS_WITHOUT_WINDOW.store(w.runs_without_window, std::sync::atomic::Ordering::Relaxed);
    closing::WINDOW_OPEN.store(!w.shell && !(w.runs_without_window && w.starts_windowless), std::sync::atomic::Ordering::Relaxed);
    first_content::start(w.app_id.clone());
    if !w.shell && !(w.runs_without_window && w.starts_windowless) {
        first_content::window_made();
    }
    let app = match (w.runs_without_window, w.starts_windowless) {
        (true, true) => app.windowless().release_gpu_when_closed(),
        (true, false) => app.keep_running().release_gpu_when_closed(),
        (false, _) => app,
    };
    // The window's frame first: on Linux it may ask the compositor (shape.rs), which the
    // platform's frame hooks then need to know.
    let app = platform::apply(window::apply(app, w.title_bar, w.shell), w.platform).args(rune_args(&w)).on_frame_encoded(|f: &rune::FrameEncoded| {
        rows::frame_encoded(f);
        scroll_record::encoded(f);
        drags::frame_encoded(f);
        present::frame_ended(f);
        if f.outcome() == rune::FrameOutcome::Drawn {
            #[cfg(feature = "overlay-surfaces")]
            popups::frame_drawn(f);
        }
    });
    // What was told to the compositor for a window goes before it does (shape.rs). And overlays in
    // a surface of their own (popups.rs): their host hangs from the window, made on the thread that
    // holds the tree, and is told when the window closes.
    let app = app
        .on_window(|_window: &rune::WindowHandle| {
            shape::window_opened();
            resized::window_opened();
            #[cfg(feature = "overlay-surfaces")]
            {
                if !popups::enabled() {
                    popups::built_in_but_off();
                    return;
                }
                let win = _window.clone();
                if let Some(h) = HANDLE.get() {
                    h.update_if(move |_h, _tx| {
                        popups::bind(&win);
                        false
                    });
                }
            }
        })
        .on_window_released(|_: &rune::WindowHandle| shape::window_released());
    #[cfg(feature = "overlay-surfaces")]
    let app = app.on_close(|_h: &mut Host, _tx| popups::parent_closed());
    // The display server's word on whether the window is the active one (activation.rs).
    let app = app.on_activated(activation::activated);
    let _ = HANDLE.set(Handle { app: app.handle() });
    if let Some(path) = &w.inspect
        && let Err(e) = kit_core::inspect::serve(path, Arc::new(inspect::RuneInspector::new(path)))
    {
        eprintln!("kit: inspect socket {path}: {e}");
    }
    busy::start_watchdog();
    closing::catch_signals();
    launches::start_window(&app.handle());
    set_start(Start::Ready);
    // Does not return once the app has quit: the renderer ends the process itself (its fast exit),
    // after the app's last moment (closing.rs).
    app.run();
}

impl Backend for RuneBackend {
    fn run(&'static self, window: WindowSpec) {
        run_loop(window)
    }

    #[cfg(target_os = "linux")]
    fn run_detached(&'static self, window: WindowSpec) -> Result<(), String> {
        // Needs Rune built with patches/rune/0001-linux-event-loop-off-main-thread.patch, which
        // reads this variable. Without the patch, Rune refuses to start off the main thread and
        // the failure is reported to `wait_ready`.
        // SAFETY: set before the thread that reads it starts; nothing else reads the
        // environment concurrently at this point of start-up.
        unsafe { std::env::set_var("RUNE_ANY_THREAD", "1") };
        std::thread::Builder::new()
            .name("kit-ui".into())
            .spawn(move || {
                let r = std::panic::catch_unwind(move || run_loop(window));
                if let Err(p) = r {
                    let msg = p.downcast_ref::<String>().cloned().or_else(|| p.downcast_ref::<&str>().map(|s| s.to_string())).unwrap_or_default();
                    let message = format!(
                        "the renderer could not start off the main thread ({msg}); is the native module built against the patched renderer? (patches/rune/README.md)"
                    );
                    eprintln!("kit: {message}");
                    // `connect` may already have returned (the window handle exists before the
                    // loop starts), so the failure also goes out as events: the client logs the
                    // error and exits on `closed`.
                    set_start(Start::Failed(message.clone()));
                    emit(Event::Error { message });
                    emit(Event::Closed);
                }
            })
            .map_err(|e| e.to_string())?;
        Ok(())
    }

    #[cfg(not(target_os = "linux"))]
    fn run_detached(&'static self, _window: WindowSpec) -> Result<(), String> {
        Err("the drawing loop must run on the main thread on this platform".into())
    }

    fn render_picture(&self, spec: kit_core::picture::Spec, batch: Batch, done: kit_core::picture::Done) {
        picture::render(spec, batch, done)
    }

    #[cfg(target_os = "linux")]
    fn painter_serve(&self, set: &str, display: Option<i32>, sink: kit_core::painter::Sink) -> Result<(), String> {
        painter::serve(set, display, sink)
    }

    #[cfg(target_os = "linux")]
    fn painter_set(&self, set: &str) -> Result<(), String> {
        painter::set(set)
    }

    #[cfg(target_os = "linux")]
    fn painter_answer(&self, serial: u32, answer: Result<kit_core::painter::Answer, String>) {
        painter::answer(serial, answer)
    }

    fn set_sink(&self, sink: EventSink) {
        launches::connected(|| *SINK.lock().unwrap() = Some(sink));
        display_scale::connected();
        window::connected();
        min_size::connected();
        unfinished::set(None);
        busy::connected();
    }

    fn claim(&self, id: Option<&str>, start: kit_core::backend::Start, is_single: bool) -> kit_core::backend::Claim {
        // Before the bus's first call, which may bring a newer one.
        launches::keep_start_token();
        // A start by the bus has no launch of its own: its first call is (bus.rs, first_call).
        let (own, from_bus) = match start {
            kit_core::backend::Start::Own(own) => (own, None),
            kit_core::backend::Start::FromBus { otherwise } => (None, Some(otherwise)),
        };
        let actions = match kit_core::launch::parse_actions(&std::env::var("KIT_ACTIONS").unwrap_or_default()) {
            Ok(a) => a,
            Err(e) => {
                eprintln!("kit: KIT_ACTIONS: {e}: the app exports no action");
                Vec::new()
            }
        };
        #[cfg(target_os = "linux")]
        let (claim, own) = match id {
            Some(id) if is_single => {
                let claim = bus::claim(id, own.as_ref(), actions, kit_core::opens::Opens::from_env(), from_bus.clone());
                // A start by the bus that serves no name (no bus, or none that gives process
                // descriptors) waited for no call: it acts as one with none.
                let own = if bus::serving() { own } else { own.or(from_bus.flatten()) };
                (claim, own)
            }
            // Nothing serves a call: a start by the bus acts as one with no call.
            _ => (kit_core::backend::Claim::First, own.or(from_bus.flatten())),
        };
        #[cfg(not(target_os = "linux"))]
        let (claim, own) = {
            let _ = (id, is_single, actions);
            (kit_core::backend::Claim::First, own.or(from_bus.flatten()))
        };
        if claim == kit_core::backend::Claim::First
            && let Some(own) = own
        {
            launches::deliver(own);
        }
        claim
    }

    #[cfg(target_os = "linux")]
    fn did_not_start(&self, id: &str) -> Result<(), String> {
        bus::did_not_start(id)
    }

    #[cfg(target_os = "linux")]
    fn app_loaded(&self, is_loaded: bool) {
        bus::app_loaded(is_loaded);
    }

    fn app_failed(&self, error: &str, has_drawn: bool) {
        busy::app_failed(error, has_drawn);
    }

    fn closing_done(&self) {
        closing::done();
    }

    #[cfg(target_os = "linux")]
    fn apps(&self) -> &(dyn kit_core::apps::Deliver + Sync) {
        bus::is_traced();
        &bus::Apps
    }

    fn press_token(&self, answer: Box<dyn FnOnce(Option<String>) + Send>) {
        launches::ask_token(answer);
    }

    fn app_gone(&self, why: &str) {
        busy::app_gone(why);
    }

    fn pong(&self, seq: u64) {
        busy::pong(seq);
    }

    fn wait_ready(&self, timeout: Duration) -> Result<(), String> {
        let (m, c) = &START;
        let g = c.wait_timeout_while(m.lock().unwrap(), timeout, |s| matches!(s, Start::Waiting)).unwrap();
        match &*g.0 {
            Start::Ready => Ok(()),
            Start::Failed(e) => Err(e.clone()),
            Start::Waiting => Err("the window did not start".into()),
        }
    }

    fn submit(&self, batch: Batch) -> Result<(), String> {
        let h = HANDLE.get().ok_or("not running")?;
        // The batch is also kept where a frame waiting for rows can read it before it is
        // applied (rows.rs); it leaves that queue just before it is applied.
        rows::note_submit(&batch);
        // The input the app answered with this commit, for the drags' delay (drags.rs).
        let input = batch.input.map(|a| {
            drags::submitted(a);
            a.n
        });
        let seq = batch.seq;
        let b = Arc::new(batch);
        rows::submitted(b.clone());
        busy::batch_submitted();
        h.update_if(move |host, tx| {
            rows::applying(seq);
            let batch = Arc::try_unwrap(b).unwrap_or_else(|b| (*b).clone());
            let landing = Rc::new(host::Landing { input });
            let changed = host.apply_batch(batch, &landing, tx);
            if changed {
                // Before the frame that draws it: the material may move (material.rs).
                material::layout_may_change();
            }
            rows::applied(seq);
            present::applied(seq);
            rows::watch(host, seq);
            // The app answered: a busy window is drawn as usual again.
            changed | busy::answered(tx)
        });
        if shell::active() {
            shell::take_shares();
        }
        Ok(())
    }

    fn request(&self, req: Request) -> Result<Value, String> {
        Ok(match req {
            Request::Stats => {
                let s = *STATS.lock().unwrap();
                json!({"batches": s.batches, "ops": s.ops, "applyUs": s.apply_us, "views": s.views, "viewUs": s.view_us,
                    "built": s.built, "lastViewUs": s.last_view_us, "lastBuilt": s.last_built, "lastApplyUs": s.last_apply_us, "lastOps": s.last_ops,
                    "forgets": s.forgets, "forgotNodes": s.forgot_nodes, "forgetUs": s.forget_us, "maxForgetUs": s.max_forget_us,
                    "assistive": ASSISTIVE.load(std::sync::atomic::Ordering::Relaxed)})
            }
            Request::Rect { id } => {
                let r = live::shared().rects.get(&id).map(|l| l.get());
                // A node drawn in a popup of its own has its rect in the popup's points.
                #[cfg(feature = "overlay-surfaces")]
                let r = r.map(|r| crate::popups::rect_in_window(id, r));
                json!(r)
            }
            Request::Scroll { id } => json!(live::shared().scrolls.get(&id)),
            Request::Caret { id } => {
                let sh = live::shared();
                json!(sh.carets.get(&id).map(|&(start, end)| json!({"start": start, "end": end, "rect": sh.caret_rects.get(&id)})))
            }
            Request::Value { name } => json!(live::shared().values.get(&name)),
            Request::Language { tag, words } => {
                // Process-wide: every text system drops what it shaped in the old language
                // before its next layout. A tag the engine cannot read counts as none.
                rune::text::set_language(tag.as_deref());
                system_menus::set_words(words);
                Value::Null
            }
            Request::Appearance { dark } => {
                if let Some(h) = HANDLE.get() {
                    h.set_look(dark);
                }
                json!(true)
            }
            Request::Drags => drags::report(),
            Request::Window { open } => {
                if !closing::RUNS_WITHOUT_WINDOW.load(std::sync::atomic::Ordering::Relaxed) {
                    return Err("only an app that declares kit.runsWithoutWindow opens and closes its window".into());
                }
                let h = HANDLE.get().ok_or("not running")?;
                // The window a close was held for goes on, with what the app has put in it.
                if closing::answers_held_close(open) && open {
                    return Ok(json!(true));
                }
                // Behind the batches sent before it, on the drawing thread: the window's first
                // frame draws them. The renderer applies the request after this handler.
                let app = h.app.clone();
                let was_open = closing::WINDOW_OPEN.swap(open, std::sync::atomic::Ordering::Relaxed);
                if open {
                    first_content::window_made();
                } else {
                    busy::window_gone();
                }
                h.app.update_if(move |host, tx| {
                    if open && !was_open {
                        activation::opened(host);
                    }
                    if open {
                        // Its first content: what is applied already, else the next batch's.
                        launches::window_opened();
                        let has_content = !host.tree().nodes.is_empty();
                        launches::first_content(tx, has_content);
                        launches::show(&app);
                        // Held until it has content: what was applied before, if anything.
                        if first_content::applied(has_content, None, None, None, false) {
                            host.lay_out_held();
                        }
                    } else {
                        app.close()
                    }
                    false
                });
                json!(true)
            }
            Request::CutText { req, id, at } => {
                cut_text::ask(req, id, at);
                json!(true)
            }
            Request::Unfinished { summary } => json!(unfinished::set(summary)),
            Request::Quit { asks } => {
                let h = HANDLE.get().ok_or("not running")?;
                if asks { h.app.request_quit() } else { h.quit() }
                json!(true)
            }
            Request::CloseWindow => {
                let h = HANDLE.get().ok_or("not running")?;
                let app = h.app.clone();
                h.app.update_if(move |host, tx| {
                    if closing::WINDOW_OPEN.load(std::sync::atomic::Ordering::Relaxed)
                        && matches!(closing::close_requested(host, tx), rune::CloseResponse::Close)
                    {
                        app.close();
                    }
                    false
                });
                json!(true)
            }
            Request::ActivationToken { req } => {
                launches::give_token(req);
                json!(true)
            }
            Request::Rest { req } => {
                rest::ask(req)?;
                json!(true)
            }
            Request::Launch { launch } => {
                platform::set_launch(launch);
                json!(true)
            }
            Request::SystemMenus => json!(system_menus::enabled()),
            Request::SystemMenu { id, menu } => {
                system_menus::open(id, menu)?;
                json!(true)
            }
            Request::Marks => {
                let (now, wall) = (Instant::now(), now_ms());
                let m: serde_json::Map<String, Value> = rune::marks::marks()
                    .into_iter()
                    .map(|(n, at)| (n.to_string(), json!(wall - now.saturating_duration_since(at).as_secs_f64() * 1000.0)))
                    .collect();
                Value::Object(m)
            }
        })
    }

    fn quit(&self) {
        if let Some(h) = HANDLE.get() {
            h.quit()
        }
    }

    fn surface(&self, name: &str) -> Result<Arc<dyn kit_core::surface::SurfaceHost>, String> {
        Ok(surface::get(name))
    }

    fn drop_surface(&self, name: &str) {
        surface::remove(name)
    }

    fn post_ui(&self) -> Option<kit_core::surface::PostUi> {
        Some(Arc::new(|task: kit_core::surface::UiTask| {
            if let Some(h) = HANDLE.get() {
                let task = std::sync::Mutex::new(Some(task));
                h.update_if(move |_h: &mut Host, _tx: &mut Tx| {
                    if let Some(t) = task.lock().unwrap().take() {
                        t()
                    }
                    false
                });
            }
        }))
    }
}
