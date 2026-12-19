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
    let mut app_spec = AppSpec::<Host>::new("picture", (spec.width, spec.height), Host::default, view::picture_view);
    if let Some(f) = FAMILIES.get() {
        app_spec.families = *f;
    }
    let mut rt = App::new_with(app_spec, move || host)
        .presence_opt_in(true)
        .headless_runtime((spec.width, spec.height), Env::new(spec.is_dark(), spec.scale));
    rt.set_renderer_kind(RendererKind::Cpu);
    rt.set_transparent(true);
    // The first frame builds the tree; the second lays out what the first measured (text
    // shaped with the fonts it loaded).
    rt.frame(0.0);
    rt.frame(0.0);
    let mut pixels = vec![0u8; w as usize * h as usize * 4];
    // One painter for the thread (its worker threads are made once); it forgets the last
    // picture, which was of another tree and maybe another size.
    PAINTER.with(|p| {
        let mut p = p.borrow_mut();
        let painter = p.get_or_insert_with(|| CpuPainter::new(painter_threads()));
        painter.forget();
        rt.paint_on_cpu(painter, (w, h), &mut pixels)
    })
    .map_err(|why| Failure::new(FailKind::NeedsGpu, format!("the tree uses {} (drawn only by a GPU)", why.name())))?;
    Ok(Picture { width: w, height: h, pixels })
}

thread_local! {
    static PAINTER: std::cell::RefCell<Option<CpuPainter>> = const { std::cell::RefCell::new(None) };
}

/// Threads the painter may use: half the processors, at least one and at most four, so a
/// picture never takes the whole machine from the window drawing beside it.
fn painter_threads() -> usize {
    std::thread::available_parallelism().map(|n| (n.get() / 2).clamp(1, 4)).unwrap_or(1)
}
