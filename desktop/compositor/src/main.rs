//! Rouge's Wayland compositor, first stage (task T236): one output, the
//! windows of our apps, run as the session's compositor unit
//! (`rouge-compositor.service`, spec 34 section 3). See README.md.

mod activation;
mod app_scale;
mod apps;
mod awake;
mod away;
mod backend;
mod behind;
mod check;
mod clients;
mod control;
mod copied;
mod corners;
mod cost;
mod cursor;
mod damage;
mod decorations;
mod desktops;
mod devices;
mod dialogs;
mod disk;
mod display_props;
mod drag;
mod edge;
mod ending;
mod entries;
mod feed;
mod foreign;
mod frames;
mod glide;
mod globals;
mod guard;
mod grips;
mod grips_show;
mod idle;
mod launched;
mod launcher;
mod light;
mod layout;
mod login;
mod mode;
mod grabs;
mod painter;
mod opening;
mod password;
mod pictures;
mod pieces;
mod placed;
mod places;
mod ready;
mod recognize;
mod record;
mod render;
mod restore;
mod sandbox;
mod scale;
mod pace;
mod pasted;
mod schedule;
mod speed;
mod screens;
mod scroll;
mod session;
mod sessions;
mod blur;
mod card_times;
mod fill;
mod leaving;
mod lock;
mod align;
mod material;
mod shape;
mod shots;
mod scanout;
#[cfg(feature = "scanout-check")]
mod scanout_check;
mod shell;
mod state;
mod toolkit;
mod touchpad;
mod udev;
mod waiting;
mod wallpaper;

use std::{path::PathBuf, time::Instant};

use smithay::{
    output::Mode,
    reexports::{
        calloop::{EventLoop, Interest, Mode as LoopMode, PostAction, generic::Generic, ping},
        wayland_server::{Display, ListeningSocket},
    },
};
use tracing_subscriber::{EnvFilter, filter::filter_fn, layer::SubscriberExt, util::SubscriberInitExt};

use crate::{
    backend::{Backend, Headless, RendererChoice},
    state::Comp,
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
    way: scale::Way,
    renderer: RendererChoice,
    socket: Option<String>,
    control: bool,
    /// The command lines, and whether each reserves space.
    shell: Vec<(String, bool)>,
    /// None: the default folders of shell pieces; Some(empty): none.
    shell_folders: Option<Vec<PathBuf>>,
    control_path: Option<PathBuf>,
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
        "usage: rouge-compositor [--headless [--size WxH]] [--scale F|auto] [--physical-size WxH [--internal]]\n\
         \x20                       [--scale-way exact|shrink] [--renderer auto|gles|pixman]\n\
         \x20                       [--socket NAME] [--control [--control-path PATH]]\n\
         \x20                       [--shell CMD]... [--shell-reserving CMD]...\n\
         \x20                       [--no-shell-folders | --shell-folders DIR[:DIR...]]\n\
         \x20                       [--drm-device /dev/dri/cardN] [--cursor-theme DIR] [--material on|off]\n\
         \x20                       [--wallpaper gradient|none] [--start locked|open]\n\
         Without --headless: the screen, through the seat logind gives the session\n\
         (XDG_SESSION_ID); behind another session it gets ready and waits for its turn.\n\
         Under systemd (NOTIFY_SOCKET), WAYLAND_DISPLAY (and on a screen XDG_SESSION_ID) is\n\
         put in the user manager's environment and READY=1 is sent once each shell process is in\n\
         (its first layer surface, or the painter's global; for one that reserves space,\n\
         a layer surface holding its exclusive zone), at most 2 s from the start.\n\
         Each --shell command is started as one of the shell's processes, on a\n\
         connection of its own; --shell-reserving, one that keeps space from windows.\n\
         --start: on a screen, locked is the default: it opens by the permission of the\n\
         session's first start alone (the file `permit` in $CREDENTIALS_DIRECTORY); open: it\n\
         is locked by the control socket's order alone, and opened by it. Headless: open.\n\
         --cursor-theme: our cursor theme's folder; a client's cursor that is one of its\n\
         pictures is drawn as our cursor of that kind ({}=off: never).",
        recognize::SWITCH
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
        way: scale::Way::Exact,
        // The renderer is our own choice from the device (spec 34, T237);
        // ROUGE_COMPOSITOR_RENDERER overrides it for tests, as --renderer does.
        renderer: match std::env::var("ROUGE_COMPOSITOR_RENDERER").as_deref() {
            Ok("gles") => RendererChoice::Gles,
            Ok("pixman") => RendererChoice::Pixman,
            _ => RendererChoice::Auto,
        },
        socket: None,
        control: false,
        shell: Vec::new(),
        shell_folders: None,
        control_path: None,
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
            "--headless" => a.headless = true,
            "--size" => {
                let v = val();
                let (w, h) = v.split_once('x').unwrap_or_else(|| usage());
                a.size = (w.parse().unwrap_or_else(|_| usage()), h.parse().unwrap_or_else(|_| usage()));
                if !(1..=16384).contains(&a.size.0) || !(1..=16384).contains(&a.size.1) {
                    usage();
                }
            }
            "--scale" => {
                a.scale = match val().as_str() {
                    "auto" => None,
                    // Finite, from a quarter to eight (scale.rs).
                    v => Some(v.parse::<f64>().ok().filter(|s| scale::to_120(*s).is_some()).unwrap_or_else(|| usage())),
                };
            }
            "--physical-size" => {
                let v = val();
                let (w, h) = v.split_once('x').unwrap_or_else(|| usage());
                let mm: (u32, u32) = (w.parse().unwrap_or_else(|_| usage()), h.parse().unwrap_or_else(|_| usage()));
                if !(1..=100_000).contains(&mm.0) || !(1..=100_000).contains(&mm.1) {
                    usage();
                }
                a.physical = Some(mm);
            }
            "--internal" => a.internal = true,
            "--scale-way" => a.way = scale::Way::parse(&val()).unwrap_or_else(|| usage()),
            "--renderer" => {
                a.renderer = match val().as_str() {
                    "auto" => RendererChoice::Auto,
                    "gles" => RendererChoice::Gles,
                    "pixman" => RendererChoice::Pixman,
                    _ => usage(),
                }
            }
            "--socket" => a.socket = Some(val()),
            "--control" => a.control = true,
            "--shell" => a.shell.push((val(), false)),
            "--shell-reserving" => a.shell.push((val(), true)),
            "--no-shell-folders" => a.shell_folders = Some(Vec::new()),
            "--shell-folders" => a.shell_folders = Some(val().split(':').filter(|d| !d.is_empty()).map(PathBuf::from).collect()),
            "--control-path" => a.control_path = Some(val().into()),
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
            _ => usage(),
        }
    }
    a
}

/// The libraries' modules that handle keys (`log_to`).
const KEY_MODULES: [&str; 3] = ["smithay::input::keyboard", "smithay::wayland::seat::keyboard", "xkbcommon"];

/// The log, on stderr. What is in it is what `asked` says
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
    tracing_subscriber::registry().with(asked).with(keys).with(tracing_subscriber::fmt::layer().with_writer(std::io::stderr).with_ansi(false))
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
    if !args.headless || std::env::var_os("ROUGE_COMPOSITOR_TEST_SHUT").is_some() {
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
    if args.control
        && let Some(path) = &args.control_path
    {
        control::inside_runtime(path, &runtime).map_err(|e| format!("control socket {}: {e}", path.display()))?;
    }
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

    // The screen first (its mode is the output's), or a headless output.
    let (backend_open, mode, name, panel, screen, session) = if args.headless {
        // ROUGE_COMPOSITOR_TEST_REFRESH=HZ: a headless screen of another rate (the blur's trial).
        let hz: i32 = std::env::var("ROUGE_COMPOSITOR_TEST_REFRESH").ok().and_then(|v| v.parse().ok()).filter(|r| (1..=1000).contains(r)).unwrap_or(60);
        let mode = Mode { size: args.size.into(), refresh: hz * 1000 };
        let panel = scale::Panel { px: args.size, mm: args.physical, internal: args.internal };
        (None, mode, "HEADLESS-1".to_string(), panel, Default::default(), None)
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
    let output = backend::new_output(name, panel, mode, start_scale, (default, why.clone()), &named);
    let backend = match backend_open {
        Some(open) => Backend::Udev(open.start(&output, &handle)?),
        None => Backend::Headless(Headless::new(args.renderer, mode.size, &output)?),
    };

    let display: Display<Comp> = Display::new().map_err(|e| e.to_string())?;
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
    let socket = match &args.socket {
        Some(n) => ListeningSocket::bind(n),
        None => ListeningSocket::bind_auto("wayland", 1..33),
    }
    .map_err(|e| format!("Wayland socket: {e}"))?;
    let socket_name = socket.socket_name().ok_or("Wayland socket: it has no name")?.to_string_lossy().into_owned();
    clients::listen(&handle, socket, None).map_err(|e| format!("Wayland socket: {e}"))?;
    handle
        .insert_source(Generic::new(display, Interest::READ, LoopMode::Level), |_, display, state| {
            // SAFETY: the display is not dropped while the loop runs.
            if let Err(e) = unsafe { display.get_mut().dispatch_clients(state) } {
                tracing::warn!("dispatching clients: {e}");
            }
            state.clients_left();
            Ok(PostAction::Continue)
        })
        .map_err(|e| e.to_string())?;

    // Off unless asked for: it lets any process of the user read the screen
    // (README, "Security notes").
    // Its file goes with this guard, on every way out of `run`.
    let (control_path, _control_file) = if args.control {
        let path = args.control_path.clone().unwrap_or_else(|| runtime.join(format!("{socket_name}.control")));
        let file = control::listen(&path, &runtime, &handle).map_err(|e| format!("control socket {}: {e}", path.display()))?;
        tracing::warn!("control socket on at {}: this build can be read by any process of the user", path.display());
        (Some(path), Some(file))
    } else {
        (None, None)
    };

    let mut state = Comp::new(dh, handle, event_loop.get_signal(), socket_name.clone(), output, backend, control_path.clone(), start)?;
    state.speed.is_taken = is_speed_taken;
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
    state.start_way(state.main_screen(), args.way);
    state.pictures = recognize::Pictures::start(args.cursor_theme.as_deref());
    // The shell's pieces: the folders' first (in their order), then --shell.
    state.shell = match &args.shell_folders {
        None => pieces::read(&pieces::DEFAULT_FOLDERS.map(PathBuf::from), true),
        Some(dirs) => pieces::read(dirs, false),
    };
    state.shell.extend(args.shell.iter().cloned().map(|(cmd, reserves)| shell::ShellProc::new(cmd, reserves)));
    // Test input for the check: headless only, never on the screen.
    state.test_input = args.headless && std::env::var("ROUGE_COMPOSITOR_TEST_INPUT").as_deref() == Ok("1");
    if state.test_input {
        state.test_fault = std::env::var("ROUGE_COMPOSITOR_TEST_FAULT").ok();
        state.held.no_wake = std::env::var("ROUGE_COMPOSITOR_TEST_HELD_NO_WAKE").as_deref() == Ok("1");
        if let Some(ms) = std::env::var("ROUGE_COMPOSITOR_TEST_PING_MS").ok().and_then(|v| v.parse().ok()) {
            state.ping_delay = std::time::Duration::from_millis(ms);
        }
        // How long an app may be opening before it takes long (apps.rs, LATE), shorter for the check.
        if let Some(ms) = std::env::var("ROUGE_COMPOSITOR_TEST_LATE_MS").ok().and_then(|v| v.parse().ok()) {
            state.apps.late = std::time::Duration::from_millis(ms);
        }
        if let Some(ms) = std::env::var("ROUGE_COMPOSITOR_TEST_TOOLKIT_MS").ok().and_then(|v| v.parse().ok()) {
            state.toolkits.slow = std::time::Duration::from_millis(ms);
        }
        if let Some(ms) = std::env::var("ROUGE_COMPOSITOR_TEST_ASK_MS").ok().and_then(|v| v.parse().ok()) {
            state.painter.ask_timeout = std::time::Duration::from_millis(ms);
        }
        // The painter's store, smaller, so that a piece finds no room in it.
        if let Some(n) = std::env::var("ROUGE_COMPOSITOR_TEST_STORE_BYTES").ok().and_then(|v| v.parse().ok()) {
            state.painter.store_max = n;
        }
        // The bound on a held system key's repeat (state.rs, REPEAT_LIMIT), shorter for the check.
        if let Some(ms) = std::env::var("ROUGE_COMPOSITOR_TEST_REPEAT_LIMIT_MS").ok().and_then(|v| v.parse().ok()) {
            state.repeat_limit = std::time::Duration::from_millis(ms);
        }
        // How long a piece may leave its feed unread (feed.rs, TAKEN_WITHIN), shorter for the check.
        if let Some(ms) = std::env::var("ROUGE_COMPOSITOR_TEST_TAKEN_MS").ok().and_then(|v| v.parse().ok()) {
            state.feed.taken_within = Some(std::time::Duration::from_millis(ms));
        }
        // The longest the person's hour may be (awake.rs, MOST_HELD), shorter for the check.
        if let Some(ms) = std::env::var("ROUGE_COMPOSITOR_TEST_HOLD_MS").ok().and_then(|v| v.parse().ok()) {
            state.awake.most_held = std::time::Duration::from_millis(ms);
        }
        // How long the launcher's key waits for a panel (launcher.rs, PATIENCE), shorter for the check.
        if let Some(ms) = std::env::var("ROUGE_COMPOSITOR_TEST_LAUNCHER_MS").ok().and_then(|v| v.parse().ok()) {
            state.launcher.patience = std::time::Duration::from_millis(ms);
            state.launcher.given_up = std::time::Duration::from_millis(5 * ms);
        }
        // How long an app's window is waited for (opening.rs, OPENING), shorter for the check.
        if let Some(ms) = std::env::var("ROUGE_COMPOSITOR_TEST_OPENING_MS").ok().and_then(|v| v.parse().ok()) {
            state.opening.life = std::time::Duration::from_millis(ms);
            state.launcher.picture = std::time::Duration::from_millis(ms / 5);
        }
        // The time between two writes of the windows' places (sessions.rs, EVERY), shorter for the check.
        if let Some(ms) = std::env::var("ROUGE_COMPOSITOR_TEST_PLACES_MS").ok().and_then(|v| v.parse().ok()) {
            state.sessions.every = std::time::Duration::from_millis(ms);
        }
        // How long a press counts for an activation token (activation.rs, PRESS_LIFE), shorter for the check.
        if let Some(ms) = std::env::var("ROUGE_COMPOSITOR_TEST_PRESS_MS").ok().and_then(|v| v.parse().ok()) {
            state.activation.life = std::time::Duration::from_millis(ms);
        }
        // How long an answer of the password's check is waited for (check.rs, LIMIT), shorter for the check.
        if let Some(ms) = std::env::var("ROUGE_COMPOSITOR_TEST_CHECK_MS").ok().and_then(|v| v.parse().ok()) {
            state.check.limit = std::time::Duration::from_millis(ms);
        }
        // How long after a press what is copied is given (pasted.rs, PASTE_LIFE), shorter for the check.
        if let Some(ms) = std::env::var("ROUGE_COMPOSITOR_TEST_PASTE_MS").ok().and_then(|v| v.parse().ok()) {
            state.clipboard.life = std::time::Duration::from_millis(ms);
        }
    }
    // Locked from here on, or open: before any client is let in, and before the
    // first frame. Behind another session, its turn settles it (udev.rs).
    let start_as = args.start.unwrap_or(if args.headless { lock::Start::Open } else { lock::Start::Locked });
    let permit = credentials.as_deref().and_then(lock::permit_in);
    // Whether the person has just signed in, for all that asks it (restore.rs).
    let is_sign_in = permit.is_some_and(|p| p.is_good(lock::since_boot()));
    let permit = permit.filter(|_| start_as == lock::Start::Locked);
    tracing::info!("the lock: starts {}", match (start_as, permit) {
        (lock::Start::Open, _) => "open, and locks by an order alone",
        (lock::Start::Locked, Some(_)) => "locked, with a permission to open once",
        (lock::Start::Locked, None) => "locked",
    });
    state.lock = lock::Lock::new(start_as, permit);
    // How long what is typed is kept (lock.rs, TYPED_LIFE), shorter for the check.
    if state.test_input
        && let Some(ms) = std::env::var("ROUGE_COMPOSITOR_TEST_TYPED_MS").ok().and_then(|v| v.parse().ok())
    {
        state.lock.typed_life = std::time::Duration::from_millis(ms);
    }
    // Read once: whose screen this is.
    state.lock.is_greeter = std::env::var_os("XDG_SESSION_CLASS").is_some_and(|c| c == "greeter");
    state.password = password;
    // Headless there is nobody to ask, but for the check's own stand-in.
    let service = match args.headless {
        false => Some(check::SOCKET.into()),
        true => std::env::var_os("ROUGE_COMPOSITOR_TEST_CHECK").filter(|_| state.test_input).map(PathBuf::from),
    };
    if let Some(socket) = service {
        state.check_start(socket);
    }
    state.lock_field();
    if state.is_in_front() {
        state.lock_on(lock::Event::Front, "the session is in front");
    }
    // What the last session left: in the folder that whoever starts us names, or, in
    // a session, in our own (record.rs).
    let (mut slow, mut slow_pictures) = (record::Slow::default(), pictures::Slow::default());
    if state.test_input {
        // How fast the time of what comes back runs (restore.rs), how long the disk
        // takes, Shift, and a start behind another session, for the check.
        let of = |name: &str| std::env::var(name).ok().and_then(|v| v.parse::<u32>().ok()).filter(|n| *n > 0);
        state.restore.speed = of("ROUGE_COMPOSITOR_TEST_RESTORE_SPEED");
        let ms = |name| std::time::Duration::from_millis(of(name).unwrap_or(0).into());
        slow = record::Slow {
            read: ms("ROUGE_COMPOSITOR_TEST_RECORD_MS"),
            guard: ms("ROUGE_COMPOSITOR_TEST_GUARD_MS"),
            write: ms("ROUGE_COMPOSITOR_TEST_RECORD_WRITE_MS"),
        };
        slow_pictures = pictures::Slow { empties: ms("ROUGE_COMPOSITOR_TEST_PICTURES_MS"), write: ms("ROUGE_COMPOSITOR_TEST_PICTURES_WRITE_MS") };
        state.restore.test_shift = of("ROUGE_COMPOSITOR_TEST_SHIFT").is_some();
        state.restore.test_behind = of("ROUGE_COMPOSITOR_TEST_BEHIND").is_some();
        // The time between two signs of life (away.rs).
        if let Some(ms) = of("ROUGE_COMPOSITOR_TEST_ALIVE_MS") {
            state.away.alive_every = std::time::Duration::from_millis(ms.into());
        }
    }
    state.restore.is_sign_in = is_sign_in;
    let folder = |which: &record::Which| record::folder(which, |name| std::env::var_os(name), notify.is_some());
    let (tells, told) = ping::make_ping().map_err(|e| format!("the record's ping: {e}"))?;
    state.handle.insert_source(told, |_, _, state| state.record_told()).map_err(|e| format!("the record's ping: {e}"))?;
    let date = restore::date();
    // The windows' pictures are gone from the disk whatever comes back (pictures.rs).
    let (shelf, emptied) = folder(&record::CACHE).and_then(|dir| {
        let started = pictures::start(dir, slow_pictures, &state.handle);
        started.map_err(|e| tracing::warn!("windows' pictures: no thread for them ({e}): they are left alone")).ok()
    }).unzip();
    let record = folder(&record::STATE).and_then(|dir| record::start(dir, date, slow, emptied, move || tells.ping()));
    state.sessions.start(screen, record.is_some());
    state.restore.start(record, shelf, date);
    // Who says that the session ends. (Without them our own order to stop is the word.)
    let is_session = notify.is_some();
    state.manager = session::Manager::new(notify);
    let _ending_file = is_session.then(|| {
        match login::start(&state.handle) {
            Ok(login) => state.away_start(login, std::env::var_os("ROUGE_IDLE_AFTER_FILE")),
            Err(e) => tracing::warn!("the login service is not asked when the machine stops, nor told that nobody is there: {e}"),
        }
        // The person's or the computer's keyboard layout (layout.rs); without them the seat's own
        // keymap holds.
        if let Err(e) = layout::start(&mut state, std::env::var_os("ROUGE_KEYBOARD_FOLDER")) {
            tracing::warn!("the computer's keyboard layout is not followed: {e}");
        }
        ending::listen(&runtime, &state.handle).map_err(|e| tracing::warn!("no socket for the session's end: {e}")).ok()
    });
    let center = state.output_rect(state.main_screen()).size.to_f64().downscale(2.0).to_point();
    let pointer = state.seat.get_pointer().unwrap();
    // The check may start the pointer off the output, where nothing of it
    // is drawn or asked (the painter's checks count the pieces shown).
    let off = state.test_input && std::env::var("ROUGE_COMPOSITOR_TEST_POINTER").as_deref() == Ok("off");
    pointer.set_location(if off { (-1.0, -1.0).into() } else { center });

    // The contract's order: socket listening, WAYLAND_DISPLAY in the
    // manager's environment, then READY=1. READY=1 waits for the shell's
    // processes (their exclusive zones), at most to a bound (T351).
    if is_session {
        session::export_environment(&socket_name, session.as_deref())?;
        shell::wait_ready(&mut state, format!("listening on {socket_name}"), start);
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
                state.activation_follow();
                state.drag_follow();
                state.menu_takes_pointer_back();
                state.pointer_follow();
                state.restore_turn();
                state.sessions_follow();
                state.behind_look();
                let _ = state.dh.flush_clients();
            })
            .map_err(|e| e.to_string())
    };

    // Leaving: clients are disconnected when the display goes, the seat is
    // released when the session goes, the sockets are removed.
    tracing::info!("stopping");
    // Before the shell's pieces go, and the room they keep with them.
    let is_asked = state.failure.is_none() && ran.is_ok();
    state.restore_ends(is_asked);
    shell::stop_all(&mut state);
    let failure = state.failure.take();
    drop(state);
    drop(event_loop);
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
