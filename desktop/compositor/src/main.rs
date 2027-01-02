//! Rouge's Wayland compositor, first stage (task T236): one output, the
//! windows of our apps, run as the session's compositor unit
//! (`rouge-compositor.service`, spec 34 section 3). See README.md.

// The build for people (without `test-hooks`) has no control socket, and much here is reached
// only through it. The linker leaves that out; the build with the feature, which every check
// lints, still says what nothing at all reaches.
#![cfg_attr(not(feature = "test-hooks"), allow(dead_code))]

mod accents;
mod accounts_line;
mod activation;
mod administrator;
mod alive;
mod app_menus;
mod app_scale;
mod apps;
mod awake;
mod away;
mod backend;
mod behind;
mod between;
mod check;
mod chord;
mod chosen;
mod closing;
mod clients;
#[cfg(feature = "test-hooks")]
mod control;
mod copied;
mod corners;
mod cost;
mod cursor;
mod damage;
mod decorations;
mod displays;
mod wish;
mod desktops;
mod devices;
mod dialogs;
mod disk;
mod dock;
mod dock_keys;
mod display_props;
mod drag;
mod dumping;
mod early;
mod edge;
mod edge_swipe;
mod ending;
mod engine;
mod engine_limits;
mod engine_line;
mod entering;
mod entries;
mod feed;
mod finished;
mod first_click;
mod foreign;
mod frames;
mod full_screen_bar;
mod game;
mod glide;
mod globals;
mod gpui;
mod greet;
mod guard;
mod grips;
mod grips_show;
mod held;
mod held_screens;
mod hiding;
mod idle;
mod kept;
mod kept_room;
mod keys;
mod launched;
mod launcher;
mod letters;
mod lines;
// The system helper's code of what a volume's position means: one for both (volume.rs).
#[path = "../../system/helper/src/loudness.rs"]
mod loudness;
mod menu_key;
mod menus;
mod minimize;
mod not_answering;
mod numbers;
mod pictures;
mod light;
mod layout;
mod leave;
mod leave_service;
mod login;
mod meet;
mod mode;
mod grabs;
mod dock_move;
mod painter;
mod parts;
mod placing;
mod pointer;
mod questions;
mod reader;
mod reader_kept;
mod reader_switch;
mod reader_words;
mod opening;
mod password;
mod pieces;
mod placed;
mod places;
mod pointer_hold;
mod quit_orders;
mod ready;
mod recognize;
mod record;
mod render;
mod replaced;
mod restore;
mod row;
mod sandbox;
mod scale;
mod pace;
mod own_line;
mod pasted;
mod personal_setup;
mod press_asked;
mod parent_asked;
mod paused;
mod schedule;
mod speed;
mod spring;
mod screens;
mod scroll;
mod session;
mod sessions;
mod blur;
// The picture reader's, which uses the rest of it.
#[allow(dead_code)]
#[path = "../../../os/picture-helper/src/calls.rs"]
mod calls;
mod card_times;
mod capture;
mod carried;
mod fill;
mod leaving;
mod lock;
mod lock_move;
mod lock_program;
mod align;
mod material;
mod shape;
mod shares;
mod sizes;
mod scanout;
#[cfg(feature = "scanout-check")]
mod scanout_check;
mod shell;
mod screen_size;
mod shortcut_key;
mod socket_file;
mod state;
mod swipe;
mod switcher;
mod switcher_row;
mod taken;
mod text_input;
mod theme_cursor;
mod typing;
mod test_hooks;
mod small_method;
mod to_dock;
mod toolkit;
mod top_edge;
mod touchpad;
mod translate;
mod uncovered;
mod unseen;
mod unused;
mod udev;
mod waiting;
mod way_back;
mod waiting_key;
mod spoken;
mod voice;
mod voice_machine;
mod volume;
mod wallpaper;
mod way;
mod word_list;

use std::{
    path::PathBuf,
    time::{Duration, Instant},
};

use smithay::{
    output::Mode,
    reexports::{
        calloop::{Dispatcher, EventLoop, Interest, Mode as LoopMode, PostAction, generic::Generic, ping},
        wayland_server::{Display, ListeningSocket},
    },
};
use tracing_subscriber::{EnvFilter, filter::filter_fn, layer::SubscriberExt, util::SubscriberInitExt};

use crate::{
    backend::{Backend, Headless, RendererChoice},
    state::Comp,
    test_hooks::Hook,
};

struct Args {
    headless: bool,
    size: (i32, i32),
    /// None: the default from the screen's density (`auto`).
    scale: Option<f64>,
    /// The panel's physical size in millimetres and kind, said on the
    /// command line (the headless output's; on the screen, instead of the
    /// connector's).
    physical: Option<(u32, u32)>,
    internal: bool,
    /// None: the exact way, unless the screen has a default size (screen_size.rs).
    way: Option<scale::Way>,
    renderer: RendererChoice,
    socket: Option<String>,
    test: test_hooks::Options,
    /// The command lines, and whether each reserves space.
    shell: Vec<(String, bool)>,
    /// None: the default folders of shell pieces; Some(empty): none.
    shell_folders: Option<Vec<PathBuf>>,
    device: Option<PathBuf>,
    /// Our cursor theme, whose pictures are recognized (recognize.rs).
    cursor_theme: Option<PathBuf>,
    /// Whether surfaces' materials are blurred (blur.rs); off, clients are
    /// told so and draw their opaque form.
    material: bool,
    wallpaper: wallpaper::Source,
    /// None: locked on a screen, open without one (lock.rs).
    start: Option<lock::Start>,
}

fn usage() -> ! {
    eprintln!(
        "usage: rouge-compositor [--scale F|auto] [--renderer auto|gles|pixman] [--socket NAME]\n\
         \x20                       [--shell CMD]... [--shell-reserving CMD]...\n\
         \x20                       [--no-shell-folders | --shell-folders DIR[:DIR...]]\n\
         \x20                       [--drm-device /dev/dri/cardN] [--cursor-theme DIR] [--material on|off]\n\
         \x20                       [--wallpaper gradient|none] [--start locked|open]\n\
         It takes the screen, through the seat logind gives the session\n\
         (XDG_SESSION_ID); behind another session it gets ready and waits for its turn.\n\
         Under systemd (NOTIFY_SOCKET), WAYLAND_DISPLAY (and on a screen XDG_SESSION_ID) is\n\
         put in the user manager's environment and READY=1 is sent once each shell process is in\n\
         (its first layer surface, or the painter's global; for one that reserves space,\n\
         a layer surface holding its exclusive zone), at most 2 s from the start.\n\
         Each --shell command is started as one of the shell's processes, on a\n\
         connection of its own; --shell-reserving, one that keeps space from windows.\n\
         --start: on a screen, locked is the default: it opens by the permission of the\n\
         session's first start alone (the file `permit` in $CREDENTIALS_DIRECTORY).\n\
         --cursor-theme: our cursor theme's folder; a client's cursor that is one of its\n\
         pictures is drawn as our cursor of that kind ({}=off: never).{}",
        recognize::SWITCH,
        test_hooks::USAGE
    );
    std::process::exit(2)
}

fn parse_args() -> Args {
    let mut a = Args {
        headless: false,
        size: (1280, 800),
        scale: None,
        physical: None,
        internal: false,
        way: None,
        // The renderer is our own choice from the device (spec 34, T237);
        // ROUGE_COMPOSITOR_RENDERER overrides it for tests, as --renderer does.
        renderer: match std::env::var("ROUGE_COMPOSITOR_RENDERER").as_deref() {
            Ok("gles") => RendererChoice::Gles,
            Ok("pixman") => RendererChoice::Pixman,
            _ => RendererChoice::Auto,
        },
        socket: None,
        test: Default::default(),
        shell: Vec::new(),
        shell_folders: None,
        device: None,
        cursor_theme: None,
        material: true,
        wallpaper: wallpaper::Source::Gradient,
        start: None,
    };
    let mut it = std::env::args().skip(1);
    while let Some(arg) = it.next() {
        let mut val = || it.next().unwrap_or_else(|| usage());
        match arg.as_str() {
            "--scale" => {
                a.scale = match val().as_str() {
                    "auto" => None,
                    // Finite, from a quarter to eight (scale.rs).
                    v => Some(v.parse::<f64>().ok().filter(|s| scale::to_120(*s).is_some()).unwrap_or_else(|| usage())),
                };
            }
            "--renderer" => {
                a.renderer = match val().as_str() {
                    "auto" => RendererChoice::Auto,
                    "gles" => RendererChoice::Gles,
                    "pixman" => RendererChoice::Pixman,
                    _ => usage(),
                }
            }
            "--socket" => a.socket = Some(val()),
            "--shell" => a.shell.push((val(), false)),
            "--shell-reserving" => a.shell.push((val(), true)),
            "--no-shell-folders" => a.shell_folders = Some(Vec::new()),
            "--shell-folders" => a.shell_folders = Some(val().split(':').filter(|d| !d.is_empty()).map(PathBuf::from).collect()),
            "--drm-device" => a.device = Some(val().into()),
            "--cursor-theme" => a.cursor_theme = Some(val().into()),
            "--material" => {
                a.material = match val().as_str() {
                    "on" => true,
                    "off" => false,
                    _ => usage(),
                }
            }
            "--wallpaper" => a.wallpaper = wallpaper::Source::parse(&val()).unwrap_or_else(|| usage()),
            "--start" => a.start = Some(lock::Start::parse(&val()).unwrap_or_else(|| usage())),
            other => {
                if !test_hooks::option(&mut a, other, &mut val) {
                    usage()
                }
            }
        }
    }
    a
}

/// How long the apps' requests are read in one turn of the loop: a frame has 16 ms, or 6.
const CLIENTS_TURN: Duration = Duration::from_millis(4);

/// The libraries' modules that handle keys (`log_to`).
const KEY_MODULES: [&str; 3] = ["smithay::input::keyboard", "smithay::wayland::seat::keyboard", "xkbcommon"];

/// The log, on stderr (lines.rs). What is in it is what `asked` says
/// (`ROUGE_COMPOSITOR_LOG`), or our own lines and the libraries' warnings where
/// that is not set or cannot be read. But the modules that handle keys write
/// nothing below a warning, whatever it says: that is a filter of its own, and a
/// line has to pass both. As one more directive in the first it would not hold,
/// since the narrowest directive wins there.
fn log_to(asked: Option<&str>) -> impl tracing::Subscriber + Send + Sync + use<> {
    let asked = asked.and_then(|a| EnvFilter::try_new(a).ok()).unwrap_or_else(|| EnvFilter::new("warn,rouge_compositor=info"));
    let keys = filter_fn(|line| {
        let is_in = |module: &&str| line.target().strip_prefix(*module).is_some_and(|rest| rest.is_empty() || rest.starts_with("::"));
        *line.level() <= tracing::Level::WARN || !KEY_MODULES.iter().any(is_in)
    });
    tracing_subscriber::registry().with(asked).with(keys).with(tracing_subscriber::fmt::layer().with_writer(|| lines::Lines).with_ansi(false))
}

fn main() {
    let start = Instant::now();
    // Before any thread exists: the notify socket is ours alone, and the
    // seat comes from logind only (there is no seatd; spec 34, T140).
    let notify = session::take_notify_socket();
    let credentials = session::take_credentials();
    if std::env::var_os("LIBSEAT_BACKEND").is_none() {
        // SAFETY: still single-threaded.
        unsafe { std::env::set_var("LIBSEAT_BACKEND", "logind") };
    }
    log_to(std::env::var("ROUGE_COMPOSITOR_LOG").ok().as_deref()).init();
    let args = parse_args();
    // Headless there is no password but the check's, which reads this process
    // under /proc: it asks for this by itself.
    if !args.headless || test_hooks::var_os(Hook::Shut).is_some() {
        shut_memory();
    }
    if let Err(Failure { code, msg }) = run(args, start, notify, credentials) {
        tracing::error!("{msg}");
        std::process::exit(code);
    }
}

/// From now on no other program of the person can read this process's memory, or
/// stop it to look (ptrace), and it leaves no core dump. A password is typed into
/// it, and is on its way there in libraries that zero nothing (password.rs).
fn shut_memory() {
    // SAFETY: sets a number of this process.
    if unsafe { libc::prctl(libc::PR_SET_DUMPABLE, 0, 0, 0, 0) } != 0 {
        tracing::warn!("this process's memory stays open to the person's programs: {}", std::io::Error::last_os_error());
    }
}

/// The exit status when the seat cannot be taken at start (logind refused,
/// or the session is gone): sysexits' EX_UNAVAILABLE, so that the journal
/// says why without reading the message. Any other failure exits 1.
pub const EXIT_NO_SEAT: i32 = 69;

pub struct Failure {
    pub code: i32,
    pub msg: String,
}

impl From<String> for Failure {
    fn from(msg: String) -> Self {
        Failure { code: 1, msg }
    }
}

impl From<&str> for Failure {
    fn from(msg: &str) -> Self {
        Failure { code: 1, msg: msg.to_string() }
    }
}

fn run(args: Args, start: Instant, notify: Option<String>, credentials: Option<PathBuf>) -> Result<(), Failure> {
    let runtime = std::env::var_os("XDG_RUNTIME_DIR").map(PathBuf::from).ok_or("XDG_RUNTIME_DIR is not set")?;
    // A refusal first, before anything that can take time or block (the
    // renderer's start, the seat, the socket): a control path outside
    // XDG_RUNTIME_DIR is refused at once (README, "Security notes"; the
    // check's bad_options holds this order). `control::listen` checks it
    // again where it binds.
    args.test.check_control_path(&runtime)?;
    // Before the first thread: it changes the environment for a moment.
    let password = password::Password::start();
    // Both before the first thread too, so that every other one starts without them; and each by
    // itself, since a kernel that refuses the one may take the other.
    match session::ask_for_short_turns() {
        Ok(()) => tracing::info!("the thread that draws asks for short turns"),
        Err(e) => tracing::info!("the kernel takes no request for a thread's turns: {e}"),
    }
    // The whole speed is asked for only where this is taken (speed.rs).
    let is_speed_taken = match session::ask_for_speed(session::SPEED_MIN) {
        Ok(()) => {
            tracing::info!("the thread that draws asks for a fast core while it runs");
            true
        }
        Err(e) => {
            tracing::info!("the kernel takes no request for a core's speed: {e}");
            false
        }
    };
    // Before anything opens a descriptor that stays.
    let descriptors = clients::raise().map_err(|e| format!("the limit on open descriptors: {e}"))?;
    let mut event_loop: EventLoop<'static, Comp> = EventLoop::try_new().map_err(|e| e.to_string())?;
    let handle = event_loop.handle();
    session::on_signals(&handle, !args.headless, |state: &mut Comp, sig| {
        if sig == libc::SIGHUP {
            // In a session only: its end sends SIGTERM too, which is what
            // ends us, and with exit 0. Without a session (a check run from
            // a terminal), a terminal that goes still ends us.
            tracing::info!("signal {sig} (hangup): dropped");
            return;
        }
        tracing::info!("signal {sig}: leaving");
        state.loop_signal.stop();
    })
    .map_err(|e| format!("signals: {e}"))?;

    // Read once: whose screen this is. A session of class greeter is no person's: it is the sign-in
    // screen, or, as that never opens, the setup of a new computer (`--start open`), which runs the
    // one program that `--shell` names and is an open session in all else.
    let is_nobodys = std::env::var_os("XDG_SESSION_CLASS").is_some_and(|c| c == "greeter");
    let is_setup = is_nobodys && args.start == Some(lock::Start::Open);
    let is_greeter = is_nobodys && !is_setup;
    // The early start's picture, by a thread of its own while the card is opened (early.rs). After the
    // signals: they are kept from every thread that starts from here on.
    let picture = test_hooks::var_os(Hook::EarlyPicture).map(PathBuf::from).or_else(|| (!args.headless).then(|| early::FILE.into()));
    let picture = picture.filter(|_| is_nobodys).map(early::read);

    // The screen first (its mode is the output's), or a headless output.
    let (backend_open, mode, name, panel, screen, session) = if args.headless {
        // A headless screen of another rate (the blur's trial).
        let hz: i32 = test_hooks::parsed(Hook::Refresh).filter(|r| (1..=1000).contains(r)).unwrap_or(60);
        let mode = Mode { size: args.size.into(), refresh: hz * 1000 };
        let panel = scale::Panel { px: args.size, mm: args.physical, internal: args.internal };
        // (The check's monitor: its maker, model and serial number.)
        let said = test_hooks::var(Hook::Monitor).unwrap_or_default();
        let mut said = said.split(',').map(str::to_string);
        let mut next = || said.next().unwrap_or_default();
        let screen = places::Screen { maker: next(), model: next(), serial: next(), ..Default::default() };
        (None, mode, "HEADLESS-1".to_string(), panel, screen, None)
    } else {
        // The session first: a compositor without one has nothing to draw for.
        let id = session::logind_session_id().ok_or(Failure {
            code: EXIT_NO_SEAT,
            msg: "no logind session: XDG_SESSION_ID is not set and the user has no display session".into(),
        })?;
        session::on_session_gone(&handle, id.clone(), |state: &mut Comp, id| {
            tracing::info!("logind session {id} is gone: leaving");
            state.loop_signal.stop();
        })
        .map_err(|e| Failure { code: EXIT_NO_SEAT, msg: format!("logind session {id}: {e}") })?;
        let Some(open) = udev::open(args.renderer, args.device.as_deref())? else {
            tracing::info!("ordered to end while waiting for a graphics card: leaving");
            return Ok(());
        };
        let (mode, name, screen) = (open.main.mode(), open.main.connector_name.clone(), open.main.screen.clone());
        let mut panel = open.main.panel;
        if args.physical.is_some() {
            panel.mm = args.physical;
            panel.internal = args.internal;
        }
        (Some(open), mode, name, panel, screen, Some(id))
    };
    // The scale: as asked, or the default from the panel's density.
    let (default, why) = scale::default_for(&panel);
    let mut start_scale = scale::to_120(args.scale.unwrap_or(default)).map_or(1.0, |s| s as f64 / 120.0);
    // A scale that makes the output too large in points is refused, as
    // set_scale refuses it (the renderer's limit is checked once it is
    // known, below).
    if let Some(why) = scale::logical_refused((mode.size.w, mode.size.h), start_scale, scale::LOGICAL_MAX_SIDE) {
        tracing::warn!("{why}: 1 instead");
        start_scale = 1.0;
    }
    tracing::info!("the default scale: {why}; {}", match args.scale {
        Some(s) => format!("{s} asked"),
        None => "taken".into(),
    });
    let screen = places::Screen { connector: name.clone(), ..screen };
    // What the monitor says of itself is told to apps with several screens (`udev::SCREENS`).
    let named = if backend_open.as_ref().is_some_and(udev::UdevOpen::is_every_screen) { screen.clone() } else { Default::default() };
    let output = backend::new_output(name, panel, mode, start_scale, (default, why.clone()), &named, &screen);
    let early = picture.and_then(|p| p.picture(mode.size));
    let backend = match backend_open {
        Some(open) => Backend::Udev(open.start(&output, &handle, early.as_ref())?),
        None => Backend::Headless(Headless::new(args.renderer, mode.size, &output)?),
    };

    let mut display: Display<Comp> = Display::new().map_err(|e| e.to_string())?;
    // One client's long read does not take more than the turn of them all (T2520).
    display.backend().turn_lasts(CLIENTS_TURN);
    let dh = display.handle();
    // A compositor killed before it could clean up leaves wayland-N and its
    // lock behind. The name is taken back when nobody holds the lock (the
    // socket library takes the lock first, then replaces the socket).
    if let Some(dir) = std::env::var_os("XDG_RUNTIME_DIR") {
        let names: Vec<String> = match &args.socket {
            Some(n) => vec![n.clone()],
            None => (1..33).map(|i| format!("wayland-{i}")).collect(),
        };
        for n in names {
            let lock = std::path::Path::new(&dir).join(format!("{n}.lock"));
            if lock.exists() {
                tracing::info!("found {n} and its lock from an earlier compositor; the name is taken back if no one holds the lock");
                break;
            }
        }
    }
    let (socket_name, listener) = if is_greeter {
        // The sign-in screen serves the program that draws it, which has a connection from its
        // start, and nobody else. So there is no socket: this is a name for toolkits that look for one.
        (args.socket.clone().unwrap_or_else(|| "wayland-1".into()), None)
    } else {
        let socket = match &args.socket {
            Some(n) => ListeningSocket::bind(n),
            None => ListeningSocket::bind_auto("wayland", 1..33),
        }
        .map_err(|e| format!("Wayland socket: {e}"))?;
        let name = socket.socket_name().ok_or("Wayland socket: it has no name")?.to_string_lossy().into_owned();
        let listener = clients::listen(&handle, socket, None).map_err(|e| format!("Wayland socket: {e}"))?;
        (name, Some(listener))
    };
    // Kept here too: while we leave, it alone is served (shell.rs, `stop_all`).
    let clients = Dispatcher::new(Generic::new(display, Interest::READ, LoopMode::Level), |_, display, state: &mut Comp| {
        // Each app has its turn (T109; crates/wayland-backend): one is read, then the next. What is
        // left after `CLIENTS_TURN` waits until input, drawing and all else had theirs.
        let until = Instant::now() + CLIENTS_TURN;
        loop {
            // SAFETY: the display is not dropped while the loop runs.
            match unsafe { display.get_mut().dispatch_clients(state) } {
                Ok(0) => break,
                Ok(_) if Instant::now() < until => {}
                Ok(_) => break,
                Err(e) => {
                    tracing::warn!("dispatching clients: {e}");
                    break;
                }
            }
        }
        state.look_at_all();
        state.weigh();
        // After these: what one that they ended was holding goes in this turn too.
        state.clients_left();
        Ok::<_, std::io::Error>(PostAction::Continue)
    });
    handle.register_dispatcher(clients.clone()).map_err(|e| e.to_string())?;

    // Its file goes with this guard, on every way out of `run`.
    let (control_path, _control_file) = args.test.control_socket(&runtime, &socket_name, &handle)?;

    let mut state = Comp::new(dh, handle, event_loop.get_signal(), socket_name.clone(), output, backend, control_path.clone(), start)?;
    layout::begins(&mut state);
    state.speed.is_taken = is_speed_taken;
    // (Behind another session no commit has shown it.)
    state.early = early.filter(|_| state.is_in_front());
    state.peers = clients::Peers::new(descriptors);
    // The shrink way's bound: the renderer's own limit too. The way asked
    // goes through the same check as set_scale; what is kept is what is in
    // effect.
    state.max_texture = state.backend.max_texture();
    state.backend.round_program();
    state.material_global.set_drawn(args.material);
    state.scale_switch = Some(runtime.join("rouge-gtk-style"));
    state.wallpaper = wallpaper::Wallpaper::new(args.wallpaper);
    // The materials' fills follow it (fill.rs).
    state.set_tint(state.wallpaper.color);
    if let Some(why) = state.logical_refusal(state.main_screen(), state.scale(state.main_screen())) {
        tracing::warn!("{why}: 1 instead");
        let _ = state.set_scale(state.main_screen(), 1.0, None);
    }
    state.start_way(state.main_screen(), args.way.unwrap_or_default());
    // The exact size kept from the last time, or the screen's default one (screen_size.rs); what is
    // asked at the start is what is used.
    let asked = screen_size::Asked { is_scale: args.scale.is_some(), way: args.way, is_greeter };
    screen_size::start(&mut state, test_hooks::var_os(Hook::ShortcutKeyFolder), asked);
    state.pictures = recognize::Pictures::start(args.cursor_theme.as_deref());
    state.cursor_theme = theme_cursor::Theme::new(args.cursor_theme.clone());
    // The shell's pieces: the folders' first (in their order), then --shell.
    state.shell = match &args.shell_folders {
        None => pieces::read(&pieces::DEFAULT_FOLDERS.map(PathBuf::from), true),
        Some(dirs) => pieces::read(dirs, false),
    };
    if !state.shell.iter().any(|p| p.lock) {
        tracing::info!("no piece of the shell draws the locked screen: the cover is what is seen");
    }
    state.shell.extend(args.shell.iter().cloned().map(|(cmd, reserves)| shell::ShellProc::new(cmd, reserves)));
    if is_greeter {
        state.shell.retain(|p| p.lock);
    }
    // Windows fade in where somebody looks, and where the check asks for it (entering.rs).
    state.entering.is_on = !args.headless || test_hooks::is_one(Hook::Entering);
    // Test input for the check: headless only, never on the screen, but in the build that only the check
    // of the screen's plane makes, on its virtual card (test/scanout-check.py).
    state.test_input = (args.headless || cfg!(feature = "scanout-check")) && test_hooks::is_one(Hook::Input);
    if state.test_input {
        state.test_fault = test_hooks::var(Hook::Fault);
        state.held.no_wake = test_hooks::is_one(Hook::HeldNoWake);
        state.layouts.refuse = test_hooks::var_os(Hook::KeyboardRefuse).map(Into::into);
        if let Some(ms) = test_hooks::parsed(Hook::PingMs) {
            state.ping_delay = std::time::Duration::from_millis(ms);
        }
        // How long an app may be opening before it takes long (apps.rs, LATE), shorter for the check.
        if let Some(ms) = test_hooks::parsed(Hook::LateMs) {
            state.apps.late = std::time::Duration::from_millis(ms);
        }
        if let Some(ms) = test_hooks::parsed(Hook::ToolkitMs) {
            state.toolkits.slow = std::time::Duration::from_millis(ms);
        }
        if let Some(ms) = test_hooks::parsed(Hook::GpuiMs) {
            state.toolkits.slow_gpui = std::time::Duration::from_millis(ms);
        }
        if let Some(ms) = test_hooks::parsed(Hook::AskMs) {
            state.painter.ask_timeout = std::time::Duration::from_millis(ms);
        }
        // The painter's store, smaller, so that a piece finds no room in it.
        if let Some(n) = test_hooks::parsed(Hook::StoreBytes) {
            state.painter.store_max = n;
        }
        // The bound on a held system key's repeat (keys.rs, REPEAT_LIMIT), shorter for the check.
        if let Some(ms) = test_hooks::parsed(Hook::RepeatLimitMs) {
            state.repeat_limit = std::time::Duration::from_millis(ms);
        }
        // How long a piece may leave its feed unread (feed.rs, TAKEN_WITHIN), shorter for the check.
        if let Some(ms) = test_hooks::parsed(Hook::TakenMs) {
            state.feed.taken_within = Some(std::time::Duration::from_millis(ms));
        }
        // The longest the person's hour may be (awake.rs, MOST_HELD), shorter for the check.
        if let Some(ms) = test_hooks::parsed(Hook::HoldMs) {
            state.awake.most_held = std::time::Duration::from_millis(ms);
        }
        // How long the launcher's key waits for a panel (launcher.rs, PATIENCE), shorter for the check.
        if let Some(ms) = test_hooks::parsed(Hook::LauncherMs) {
            state.launcher.patience = std::time::Duration::from_millis(ms);
            state.launcher.given_up = std::time::Duration::from_millis(5 * ms);
        }
        // How long a first click's release waits (first_click.rs, WAIT), longer for the check.
        if let Some(ms) = test_hooks::parsed(Hook::FirstClickMs) {
            state.first_click.wait = std::time::Duration::from_millis(ms);
        }
        // How long the bar has to open its menu at the key (menu_key.rs, PATIENCE), longer for the check.
        if let Some(ms) = test_hooks::parsed(Hook::MenuKeyMs) {
            state.menu_key.patience = Some(std::time::Duration::from_millis(ms));
        }
        // How long the program that draws the locked screen has to start (lock_program.rs, STARTS), shorter for the check.
        if let Some(ms) = test_hooks::parsed(Hook::LockStartsMs) {
            state.lock_program.starts = std::time::Duration::from_millis(ms);
        }
        // How long an app's window is waited for (opening.rs, OPENING), shorter for the check.
        if let Some(ms) = test_hooks::parsed(Hook::OpeningMs) {
            state.opening.life = std::time::Duration::from_millis(ms);
            state.launcher.picture = std::time::Duration::from_millis(ms / 5);
        }
        // The time between two writes of the windows' places (sessions.rs, EVERY), shorter for the check.
        if let Some(ms) = test_hooks::parsed(Hook::PlacesMs) {
            state.sessions.every = std::time::Duration::from_millis(ms);
        }
        // How long a press counts for an activation token (activation.rs, PRESS_LIFE), shorter for the check.
        if let Some(ms) = test_hooks::parsed(Hook::PressMs) {
            state.activation.life = std::time::Duration::from_millis(ms);
        }
        // How long an answer of the password's check is waited for (check.rs and greet.rs), shorter for the check.
        if let Some(ms) = test_hooks::parsed(Hook::CheckMs) {
            state.check.test_limit = Some(std::time::Duration::from_millis(ms));
        }
        // How long after a press what is copied is given (pasted.rs, PASTE_LIFE), shorter for the check.
        if let Some(ms) = test_hooks::parsed(Hook::PasteMs) {
            state.clipboard.life = std::time::Duration::from_millis(ms);
        }
        // How long a key is held before the row of apps is there (switcher_row.rs, AFTER), longer for the check.
        if let Some(ms) = test_hooks::parsed(Hook::SwitcherMs) {
            state.switcher_row.after = Some(std::time::Duration::from_millis(ms));
        }
    }
    // Locked from here on, or open: before any client is let in, and before the
    // first frame. Behind another session, its turn settles it (udev.rs).
    let start_as = args.start.unwrap_or(if args.headless { lock::Start::Open } else { lock::Start::Locked });
    let permit = credentials.as_deref().and_then(lock::permit_in);
    // Whether the person has just signed in, by the permission. (The lock also knows it of the
    // account service's word, and is who is asked: restore.rs.)
    let is_sign_in = permit.is_some_and(|p| p.is_good(lock::since_boot()));
    let permit = permit.filter(|_| start_as == lock::Start::Locked);
    tracing::info!("the lock: starts {}", match (start_as, permit) {
        (lock::Start::Open, _) => "open, and locks by an order alone",
        (lock::Start::Locked, Some(_)) => "locked, with a permission to open once",
        (lock::Start::Locked, None) => "locked",
    });
    state.lock = lock::Lock::new(start_as, permit);
    state.lock.is_sign_in = is_sign_in;
    // How long what is typed is kept (lock.rs, TYPED_LIFE), shorter for the check.
    if state.test_input
        && let Some(ms) = test_hooks::parsed(Hook::TypedMs)
    {
        state.lock.typed_life = std::time::Duration::from_millis(ms);
    }
    state.lock.is_greeter = is_greeter;
    state.typing.accents = password.sequences().map(|s| accents::Accents::new(&s)).unwrap_or_default();
    state.password = password;
    state.between_start();
    // Headless there is nobody to ask, but for the check's own stand-in; and nobody in the setup, which
    // no password could open again: so it is not locked.
    let service = match args.headless {
        _ if is_setup => None,
        false if state.lock.is_greeter => Some(greet::SOCKET.into()),
        false => Some(check::SOCKET.into()),
        true => test_hooks::var_os(Hook::Check).filter(|_| state.test_input).map(PathBuf::from),
    };
    // Where a press of the screen reader's keys is said for keeping (reader_kept.rs). The hook is the check's.
    let keeper = match () {
        () if is_greeter => service.clone().map(|socket| (socket, false)),
        () => {
            let real = if is_setup { reader_kept::SETUP } else { reader_kept::SESSION };
            let socket = if args.headless { test_hooks::var_os(Hook::ReaderKeeper).map(PathBuf::from) } else { Some(real.into()) };
            socket.map(|socket| (socket, !is_setup))
        }
    };
    state.reader_kept.says_to(keeper);
    match service {
        Some(socket) if state.lock.is_greeter => state.greet_start(socket),
        Some(socket) => state.check_start(socket),
        None => {}
    }
    let leaves = if args.headless { test_hooks::var_os(Hook::Leave).map(PathBuf::from) } else { Some(leave_service::SOCKET.into()) };
    if let Some(socket) = leaves.filter(|_| state.lock.is_greeter)
        && let Err(e) = state.accounts_start(leave_service::LEAVE, socket)
    {
        tracing::warn!("the sign-in screen cannot restart the computer or shut it down: {e}");
    }
    state.lock_field();
    // (For the check, a locked session that starts behind another has not been in front: it
    // comes there by `test_lock`.)
    let is_behind = start_as == lock::Start::Locked && test_hooks::var_os(Hook::Behind).is_some();
    if state.is_in_front() && !is_behind {
        state.lock_on(lock::Event::Front, "the session is in front");
    }
    // What the last session left: in the folder that whoever starts us names, or, in
    // a session, in our own (record.rs).
    let mut slow = record::Slow::default();
    if state.test_input {
        // How fast the time of what comes back runs (restore.rs), how long the disk
        // takes, Shift, and a start behind another session, for the check.
        let of = |hook| test_hooks::parsed::<u32>(hook).filter(|n| *n > 0);
        state.restore.speed = of(Hook::RestoreSpeed);
        let ms = |hook| std::time::Duration::from_millis(of(hook).unwrap_or(0).into());
        slow = record::Slow {
            read: ms(Hook::RecordMs),
            guard: ms(Hook::GuardMs),
            write: ms(Hook::RecordWriteMs),
        };
        state.restore.test_shift = of(Hook::Shift).is_some();
        state.restore.test_behind = of(Hook::Behind).is_some();
        // The longest between two signs of life (alive.rs).
        state.alive.test_every = of(Hook::AliveMs).map(|ms| std::time::Duration::from_millis(ms.into()));
    }
    let folder = record::folder(|name| std::env::var_os(name), notify.is_some());
    let (tells, told) = ping::make_ping().map_err(|e| format!("the record's ping: {e}"))?;
    state.handle.insert_source(told, |_, _, state| state.record_told()).map_err(|e| format!("the record's ping: {e}"))?;
    let date = restore::date();
    let record = folder.and_then(|dir| record::start(dir, date, slow, move || tells.ping()));
    state.sessions.start(screen, record.is_some());
    state.restore.start(record, date);
    // Who says that the session ends. (Without them our own order to stop is the word.)
    let is_session = notify.is_some();
    // What the desktop's settings are told of the screens (displays.rs): in a session, and for the
    // check. One in a window would take the place of the session's own.
    if (is_session || state.test_input)
        && let Err(e) = state.publish_displays(&runtime)
    {
        tracing::warn!("Settings is not told of the screens: {e}");
    }
    state.manager = session::Manager::new(notify);
    // The screen reader's keys: none at the sign-in screen. In the two setups it is the reader that the
    // keys start there (reader_switch.rs); the stick's has no service manager to be known by.
    let is_stick = is_setup && std::env::var_os("ROUGE_SETUP").is_some_and(|v| v == "stick");
    if !is_greeter && let Err(e) = reader::start(&state.handle, &mut state.reader, is_stick) {
        tracing::warn!("no screen reader gets keys: {e}");
    }
    let _ending_file = is_session.then(|| {
        match login::start(&state.handle, test_hooks::var_os(Hook::WokeByFile)) {
            Ok(login) => {
                // (A session of this class is one that the login service does not lock.)
                if !is_nobodys {
                    state.lock.tells(login.clone());
                }
                state.away_start(login, test_hooks::var_os(Hook::IdleAfterFile));
            }
            Err(e) => tracing::warn!("the login service is not asked when the machine stops, nor told that nobody is there: {e}"),
        }
        // The person's or the computer's keyboard layout (layout.rs); without them the seat's own
        // keymap holds.
        if let Err(e) = layout::start(&mut state, test_hooks::var_os(Hook::KeyboardFolder)) {
            tracing::warn!("the computer's keyboard layout is not followed: {e}");
        }
        if is_greeter {
            return None; // it has nothing to keep
        }
        ending::listen(&runtime, &state.handle).map_err(|e| tracing::warn!("no socket for the session's end: {e}")).ok()
    });
    // The key the person has chosen for shortcuts (shortcut_key.rs).
    let wait = std::time::Duration::from_millis(test_hooks::parsed(Hook::ShortcutKeyMs).unwrap_or(0));
    // An account with no choice yet is given one by its keyboards: in a person's session on a
    // screen, and where the check lists some.
    let is_screen = matches!(state.backend, Backend::Udev(_)) && !is_nobodys;
    let devices = test_hooks::var_os(Hook::InputDevices).map(PathBuf::from).or_else(|| is_screen.then(|| PathBuf::from("/sys/class/input")));
    if let Err(e) = shortcut_key::start(&mut state, test_hooks::var_os(Hook::ShortcutKeyFolder), wait, devices) {
        tracing::warn!("the key for shortcuts is not followed: {e}");
    }
    // The screen reader's two keys (reader_switch.rs). The kept choice is a person's alone.
    if is_nobodys {
        if is_setup {
            state.voice.is_setup();
        }
        reader_switch::start_for_nobody(&mut state, is_setup, is_stick);
        // (After the keys are ours: the voice starts for nobody's screen alone. Before the first picture,
        // and nothing waits for it.)
        if !is_setup && reader_kept::was_on() {
            state.reader_switch.remembers();
            state.voice_reader_remembered();
        }
    } else if let Err(e) = reader_switch::start(&mut state, test_hooks::var_os(Hook::ShortcutKeyFolder)) {
        tracing::warn!("whether the screen reader is on is not kept: {e}");
    }
    // Which apps of other makers are told Control where Command is held (translate.rs).
    if let Err(e) = translate::start(&mut state) {
        tracing::warn!("no app of another maker is given Command: {e}");
    }
    // The picture the person has chosen (chosen.rs). The sign-in screen is nobody's.
    if args.wallpaper == wallpaper::Source::Gradient
        && !state.lock.is_greeter
        && let Err(e) = chosen::start(&mut state, test_hooks::var_os(Hook::ShortcutKeyFolder), wait)
    {
        tracing::warn!("the wallpaper's choice is not followed: {e}");
    }
    // Light or dark, for the bar of a window whose app is not known to be either yet (top_edge.rs).
    if !state.lock.is_greeter
        && let Err(e) = top_edge::start(&mut state, test_hooks::var_os(Hook::ShortcutKeyFolder), wait)
    {
        tracing::warn!("the choice of light or dark is not followed: {e}");
    }
    // Which of the person's apps are paused as memory runs out (paused.rs).
    let guard = test_hooks::var_os(Hook::Memory).filter(|_| state.test_input).map(PathBuf::from);
    if let Some(guard) = guard.or_else(|| (is_session && !is_nobodys).then(|| paused::SOCKET.into())) {
        paused::start(&mut state, guard);
    }
    if let Some(ms) = test_hooks::parsed(Hook::MemoryLookMs).filter(|_| state.test_input) {
        state.paused.look = std::time::Duration::from_millis(ms);
    }
    // What the screen does when nobody uses it, by the person's choice (unused.rs).
    let second = test_hooks::parsed(Hook::ScreenSecondMs).filter(|_| state.test_input).map(std::time::Duration::from_millis);
    if let Err(e) = unused::start(&mut state, test_hooks::var_os(Hook::ShortcutKeyFolder), wait, second) {
        tracing::warn!("the screen's choice is not followed: {e}");
    }
    let center = state.output_rect(state.main_screen()).size.to_f64().downscale(2.0).to_point();
    let pointer = state.seat.get_pointer().unwrap();
    // The check may start the pointer off the output, where nothing of it
    // is drawn or asked (the painter's checks count the pieces shown).
    let off = state.test_input && test_hooks::var(Hook::Pointer).as_deref() == Some("off");
    pointer.set_location(if off { (-1.0, -1.0).into() } else { center });

    // Whether this person is to set their desktop up first (personal_setup.rs): read before anything is
    // shown, and nothing is started for it but then. **Before READY=1 is waited for**, which else would wait
    // for a piece that is not started. The hook is the check's.
    if !is_nobodys {
        let list = test_hooks::var_os(Hook::AccountsList).map(PathBuf::from).or_else(|| (!args.headless).then(|| personal_setup::LIST.into()));
        state.personal_setup_draws = test_hooks::parsed(Hook::PersonalSetupDrawsMs).map(std::time::Duration::from_millis);
        personal_setup::start(&mut state, list, &runtime);
    }

    // The contract's order: socket listening, WAYLAND_DISPLAY in the
    // manager's environment, then READY=1. READY=1 waits for the shell's
    // processes (their exclusive zones), at most to a bound (T351).
    if is_session {
        let status = if is_greeter {
            "the sign-in screen".into()
        } else {
            // The stick that installs has no service manager for its one user: nothing but the setup's
            // program runs there, and we start that ourselves (T2512). No setup waits for a manager or a
            // bus that is late: the first picture and the keys come first.
            if is_setup {
                let (socket, session) = (socket_name.clone(), session.clone());
                let tells = move || {
                    if let Err(e) = session::export_environment(&socket, session.as_deref()) {
                        tracing::warn!("the setup goes on with no service manager of its own: {e}");
                    }
                };
                if let Err(e) = std::thread::Builder::new().name("environment".into()).spawn(tells) {
                    tracing::warn!("the service manager is not told our display: {e}");
                }
            } else {
                session::export_environment(&socket_name, session.as_deref())?;
            }
            format!("listening on {socket_name}")
        };
        shell::wait_ready(&mut state, status, start);
    }
    let screen = state.main_screen();
    state.screens[screen].frames.ready_ms = Some(state.ms_since_start());
    println!(
        "rouge-compositor: ready on {socket_name} (control {}; {}; {}x{} at scale {}) in {:.0} ms",
        control_path.as_ref().map_or("off".to_string(), |p| p.display().to_string()),
        state.backend.describe(),
        mode.size.w,
        mode.size.h,
        start_scale,
        state.ms_since_start()
    );

    // The shell's processes, each on a connection of its own.
    shell::start_all(&mut state);
    let draws = test_hooks::parsed(Hook::SetupDrawsMs).map(std::time::Duration::from_millis);
    if is_setup && (is_session || draws.is_some()) {
        state.setup_starts(start, draws.unwrap_or(early::SETUP_DRAWS));
    }

    // Which windows of the last session come back, before anything is drawn.
    state.restore_begins();

    // The first frame: drawn in full before anything is committed.
    state.schedule_redraw();
    // READY=1 could already have failed (no shell process to wait for).
    let ran = if state.failure.is_some() {
        Ok(())
    } else {
        event_loop
            .run(None, &mut state, |state| {
                state.typing_goes_on();
                state.activation_follow();
                state.drag_follow();
                state.drag_recheck();
                state.lock_program_turn();
                state.personal_setup_turn();
                state.spoken_turn();
                state.sleep_turn();
                state.early_turn();
                state.trial_turn();
                state.displays_turn();
                state.between_turn();
                state.switcher_row_turn();
                state.launcher_turn();
                state.word_list_turn();
                state.menu_takes_pointer_back();
                state.full_screen_bar_look();
                state.keyboard_follow();
                // (Before the pointer's focus follows, and again after all that may take the input.)
                state.hold_follow();
                state.pointer_follow();
                state.restore_turn();
                state.leave_follow();
                state.closing_follow();
                state.minimizing_follow();
                state.sessions_follow();
                state.behind_look();
                state.alive_turn();
                state.taken_turn();
                state.stuck_turn();
                state.hold_follow();
                let _ = state.dh.flush_clients();
                state.clients_cut_off();
            })
            .map_err(|e| e.to_string())
    };

    // Leaving: clients are disconnected when the display goes, the seat is
    // released when the session goes, the sockets are removed.
    tracing::info!("stopping");
    // Before the shell's pieces go, and the room they keep with them.
    let is_asked = state.failure.is_none() && ran.is_ok();
    state.restore_ends(is_asked);
    shell::stop_all(&mut state, &clients, listener);
    let failure = state.failure.take();
    drop(state);
    drop(event_loop);
    drop(clients);
    ran?;
    failure.map_or(Ok(()), |f| Err(f.into()))
}

#[cfg(test)]
mod tests {
    use tracing::{Level, enabled, subscriber::with_default};

    /// No value of the variable lets the modules that handle keys write more
    /// than a warning, and every other module still follows it.
    #[test]
    fn the_modules_that_handle_keys_write_warnings_at_most() {
        for (asked, is_loud) in [
            (None, false),
            (Some("trace"), true),
            (Some("trace,smithay::input::keyboard=trace,smithay::wayland::seat::keyboard=trace,xkbcommon=trace"), true),
            (Some("trace,smithay::input::keyboard[input]=trace,[input{keycode}]=trace"), true),
            (Some("smithay::input::keyboard::handle=trace"), false),
            (Some("not a filter,,=="), false),
        ] {
            with_default(super::log_to(asked), || {
                assert!(!enabled!(target: "smithay::input::keyboard", Level::INFO), "{asked:?}");
                assert!(!enabled!(target: "smithay::input::keyboard", Level::TRACE), "{asked:?}");
                assert!(!enabled!(target: "smithay::input::keyboard::handle", Level::TRACE), "{asked:?}");
                assert!(!enabled!(target: "smithay::wayland::seat::keyboard", Level::TRACE), "{asked:?}");
                assert!(!enabled!(target: "xkbcommon", Level::TRACE), "{asked:?}");
                assert_eq!(enabled!(target: "smithay::input::pointer", Level::TRACE), is_loud, "{asked:?}");
            });
        }
        with_default(super::log_to(Some("trace")), || assert!(enabled!(target: "smithay::input::keyboard", Level::WARN)));
        with_default(super::log_to(Some("off")), || assert!(!enabled!(target: "smithay::input::keyboard", Level::ERROR)));
    }
}
