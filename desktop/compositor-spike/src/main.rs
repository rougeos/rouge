//! Proof-of-concept headless Wayland compositor on Smithay.
//!
//! One process is one desktop. The headless backend renders into an
//! offscreen buffer with OpenGL ES (a GPU render node, else llvmpipe) or
//! pixman. With `--kms`, the same scene goes to a display through DRM/KMS
//! (`drm.rs`).

mod anim;
mod control;
mod drm;
mod effects;
mod render;
mod state;

use std::{
    ffi::OsString,
    os::fd::{FromRawFd, OwnedFd},
    sync::Arc,
    time::Instant,
};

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
    render::{Gfx, RendererChoice},
    state::{ClientState, Comp, Config},
};

struct Args {
    size: (i32, i32),
    scale: f64,
    renderer: RendererChoice,
    socket: Option<String>,
    control: Option<String>,
    effects: bool,
    spawn: Vec<String>,
    app: Option<Vec<String>>,
    kms: bool,
}

fn usage() -> ! {
    eprintln!(
        "usage: compositor-spike [--size WxH] [--scale F] [--renderer auto|gpu|llvmpipe|pixman]\n\
         \x20                       [--socket NAME] [--control PATH] [--no-effects] [--kms]\n\
         \x20                       [--spawn 'shell command']... [--app PROGRAM ARGS...]\n\
         --app starts single-app mode: the program is shown full-size with no shell\n\
         and the compositor exits when it exits."
    );
    std::process::exit(2)
}

fn parse_args() -> Args {
    let mut a = Args {
        size: (1920, 1080),
        scale: 1.0,
        renderer: RendererChoice::Auto,
        socket: None,
        control: None,
        effects: true,
        spawn: vec![],
        app: None,
        kms: false,
    };
    let mut it = std::env::args().skip(1);
    while let Some(arg) = it.next() {
        let mut val = || it.next().unwrap_or_else(|| usage());
        match arg.as_str() {
            "--size" => {
                let v = val();
                let (w, h) = v.split_once('x').unwrap_or_else(|| usage());
                a.size = (w.parse().unwrap_or_else(|_| usage()), h.parse().unwrap_or_else(|_| usage()));
            }
            "--scale" => a.scale = val().parse().unwrap_or_else(|_| usage()),
            "--renderer" => {
                a.renderer = match val().as_str() {
                    "auto" => RendererChoice::Auto,
                    "gpu" => RendererChoice::Gpu,
                    "llvmpipe" | "gles" => RendererChoice::Llvmpipe,
                    "pixman" => RendererChoice::Pixman,
                    _ => usage(),
                }
            }
            "--socket" => a.socket = Some(val()),
            "--control" => a.control = Some(val()),
            "--no-effects" => a.effects = false,
            "--kms" => a.kms = true,
            "--spawn" => a.spawn.push(val()),
            "--app" => {
                let rest: Vec<String> = it.by_ref().collect();
                if rest.is_empty() {
                    usage();
                }
                a.app = Some(rest);
                break;
            }
            "-h" | "--help" => usage(),
            _ => usage(),
        }
    }
    a
}

fn child_env(cmd: &mut std::process::Command, socket: &OsString) {
    cmd.env("WAYLAND_DISPLAY", socket).env_remove("DISPLAY").env("XDG_SESSION_TYPE", "wayland");
}

pub fn spawn_shell(socket: &OsString, command: &str) -> Result<u32, String> {
    let mut cmd = std::process::Command::new("sh");
    cmd.arg("-c").arg(command);
    child_env(&mut cmd, socket);
    cmd.spawn().map(|c| c.id()).map_err(|e| e.to_string())
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let start_time = Instant::now();
    if let Ok(f) = tracing_subscriber::EnvFilter::try_from_default_env() {
        tracing_subscriber::fmt().with_env_filter(f).with_writer(std::io::stderr).init();
    } else {
        tracing_subscriber::fmt().with_env_filter("warn").with_writer(std::io::stderr).init();
    }
    let args = parse_args();
    if std::env::var_os("XDG_RUNTIME_DIR").is_none() {
        return Err("XDG_RUNTIME_DIR must be set".into());
    }

    let mut event_loop: EventLoop<'static, Comp> = EventLoop::try_new()?;
    let display: Display<Comp> = Display::new()?;
    let dh = display.handle();

    // Wayland socket.
    let source = match &args.socket {
        Some(name) => ListeningSocketSource::with_name(name)?,
        None => ListeningSocketSource::new_auto()?,
    };
    let socket_name = source.socket_name().to_os_string();
    event_loop.handle().insert_source(source, |stream, _, state| {
        if let Err(e) = state.dh.insert_client(stream, Arc::new(ClientState::default())) {
            tracing::warn!("client insert failed: {e}");
        }
    })?;
    event_loop.handle().insert_source(Generic::new(display, Interest::READ, LoopMode::Level), |_, display, state| {
        // SAFETY: the display is not dropped.
        unsafe {
            display.get_mut().dispatch_clients(state).unwrap();
        }
        Ok(PostAction::Continue)
    })?;

    // With --kms: a seat session, the GPU and the display's connector first,
    // since the output takes the connector's mode.
    let kms_open = if args.kms { Some(drm::open()?) } else { None };

    // The one output: virtual, or the display's.
    let (size, refresh) = match &kms_open {
        Some((_, _, k)) => (k.mode.size, k.mode.refresh),
        None => (smithay::utils::Size::from(args.size), 60_000),
    };
    let output = Output::new(
        kms_open.as_ref().map(|(_, _, k)| k.connector_name.clone()).unwrap_or_else(|| "HEADLESS-1".into()),
        PhysicalProperties {
            size: (0, 0).into(),
            subpixel: Subpixel::Unknown,
            make: "Spike".into(),
            model: if args.kms { "KMS".into() } else { "Headless".into() },
            serial_number: "0".into(),
        },
    );
    let mode = Mode { size, refresh };
    output.change_current_state(
        Some(mode),
        Some(Transform::Normal),
        Some(Scale::Fractional(args.scale)),
        Some((0, 0).into()),
    );
    output.set_preferred(mode);

    let (gfx, kms_pending) = match kms_open {
        Some((renderer, desc, k)) => {
            let node = k.render_node();
            (Gfx::from_kms_renderer(renderer, desc, node, size, args.scale)?, Some(k))
        }
        None => (Gfx::new(args.renderer, size, args.scale)?, None),
    };
    let control_path = args.control.clone().map(std::path::PathBuf::from).unwrap_or_else(|| {
        std::path::PathBuf::from(std::env::var_os("XDG_RUNTIME_DIR").unwrap())
            .join(format!("{}.ctl", socket_name.to_string_lossy()))
    });
    control::listen(&control_path, &event_loop.handle())?;

    let cfg = Config {
        size,
        scale: args.scale,
        effects: args.effects,
        single_app: args.app.is_some(),
        corner_radius: 12.0,
    };
    let control = control::ControlState { path: control_path.clone(), ..Default::default() };
    let mut state = Comp::new(
        dh,
        event_loop.handle(),
        event_loop.get_signal(),
        socket_name.clone(),
        output,
        gfx,
        cfg,
        control,
        start_time,
    );

    if let Some(k) = kms_pending {
        let render::Gfx::Gles(g) = &mut state.gfx else { unreachable!() };
        let kms = k.start(&state.output, &mut g.renderer, &event_loop.handle())?;
        state.kms = Some(kms);
        let c = state.output_logical_rect().size;
        control::pointer_move(&mut state, c.w as f64 / 2.0, c.h as f64 / 2.0);
    }

    // Reap ordinary children automatically.
    unsafe {
        libc::signal(libc::SIGCHLD, libc::SIG_IGN);
    }

    if let Some(app) = &args.app {
        let mut cmd = std::process::Command::new(&app[0]);
        cmd.args(&app[1..]);
        child_env(&mut cmd, &socket_name);
        let child = cmd.spawn()?;
        // Exit when the app exits: watch a pidfd (no polling, no wake-ups).
        let fd = unsafe { libc::syscall(libc::SYS_pidfd_open, child.id() as libc::pid_t, 0) };
        if fd < 0 {
            return Err("pidfd_open failed".into());
        }
        let pidfd = unsafe { OwnedFd::from_raw_fd(fd as i32) };
        event_loop.handle().insert_source(Generic::new(pidfd, Interest::READ, LoopMode::Level), |_, _, state| {
            tracing::info!("single app exited; stopping");
            state.loop_signal.stop();
            Ok(PostAction::Remove)
        })?;
    }
    for c in &args.spawn {
        spawn_shell(&socket_name, c)?;
    }

    println!(
        "READY wayland={} control={} renderer=\"{}\" size={}x{} scale={}",
        socket_name.to_string_lossy(),
        control_path.display(),
        state.gfx.describe(),
        size.w,
        size.h,
        args.scale
    );
    use std::io::Write;
    let _ = std::io::stdout().flush();

    state.schedule_redraw();
    event_loop.run(None, &mut state, |state| {
        let _ = state.dh.flush_clients();
    })?;
    let _ = std::fs::remove_file(&control_path);
    Ok(())
}
