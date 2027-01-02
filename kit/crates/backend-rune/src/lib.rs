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

pub mod accent;
mod activation;
mod app_size;
mod arc;
mod at_once;
mod back_swipe;
mod autocorrect;
#[cfg(target_os = "linux")]
mod bus;
mod capture;
#[cfg(target_os = "linux")]
mod chooser_parent;
mod busy;
mod clip_box;
mod clipboard;
mod closing;
mod code_font;
#[cfg(target_os = "linux")]
mod command_token;
mod content_size;
mod corners;
mod cut_text;
mod display_scale;
mod drags;
mod draggable;
mod reorder;
mod drawers;
mod first_content;
mod first_rows;
mod front;
mod graphics_drivers;
mod group_focus;
mod group_press;
mod caret;
mod carried;
mod document;
mod host;
#[cfg(target_os = "linux")]
mod hung;
mod icons;
mod image;
mod inspect;
mod keys;
mod launches;
mod live;
mod material;
#[cfg(target_os = "linux")]
mod menu_address;
mod min_size;
mod motion;
mod motion_reduced;
mod moves;
mod own_drag;
mod multiline;
#[cfg(target_os = "linux")]
mod opaque;
mod overlay;
mod own_svg;
mod paint;
#[cfg(target_os = "linux")]
mod painter;
mod paragraph;
mod password;
mod picture;
#[cfg(target_os = "linux")]
mod ping;
mod place;
#[cfg(all(feature = "overlay-surfaces", target_os = "linux"))]
mod popup_exit;
#[cfg(feature = "overlay-surfaces")]
mod popups;
mod platform;
mod present;
mod quit;
mod pointer;
mod probe_log;
mod range;
mod scroll_bar;
mod scroll_fade;
mod edge_fade;
mod field_edits;
mod scroll_record;
pub mod surface;
mod surface_glide;
mod swipe;
mod system_menus;
mod resized;
#[cfg(test)]
mod renderer_faults;
#[cfg(test)]
mod renderer_limits;
#[cfg(test)]
mod wrap_style;
#[cfg(all(test, target_os = "linux"))]
mod renderer_signals;
mod restore;
mod rows;
mod scene;
mod script_fonts;
mod shape;
mod shell;
mod shortcut_key;
mod signals;
#[cfg(target_os = "linux")]
mod start;
mod template;
mod terminal;
mod terminal_glyphs;
pub use terminal::act as terminal_act;
pub use terminal::choose_engine as choose_terminal_engine;
pub use terminal::shown as terminal_shown;
mod unfinished;
mod view;
mod view_size;
mod window;
mod window_names;
#[cfg(target_os = "linux")]
mod window_pictures;
mod windows;
#[cfg(target_os = "linux")]
mod work_line;
mod zoom_view;

use std::rc::Rc;
use std::sync::{Arc, Condvar, Mutex, OnceLock};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use kit_core::backend::{Backend, EventSink, WindowSpec};
#[cfg(target_os = "linux")]
use kit_core::folder_choice;
use kit_core::protocol::{Batch, Event, QuitWord, Request};
use rune::{App, AppHandle, AppSpec, Tx};
use serde_json::{Value, json};

use host::{OWN_WINDOW, Slot};
use view::Host;

// ---------------------------------------------------------------------------------------------
// Shared between the threads

static SINK: Mutex<Option<EventSink>> = Mutex::new(None);
pub(crate) static HANDLE: OnceLock<Handle> = OnceLock::new();

/// Where work for the drawing thread goes. What is the program's is done in the app's own state, and
/// what is about an element in the state that draws it: a shell surface's, a further window's
/// (drawers.rs), or the app's own, which is its first window's (host.rs).
pub(crate) struct Handle {
    pub app: AppHandle<Host>,
}

impl Handle {
    /// What is the program's: `f` runs once, after the batches queued before it. When it returns
    /// true, all that is on the screen is drawn again.
    pub fn update_if(&self, f: impl FnOnce(&mut Host, &mut Tx) -> bool + Send + 'static) {
        self.app.update_if(move |h, tx| {
            let is_changed = f(h, tx);
            if is_changed {
                drawers::redraw_others(OWN_WINDOW);
            }
            // The app's own state draws nothing beside surfaces.
            is_changed && !shell::active()
        });
    }

    /// What is an element's: `f` runs in the state that draws the one `find` gives, or in the app's
    /// own when no other does.
    pub fn update_where(
        &self,
        find: impl FnOnce(&kit_core::tree::Tree) -> Option<kit_core::NodeId> + Send + 'static,
        f: impl FnOnce(&mut Host, &mut Tx) -> bool + Send + 'static,
    ) {
        self.app.update_if(move |h, tx| {
            let root = {
                let tree = h.tree();
                find(&tree).and_then(|id| tree.root_of(id))
            };
            match root.and_then(drawers::drawing) {
                Some(d) => {
                    d.update_if(f);
                    false
                }
                None => f(h, tx),
            }
        });
    }

    /// `f` gives the elements that changed: the windows, or the surfaces, that draw them are drawn
    /// again.
    pub fn redraw_changed(&self, f: impl FnOnce(&Host) -> Vec<kit_core::NodeId> + Send + 'static) {
        self.app.update_if(move |h, _tx| {
            let changed = f(h);
            let roots: std::collections::HashSet<_> = {
                let tree = h.tree();
                changed.into_iter().filter_map(|id| tree.root_of(id)).collect()
            };
            let is_own = roots.iter().any(|root| h.draws(*root));
            for d in roots.into_iter().filter_map(drawers::drawing) {
                d.update_if(|_, _| true);
            }
            is_own && !shell::active()
        });
    }

    /// What each state has of its own: `f` runs in every window's, or in every surface's.
    pub fn update_each(&self, f: impl Fn(&mut Host, &mut Tx) -> bool + Clone + Send + 'static) {
        self.app.update_if(move |h, tx| {
            for d in drawers::others() {
                d.update_if(f.clone());
            }
            !shell::active() && f(h, tx)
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
    clipboard::note(&e);
    probe_log::sent(&e);
    moves::sent(&e);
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

/// The fonts behind the code font, in order, for what it lacks (D492). They are named, not left to
/// the system's search, and are the system's own: the image has both, and on macOS the launcher
/// passes their files (packages/cli/node/fonts.mjs). The renderer's own default for monospace
/// (`ui-monospace`) is left out of the list: it would load every monospace family of the system too.
/// The list has them from the first code text on (code_font.rs).
const MONO_BEHIND: &str = "Noto Sans Mono, DejaVu Sans Mono";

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

/// What each of the app's windows is made of, as its start says it.
static SPEC: OnceLock<WindowSpec> = OnceLock::new();

/// One of the app's windows, not open yet: the app's own, or in an app of shell surfaces the state
/// alone that applies the batches, and each further one (windows.rs).
pub(crate) fn app_for(slot: Slot) -> App<Host> {
    let w = SPEC.get().expect("the app has started");
    let mut spec = AppSpec::<Host> { poll: Some(view::poll), on_key: Some(view::on_key), ..AppSpec::new(window::app_name(), (w.width, w.height), Host::default, view::view) };
    // The smallest the window may be made: always kit's (min_size.rs), never the renderer's own
    // default.
    spec.min_size = Some(min_size::current(slot));
    if let Some(families) = picture::FAMILIES.get() {
        spec.families = *families;
    }
    // Presence is opt-in (docs/backend.md, "Motion"): an element that does not ask for an
    // entrance or exit, ours or one the renderer builds for us, appears and leaves at once.
    // Scene elements are drawn by our own GPU code on the renderer's device (scene.rs); a frame
    // without one is the renderer's own pass.
    // A fallback font that is not cached (a script no loaded font covers) loads before the frame
    // that needs it is drawn: the first frame shows the text in it, never missing-glyph boxes
    // that a later frame corrects (D70; the renderer's patch, patches/rune; T356).
    let app = App::new(spec).presence_opt_in(true).fallback_fonts_before_drawing(true).effect_compositor(scene::Scenes::default());
    // A close that the person asks for is the app's to know (closing.rs).
    let app = app.on_close_request(closing::close_requested);
    // A window presents nothing until it has content (first_content.rs, T590), but under our checks'
    // variable for a window shown before its content.
    let app = if w.shell || w.test_shows_before_content { app } else { app.hold_first_present(None) };
    // And is asked for its first size once the desktop knows which window it is (window_names.rs).
    let app = app.hold_first_commit(window_names::holds());
    // The window's frame first: on Linux it may ask the compositor (shape.rs), which the
    // platform's frame hooks then need to know.
    let app = platform::apply(window::apply(app), w.platform, slot);
    let records_first_rows = first_rows::is_on();
    // Each drawn frame is sampled for the lists' empty slots and its time (rows.rs), and
    // recorded with the scrolling (scroll_record.rs).
    let app = app.on_frame_encoded(move |f: &rune::FrameEncoded| {
        rows::frame_encoded(slot, f);
        scroll_record::encoded(f);
        drags::frame_encoded(f);
        present::frame_ended(f);
        closing::frame_drawn();
        if records_first_rows {
            first_rows::encoded(slot, f);
        }
        if f.outcome() == rune::FrameOutcome::Drawn {
            #[cfg(feature = "overlay-surfaces")]
            popups::frame_drawn(slot, f);
        }
    });
    // What was told to the compositor for a window goes before it does (windows.rs). And overlays in
    // a surface of their own (popups.rs): their host hangs from the window, made on the thread that
    // holds the tree, and is told when the window closes.
    let app = app
        .on_window(move |window: &rune::WindowHandle| {
            windows::made(slot, window);
            #[cfg(feature = "overlay-surfaces")]
            {
                if !popups::enabled() {
                    popups::built_in_but_off();
                    return;
                }
                let window = window.clone();
                if let Some(d) = drawers::of_slot(slot) {
                    d.update_if(move |_h, _tx| {
                        popups::bind(slot, &window);
                        false
                    });
                }
            }
        })
        .on_window_released(move |_: &rune::WindowHandle| windows::released(slot));
    // Text that an input method makes, where no field of ours takes it (surface.rs).
    let app = app.on_ime(|h, ime, tx| terminal::composed(h, ime, tx) || surface::composed(h, ime, tx));
    // The display server's word on whether the window is the active one (activation.rs).
    app.on_activated(activation::activated).on_focus(activation::keyboard_now)
}

pub use graphics_drivers::keep_graphics_drivers;
pub use own_svg::draw_own_svg;

/// Keeps who the compositor is, for [`is_socket_peer`] of the desktop (T2884, `bus.rs`): for the
/// launcher, before the app's code runs. Nothing off Linux.
pub fn keep_compositor() {
    #[cfg(target_os = "linux")]
    bus::keep_compositor();
}

/// Whether the other end of the connected Unix socket `fd` is the program expected (T2884, `bus.rs`):
/// with `app`, the image's app of that id; without, the desktop. No off Linux.
pub fn is_socket_peer(fd: i32, app: Option<&str>) -> bool {
    #[cfg(target_os = "linux")]
    {
        use std::os::fd::{FromRawFd as _, OwnedFd};
        // A descriptor of our own: the number may be no open one, and is the caller's to close.
        // SAFETY: fcntl fails on a number that is none.
        let own = unsafe { libc::fcntl(fd, libc::F_DUPFD_CLOEXEC, 3) };
        // SAFETY: just made, and nothing else owns it.
        own >= 0 && bus::is_socket_peer(std::os::fd::AsFd::as_fd(&unsafe { OwnedFd::from_raw_fd(own) }), app)
    }
    #[cfg(not(target_os = "linux"))]
    {
        let _ = (fd, app);
        false
    }
}

fn run_loop(w: WindowSpec) {
    kit_core::surface::set_painter(kit_core::surface::Painter::NotYet);
    // First: a start that hangs is ended too.
    #[cfg(target_os = "linux")]
    if w.ends_when_hung {
        hung::start();
    }
    // For a program written in Rust, which has no launcher; the launcher has done it by now.
    keep_graphics_drivers();
    // This thread draws, in an app written in Rust too.
    #[cfg(target_os = "linux")]
    kit_core::turns::ask_for_short_turns();
    // Before the first runtime, which takes the platform's set of keys as it is made.
    if w.is_command_logo {
        rune_core::keys::set_command_is_logo(true);
    }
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
    window::app_is_called(leak(w.title.clone()));
    min_size::start(w.min_size, (w.width, w.height));
    // The fonts of the two roles (kit_core::backend::Fonts), registered before the window opens
    // so the first frame uses them. Monospace text is shaped with ligatures off by the renderer.
    let interface = register_fonts("interface", &w.fonts.interface);
    let code = register_fonts("code", &w.fonts.code);
    let (sans, mono) = AppSpec::<Host>::new("", (w.width, w.height), Host::default, view::view).families;
    let sans = interface.map(|f| leak(format!("{f}, {sans}, sans-serif"))).unwrap_or(sans);
    // What stands behind the code font is named later, when a program first draws code
    // (code_font.rs): the renderer reads every font that a list names.
    let mono = code.map(|f| {
        code_font::set(sans, leak(format!("{f}, {MONO_BEHIND}, monospace")));
        leak(format!("{f}, monospace"))
    }).unwrap_or(mono);
    let _ = picture::FAMILIES.set((sans, mono));
    script_fonts::set(&w.fonts.scripts);
    // Square selection highlights and the size of emoji, set before the first frame.
    paint::text_look();
    window::start(w.title_bar, w.shell);
    first_content::set_holds(!w.shell && !w.test_shows_before_content);
    first_content::set_opening_size((w.width, w.height));
    first_content::start(w.app_id.clone());
    window_names::start(w.app_id.as_deref(), !w.shell && !w.test_shows_before_content);
    closing::RUNS_WITHOUT_WINDOW.store(w.runs_without_window, std::sync::atomic::Ordering::Relaxed);
    let w = SPEC.get_or_init(|| w);
    // The app's last moment as its process ends (closing.rs, docs/app-structure.md): a close the
    // person asked for is noted for the reason, and the renderer waits for the app's answer to
    // `closing` before its fast exit. Its own timeout is a margin past ours, which closing.rs keeps.
    // Of the app's own state alone: it is there as long as the process.
    let app = app_for(OWN_WINDOW).on_quit_request(unfinished::quit_requested).on_quit_cleanup(closing::CLEANUP_WITHIN, closing::cleanup).args(rune_args(w));
    // An app of shell surfaces opens no window: its own state applies the batches and draws
    // nothing, and each surface has a state of its own (shell.rs).
    let app = if w.shell { app.windowless().on_displays(shell::displays_changed) } else { app };
    // An app that runs without a window keeps its process and its state when its window closes,
    // and gives back the window's drawing parts until it opens one again (closing.rs; T486). It
    // starts with none when asked (`kit-react start --windowless`).
    let app = match (w.runs_without_window, w.starts_windowless) {
        (true, true) => app.windowless().release_gpu_when_closed(),
        (true, false) => app.keep_running().release_gpu_when_closed(),
        // Its own window may close while others stay. A Mac would keep that one, hidden, and show it
        // again as it was: not held for its content, nor at its first size (first_content.rs).
        (false, _) if cfg!(target_os = "macos") => app.release_gpu_when_closed(),
        (false, _) => app,
    };
    #[cfg(feature = "overlay-surfaces")]
    let app = app.on_close(|_h: &mut Host, _tx| popups::parent_closed(OWN_WINDOW));
    let _ = HANDLE.set(Handle { app: app.handle() });
    // Kept for the life of the program.
    let _shortcut_key = w.is_command_logo.then(|| shortcut_key::follow(app.handle()));
    let _accent = accent::follow(accent::changed);
    // Before any launch is handed over (launches.rs).
    launches::ask_the_desktop(if shape::can_restore() { window_names::kept_session() } else { None });
    if !w.shell {
        let is_open = !(w.runs_without_window && w.starts_windowless);
        windows::start(app.handle(), is_open);
        if is_open {
            first_content::window_made(OWN_WINDOW);
        }
    }
    if let Some(path) = &w.inspect
        && let Err(e) = kit_core::inspect::serve(path, Arc::new(inspect::RuneInspector::new(path)))
    {
        eprintln!("kit: inspect socket {path}: {e}");
    }
    busy::start_watchdog();
    #[cfg(target_os = "linux")]
    ping::start();
    closing::catch_signals();
    launches::start_window(&app.handle());
    set_start(Start::Ready);
    // Does not return once the app has quit: the renderer ends the process itself (its fast exit),
    // after the app's last moment (closing.rs). It returns an error when the app could not start or
    // lost its display. `App::run` would end the process there with `exit`, whose handlers run
    // under the app's thread while it may still be starting: it then died by a fault (T1583;
    // shell.rs, `unavailable`).
    if let Err(why) = app.try_run() {
        eprintln!("{why}");
        // SAFETY: `_exit` takes any status and does not return; nothing is torn down under the
        // threads still running.
        unsafe { libc::_exit(1) }
    }
}

impl Backend for RuneBackend {
    fn expect_answer(&self) {
        busy::expect_answer();
    }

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
        // Before the app's first page, which may ask before the drawing thread runs.
        kit_core::surface::set_painter(kit_core::surface::Painter::NotYet);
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

    fn call_with_passwords(&self, call: kit_core::password_calls::PasswordCall, done: kit_core::password_calls::Done) {
        password::call(call, done);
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
        motion_reduced::connected();
        if let Some(h) = HANDLE.get().filter(|_| !shell::active()) {
            h.app.update_if(windows::connected);
        }
        unfinished::set(None, None);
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
            launches::deliver(own, None);
        }
        claim
    }

    #[cfg(target_os = "linux")]
    fn did_not_start(&self, id: &str) -> Result<(), String> {
        bus::did_not_start(id)
    }

    #[cfg(target_os = "linux")]
    fn app_loaded(&self, is_loaded: bool) {
        if is_loaded {
            ping::code_loaded();
        }
        bus::app_loaded(is_loaded);
    }

    fn app_failed(&self, error: &str, has_drawn: bool) {
        busy::app_failed(error, has_drawn);
    }

    fn closing_done(&self) {
        closing::done();
    }

    fn come_forward(&self, window: Option<String>, press: kit_core::show_requests::Press) {
        let Some(h) = HANDLE.get() else { return };
        let mut asked = Some((window, press));
        h.app.update_if(move |_, _| {
            if let Some((window, press)) = asked.take() {
                launches::come_forward(window, press);
            }
            false
        });
    }

    /// The dialog is asked over the window used last, which is the one with the keyboard while one of
    /// ours has it (activation.rs notes each); with no window, over none.
    /// The window is picked and asked for its handle on the drawing thread.
    #[cfg(target_os = "linux")]
    fn choose_folder(&self, asked: folder_choice::Asked, request: Arc<folder_choice::Request>, answer: Box<dyn FnOnce(folder_choice::Chosen) + Send>) {
        let Some(h) = HANDLE.get() else { return bus::chooser::start(asked, request, None, None, answer) };
        let mut call = Some((asked, request, answer));
        h.app.update_if(move |_, _| {
            if let Some((asked, request, answer)) = call.take() {
                let slot = windows::used_last().map(|(slot, _)| slot);
                let parent = slot.and_then(windows::native).and_then(|window| chooser_parent::export(&window));
                bus::chooser::start(asked, request, slot, parent, answer);
            }
            false
        });
    }

    #[cfg(target_os = "linux")]
    fn follow_folder_chooser(&self, on_value: Box<dyn Fn(bool) + Send>) -> Box<dyn FnOnce() + Send> {
        bus::chooser::follow(on_value)
    }

    #[cfg(target_os = "linux")]
    fn apps(&self) -> &(dyn kit_core::apps::Deliver + Sync) {
        bus::is_traced();
        &bus::Apps
    }

    fn press_token(&self, app: Option<&str>, is_sure: bool) -> kit_core::apps::PressAsk {
        launches::press_token(app, is_sure)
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
        let batch_number = busy::batch_submitted();
        h.app.update_if(move |host, tx| {
            rows::applying(seq);
            let batch = Arc::try_unwrap(b).unwrap_or_else(|b| (*b).clone());
            let landing = Rc::new(host::Landing { input, batch: batch_number });
            let held = rows::held(host, tx);
            let is_drawn_again = host.apply_batch(batch, &landing, tx);
            rows::settle(host, held);
            rows::applied(seq);
            present::applied(seq);
            rows::watch(host, seq);
            // The app answered: a busy window is drawn as usual again.
            let is_answer = busy::answered(tx);
            if is_answer {
                busy::redraw_others();
            }
            (is_drawn_again || is_answer) && !shell::active()
        });
        drawers::take_shares();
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
                json!(r.or_else(|| live::shared().windows.get(&id).map(|&[w, h]| [0.0, 0.0, w, h])))
            }
            Request::Zoom { id } => zoom_view::target(id),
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
                if !closing::runs_without_window() {
                    return Err("only an app that declares kit.runsWithoutWindow opens and closes its window".into());
                }
                // Behind the batches sent before it, on the drawing thread: the window's first
                // frame draws them. The renderer applies the request after this handler.
                HANDLE.get().ok_or("not running")?.app.update_if(move |h, tx| windows::ask_open(h, open, tx));
                json!(true)
            }
            Request::CutText { req, id, at } => {
                cut_text::ask(req, id, at);
                json!(true)
            }
            Request::Unfinished { summary, window } => json!(unfinished::set(summary, window)),
            Request::Quit { asks } => {
                let h = HANDLE.get().ok_or("not running")?;
                if !asks {
                    h.quit()
                } else if closing::runs_without_window() {
                    // Quit is not this app's end: its windows close, and it stays (closing.rs).
                    h.app.update_if(|_, _| {
                        windows::ask_close_all();
                        false
                    });
                } else {
                    h.app.request_quit()
                }
                json!(true)
            }
            Request::Launched { ask, answer } => {
                HANDLE.get().ok_or("not running")?.app.update_if(move |_, _| {
                    launches::answered(ask, answer);
                    false
                });
                json!(true)
            }
            Request::BringForward { root } => {
                HANDLE.get().ok_or("not running")?.app.update_if(move |_, _| {
                    launches::bring(root);
                    false
                });
                json!(true)
            }
            Request::CloseWindow { root } => {
                HANDLE.get().ok_or("not running")?.app.update_if(move |_, _| {
                    windows::ask_close(root);
                    false
                });
                json!(true)
            }
            Request::Copy { req, text, files } => {
                clipboard::copy(req, text, files)?;
                json!(true)
            }
            Request::ReadClipboard { req } => {
                clipboard::read(req)?;
                json!(true)
            }
            Request::WatchClipboard { on } => {
                clipboard::watch(on)?;
                json!(true)
            }
            Request::ActivationToken { req, can_open_nothing } => {
                launches::give_token(req, can_open_nothing);
                json!(true)
            }
            Request::QuitCopies { req, copies, within } => {
                let tell = move |(said, copy, answers)| emit(Event::QuitCopies { req, said, copy, answers });
                if !quit::ask(copies, std::time::Duration::from_millis(within), tell) {
                    tell((QuitWord::Done, None, None));
                }
                json!(true)
            }
            Request::HeldWindows { req } => {
                launches::tell_held(req);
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
