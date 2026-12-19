//! Off-screen pictures (kit_core::picture, docs/pictures.md): a tree rendered with no window,
//! surface or GPU device, on the renderer's CPU painter.
//!
//! One thread of ours renders them, one at a time, in the order they are asked for. Each picture
//! gets a fresh state (the tree from its batch) and a fresh windowless runtime of the renderer,
//! switched to the CPU painter before its first frame, and is painted with
//! `Runtime::paint_on_cpu` (patches/rune/README.md, "a view tree painted off screen"). A tree that
//! needs the GPU is refused with what it needs; it is never drawn without it.
//!
//! Each picture is made inside the renderer's scoped headless state, on this thread only: a
//! windowless runtime made outside it would mark the whole process headless for good, and a
//! window's app would lose its system credentials, dialogs, notifications and sound.


use std::sync::mpsc::{Sender, channel};
use std::sync::{Mutex, OnceLock};
use std::time::Instant;

use kit_core::picture::{Done, FailKind, Failure, Picture, Spec};
use kit_core::protocol::Batch;
use rune::render::cpu_boot::CpuPainter;
use rune::{App, AppSpec, Env, RendererKind};

use crate::view::{self, Host};

static JOBS: OnceLock<Mutex<Sender<(Spec, Batch, Done)>>> = OnceLock::new();

/// The families the window's app was given (lib.rs), so a picture's text is set as the window's
/// is; the renderer's own when no window has started.
pub(crate) static FAMILIES: OnceLock<(&'static str, &'static str)> = OnceLock::new();

pub(crate) fn render(spec: Spec, batch: Batch, done: Done) {
    // Refused before it waits: a picture too large, or a full queue.
    if let Err(f) = spec.pixels() {
        return done(Err(f));
    }
    if !kit_core::picture::enqueue() {
        return done(Err(Failure::new(FailKind::Busy, format!("{} pictures are already waiting", kit_core::picture::QUEUE))));
    }
    let jobs = JOBS.get_or_init(|| {
        let (tx, rx) = channel::<(Spec, Batch, Done)>();
        std::thread::Builder::new()
            .name("kit-pictures".into())
            .spawn(move || {
                for (spec, batch, done) in rx {
                    kit_core::picture::started(spec);
                    let t0 = Instant::now();
                    let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| rune::credentials::scoped_headless(|| paint(spec, batch))))
                        .unwrap_or_else(|p| {
                            let why = p.downcast_ref::<String>().cloned().or_else(|| p.downcast_ref::<&str>().map(|s| s.to_string())).unwrap_or_default();
                            Err(Failure::new(FailKind::Failed, format!("the renderer panicked: {why}")))
                        });
                    kit_core::picture::finished(spec, t0.elapsed().as_secs_f64() * 1000.0, &r);
                    done(r);
                }
            })
            .expect("the pictures thread starts");
        Mutex::new(tx)
    });
    if let Err(e) = jobs.lock().unwrap().send((spec, batch, done)) {
        kit_core::picture::started(spec);
        let r = Err(Failure::new(FailKind::Failed, "the pictures thread has ended"));
        kit_core::picture::finished(spec, 0.0, &r);
        (e.0.2)(r);
    }
}

fn paint(spec: Spec, batch: Batch) -> Result<Picture, Failure> {
    let (w, h) = spec.pixels()?;
    let mut host = Host { dark_override: Some(spec.is_dark()), ..Host::default() };
    for op in batch.ops {
        host.tree.apply(op).map_err(|e| Failure::new(FailKind::Failed, e))?;
    }
    for message in host.tree.take_warnings() {
        eprintln!("kit: picture: {message}");
    }
    // Focus and the like mean nothing in a picture.
    let _ = host.tree.take_effects();
    trace("start");
    // One windowless runtime and one painter for the thread, made with the first picture and
    // kept: each picture gives the runtime its tree, size, scale and appearance, and the painter
    // forgets the last picture. A runtime and a painter a picture cost about 36 MB and a pool of
    // threads each time, and the painter's threads were never given back (T258's bench).
    KEPT.with(|k| {
        let mut k = k.borrow_mut();
        let (rt, painter) = k.get_or_insert_with(|| {
            let mut app_spec = AppSpec::<Host>::new("picture", (spec.width, spec.height), Host::default, view::picture_view);
            if let Some(f) = FAMILIES.get() {
                app_spec.families = *f;
            }
            let mut rt = App::new(app_spec).presence_opt_in(true).headless_runtime((spec.width, spec.height), Env::new(spec.is_dark(), spec.scale));
            rt.set_renderer_kind(RendererKind::Cpu);
            rt.set_transparent(true);
            trace("runtime made");
            let painter = CpuPainter::new(painter_threads());
            trace("painter made");
            (rt, painter)
        });
        rt.set_viewport((spec.width, spec.height), spec.scale);
        rt.set_system_dark(spec.is_dark());
        rt.update(move |s, _tx| *s = host);
        // The first frame builds the tree; the second lays out what the first measured (text
        // shaped with the fonts it loaded).
        rt.frame(0.0);
        rt.frame(0.0);
        trace("frames built");
        let mut pixels = vec![0u8; w as usize * h as usize * 4];
        painter.forget();
        let r = rt.paint_on_cpu(painter, (w, h), &mut pixels);
        trace("painted");
        // The tree goes: nothing of this picture is kept until the next one.
        rt.update(|s, _tx| *s = Host::default());
        rt.frame(0.0);
        r.map(|_| Picture { width: w, height: h, pixels })
    })
    .map_err(|why| Failure::new(FailKind::NeedsGpu, format!("the tree uses {} (drawn only by a GPU)", why.name())))
}

thread_local! {
    static KEPT: std::cell::RefCell<Option<(rune::Runtime<Host>, CpuPainter)>> = const { std::cell::RefCell::new(None) };
}

/// With KIT_PICTURE_TRACE set, the process's resident size at each step of a picture, on
/// standard error ("kit: picture STEP rss KB"): where a picture's memory goes.
fn trace(step: &str) {
    static ON: OnceLock<bool> = OnceLock::new();
    if !*ON.get_or_init(|| std::env::var_os("KIT_PICTURE_TRACE").is_some()) {
        return;
    }
    let rss = std::fs::read_to_string("/proc/self/statm")
        .ok()
        .and_then(|s| s.split_whitespace().nth(1).and_then(|p| p.parse::<u64>().ok()))
        .map(|pages| pages * 4)
        .unwrap_or(0);
    eprintln!("kit: picture {step} rss {rss}");
}

/// Threads the painter may use: half the processors, at least one and at most four, so a
/// picture never takes the whole machine from the window drawing beside it.
fn painter_threads() -> usize {
    std::thread::available_parallelism().map(|n| (n.get() / 2).clamp(1, 4)).unwrap_or(1)
}
