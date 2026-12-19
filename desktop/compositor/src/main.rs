//! Rouge's Wayland compositor, first stage (task T236): one output, the
//! windows of our apps, run as the session's compositor unit
//! (`rouge-compositor.service`, spec 34 section 3). See README.md.

mod backend;
mod control;
mod cursor;
mod grabs;
mod render;
mod session;
mod state;
mod udev;

use std::{path::PathBuf, sync::Arc, time::Instant};

use smithay::{
    output::{Mode, Output, PhysicalProperties, Scale, Subpixel},
    reexports::{
        calloop::{EventLoop, Interest, Mode as LoopMode, PostAction, generic::Generic},
        wayland_server::Display,
    },
    utils::Transform,
    wayland::socket::ListeningSocketSource,
};

use crate::{
    backend::{Backend, Headless, RendererChoice},
    state::{ClientState, Comp},
};

struct Args {
    headless: bool,
    size: (i32, i32),
    scale: f64,
    renderer: RendererChoice,
    socket: Option<String>,
    control: Option<PathBuf>,
    device: Option<PathBuf>,
}

fn usage() -> ! {
    eprintln!(
        "usage: rouge-compositor [--headless [--size WxH]] [--scale F] [--renderer auto|gles|pixman]\n\
         \x20                       [--socket NAME] [--control PATH] [--drm-device /dev/dri/cardN]\n\
         Without --headless: the screen, through the seat logind gives the session\n\
         (XDG_SESSION_ID). Under systemd (NOTIFY_SOCKET), WAYLAND_DISPLAY is put in the\n\
         user manager's environment and then READY=1 is sent."
    );
    std::process::exit(2)
}

fn parse_args() -> Args {
    let mut a = Args {
        headless: false,
        size: (1280, 800),
        scale: 1.0,
        // The renderer is our own choice from the device (spec 34, T237);
        // ROUGE_COMPOSITOR_RENDERER overrides it for tests, as --renderer does.
        renderer: match std::env::var("ROUGE_COMPOSITOR_RENDERER").as_deref() {
            Ok("gles") => RendererChoice::Gles,
            Ok("pixman") => RendererChoice::Pixman,
            _ => RendererChoice::Auto,
        },
        socket: None,
        control: None,
        device: None,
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
            }
            "--scale" => a.scale = val().parse().unwrap_or_else(|_| usage()),
            "--renderer" => {
                a.renderer = match val().as_str() {
                    "auto" => RendererChoice::Auto,
                    "gles" => RendererChoice::Gles,
                    "pixman" => RendererChoice::Pixman,
                    _ => usage(),
                }
            }
            "--socket" => a.socket = Some(val()),
            "--control" => a.control = Some(val().into()),
            "--drm-device" => a.device = Some(val().into()),
            _ => usage(),
        }
    }
    a
}

fn main() {
    let start = Instant::now();
    // Before any thread exists: the notify socket is ours alone, and the
    // seat comes from logind only (there is no seatd; spec 34, T140).
    let notify = session::take_notify_socket();
    if std::env::var_os("LIBSEAT_BACKEND").is_none() {
        // SAFETY: still single-threaded.
        unsafe { std::env::set_var("LIBSEAT_BACKEND", "logind") };
    }
    let filter = tracing_subscriber::EnvFilter::try_from_env("ROUGE_COMPOSITOR_LOG")
        .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("warn,rouge_compositor=info"));
    tracing_subscriber::fmt().with_env_filter(filter).with_writer(std::io::stderr).with_ansi(false).init();
    if let Err(e) = run(parse_args(), start, notify) {
        tracing::error!("{e}");
        std::process::exit(1);
    }
}

fn run(args: Args, start: Instant, notify: Option<String>) -> Result<(), String> {
    let runtime = std::env::var_os("XDG_RUNTIME_DIR").map(PathBuf::from).ok_or("XDG_RUNTIME_DIR is not set")?;
    let mut event_loop: EventLoop<'static, Comp> = EventLoop::try_new().map_err(|e| e.to_string())?;
    let handle = event_loop.handle();
    session::quit_on_signals(&handle, |state: &mut Comp, sig| {
        tracing::info!("signal {sig}: leaving");
        state.loop_signal.stop();
    })
    .map_err(|e| format!("signals: {e}"))?;

    // The screen first (its mode is the output's), or a headless output.
    let (backend_open, mode, name) = if args.headless {
        let mode = Mode { size: args.size.into(), refresh: 60_000 };
        (None, mode, "HEADLESS-1".to_string())
    } else {
        let open = udev::open(args.renderer, args.device.as_deref())?;
        let (mode, name) = (open.mode, open.connector_name.clone());
        (Some(open), mode, name)
    };
    let output = Output::new(
        name,
        PhysicalProperties {
            size: (0, 0).into(),
            subpixel: Subpixel::Unknown,
            make: "Unknown".into(),
            model: "Unknown".into(),
            serial_number: "Unknown".into(),
        },
    );
    output.change_current_state(Some(mode), Some(Transform::Normal), Some(Scale::Fractional(args.scale)), Some((0, 0).into()));
    output.set_preferred(mode);
    let backend = match backend_open {
        Some(open) => Backend::Udev(open.start(&output, &handle)?),
        None => Backend::Headless(Headless::new(args.renderer, mode.size, args.scale)?),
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
    let source = match &args.socket {
        Some(n) => ListeningSocketSource::with_name(n),
        None => ListeningSocketSource::new_auto(),
    }
    .map_err(|e| format!("Wayland socket: {e}"))?;
    let socket_name = source.socket_name().to_string_lossy().into_owned();
    handle
        .insert_source(source, |stream, _, state| {
            if let Err(e) = state.dh.insert_client(stream, Arc::new(ClientState::default())) {
                tracing::warn!("client: {e}");
            }
        })
        .map_err(|e| e.to_string())?;
    handle
        .insert_source(Generic::new(display, Interest::READ, LoopMode::Level), |_, display, state| {
            // SAFETY: the display is not dropped while the loop runs.
            unsafe { display.get_mut().dispatch_clients(state).unwrap() };
            Ok(PostAction::Continue)
        })
        .map_err(|e| e.to_string())?;

    let control_path = args.control.clone().unwrap_or_else(|| runtime.join(format!("{socket_name}.control")));
    control::listen(&control_path, &handle).map_err(|e| format!("control socket {}: {e}", control_path.display()))?;

    let mut state = Comp::new(dh, handle, event_loop.get_signal(), socket_name.clone(), output, backend, control_path.clone(), start);
    let center = state.output_rect().size.to_f64().downscale(2.0).to_point();
    let pointer = state.seat.get_pointer().unwrap();
    pointer.set_location(center);

    // The contract's order: socket listening, WAYLAND_DISPLAY in the
    // manager's environment, then READY=1.
    if let Some(ns) = &notify {
        session::export_wayland_display(&socket_name)?;
        session::notify(ns, &format!("READY=1\nSTATUS=listening on {socket_name}"))
            .map_err(|e| format!("sd_notify: {e}"))?;
    }
    state.frames.ready_ms = Some(state.ms_since_start());
    println!(
        "rouge-compositor: ready on {socket_name} (control {}; {}; {}x{} at scale {}) in {:.0} ms",
        control_path.display(),
        state.backend.describe(),
        mode.size.w,
        mode.size.h,
        args.scale,
        state.ms_since_start()
    );

    // The first frame: drawn in full before anything is committed.
    state.schedule_redraw();
    event_loop
        .run(None, &mut state, |state| {
            let _ = state.dh.flush_clients();
        })
        .map_err(|e| e.to_string())?;

    // Leaving: clients are disconnected when the display goes, the seat is
    // released when the session goes, the sockets are removed.
    tracing::info!("stopping");
    let _ = std::fs::remove_file(&control_path);
    drop(state);
    drop(event_loop);
    Ok(())
}
