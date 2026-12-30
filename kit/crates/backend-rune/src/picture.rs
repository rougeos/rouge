//! Off-screen pictures (kit_core::picture, docs/pictures.md): a tree rendered with no window,
//! surface or GPU device, on the renderer's CPU painter.
//!
//! One thread of ours renders them, one at a time, in the order they are asked for. It keeps one
//! windowless runtime of the renderer, switched to the CPU painter before its first frame, and one
//! CPU painter, both made with the first picture: each picture gives the runtime a fresh state
//! (the tree from its batch), its size, scale and appearance, is painted with
//! `CpuPainter::paint_runtime` (patches/rune/README.md, "a view tree painted off screen"), and its tree
//! is dropped after. After a panic both are dropped, and the next picture makes them again. A tree
//! that needs the GPU is refused with what it needs; it is never drawn without it.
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

/// A picture to render: its spec, its size in pixels when it must be exactly that (a painter's
/// piece, `painter.rs`), its tree and where its result goes.
type Job = (Spec, Option<(u32, u32)>, Batch, Done);

static JOBS: OnceLock<Mutex<Sender<Job>>> = OnceLock::new();

/// The families the window's app was given (lib.rs), so a picture's text is set as the window's
/// is; the renderer's own when no window has started.
pub(crate) static FAMILIES: OnceLock<(&'static str, &'static str)> = OnceLock::new();

pub(crate) fn render(spec: Spec, batch: Batch, done: Done) {
    // Refused before it waits: a picture too large, or a full queue.
    if let Err(f) = spec.pixels() {
        return done(Err(f));
    }
    queue((spec, None, batch, done));
}

/// A picture of exactly `pixels` (each side at most `kit_core::picture::MAX_SIDE`), its spec
/// giving the size in points the tree is laid out in.
#[cfg_attr(not(target_os = "linux"), allow(dead_code))]
pub(crate) fn render_exact(spec: Spec, pixels: (u32, u32), batch: Batch, done: Done) {
    queue((spec, Some(pixels), batch, done));
}

fn queue(job: Job) {
    let spec = job.0;
    if !kit_core::picture::enqueue() {
        return (job.3)(Err(Failure::new(FailKind::Busy, format!("{} pictures are already waiting", kit_core::picture::QUEUE))));
    }
    let jobs = JOBS.get_or_init(|| {
        let (tx, rx) = channel::<Job>();
        std::thread::Builder::new()
            .name("kit-pictures".into())
            .spawn(move || {
                for (spec, pixels, batch, done) in rx {
                    kit_core::picture::started(spec);
                    let t0 = Instant::now();
                    let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| rune::credentials::scoped_headless(|| kit_core::accent::within(spec.accent, || paint(spec, pixels, batch)))))
                        .unwrap_or_else(|p| {
                            let why = p.downcast_ref::<String>().cloned().or_else(|| p.downcast_ref::<&str>().map(|s| s.to_string())).unwrap_or_default();
                            forget_kept();
                            Err(Failure::new(FailKind::Failed, format!("the renderer panicked: {why}")))
                        });
                    kit_core::picture::finished(spec, t0.elapsed().as_secs_f64() * 1000.0, &r);
                    done(r);
                }
            })
            .expect("the pictures thread starts");
        Mutex::new(tx)
    });
    if let Err(e) = jobs.lock().unwrap().send(job) {
        kit_core::picture::started(spec);
        let r = Err(Failure::new(FailKind::Failed, "the pictures thread has ended"));
        kit_core::picture::finished(spec, 0.0, &r);
        (e.0.3)(r);
    }
}

fn paint(spec: Spec, pixels: Option<(u32, u32)>, batch: Batch) -> Result<Picture, Failure> {
    let (w, h) = match pixels {
        Some(p) => p,
        None => spec.pixels()?,
    };
    let host = Host::default();
    host.program.dark_override.set(Some(spec.is_dark()));
    for op in batch.ops {
        host.tree_mut().apply(op).map_err(|e| Failure::new(FailKind::Failed, e))?;
    }
    let warnings = host.tree_mut().take_warnings();
    for message in warnings {
        eprintln!("kit: picture: {message}");
    }
    // Focus and the like mean nothing in a picture.
    host.tree_mut().take_effects();
    trace("start");
    let panics = panic_at();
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
            // Square selection highlights and the size of emoji, as a window draws them.
            crate::paint::text_look();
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
        if panics {
            panic!("KIT_PICTURE_PANIC_AT asked for it");
        }
        let mut pixels = vec![0u8; w as usize * h as usize * 4];
        painter.forget();
        let r = painter.paint_runtime(rt, (w, h), &mut pixels);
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

/// After a panic: the kept runtime and painter may have been left half-way through a picture, so
/// they go, and the next picture makes them again. Dropping them may panic in turn; then they
/// are leaked rather than taking the thread down.
fn forget_kept() {
    let kept = KEPT.with(|k| k.try_borrow_mut().ok().and_then(|mut k| k.take()));
    if let Some(kept) = kept
        && let Err(p) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(move || drop(kept)))
    {
        std::mem::forget(p);
        eprintln!("kit: picture: the kept runtime panicked as it was dropped; left as it was");
    }
    trace("runtime dropped");
}

/// For the pictures check only: KIT_PICTURE_PANIC_AT=N makes the Nth picture of the process (from
/// 1) panic once its frames are built, to prove that the next one starts afresh.
fn panic_at() -> bool {
    static AT: OnceLock<Option<u64>> = OnceLock::new();
    static N: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    let n = N.fetch_add(1, std::sync::atomic::Ordering::Relaxed) + 1;
    AT.get_or_init(|| std::env::var("KIT_PICTURE_PANIC_AT").ok().and_then(|v| v.parse().ok())) == &Some(n)
}

/// With KIT_PICTURE_TRACE set, the process's resident size at each step of a picture, on
/// standard error ("kit: picture STEP rss KB"): where a picture's memory goes.
fn trace(step: &str) {
    static ON: OnceLock<bool> = OnceLock::new();
    if !*ON.get_or_init(|| std::env::var_os("KIT_PICTURE_TRACE").is_some()) {
        return;
    }
    // VmRSS is in kB whatever the page size (16 KiB on our Apple Silicon machines).
    let rss = std::fs::read_to_string("/proc/self/status")
        .ok()
        .and_then(|s| s.lines().find_map(|l| l.strip_prefix("VmRSS:").and_then(|v| v.trim().trim_end_matches("kB").trim().parse::<u64>().ok())))
        .unwrap_or(0);
    eprintln!("kit: picture {step} rss {rss}");
}

/// Threads the painter may use: half the processors, at least one and at most four, so a
/// picture never takes the whole machine from the window drawing beside it.
fn painter_threads() -> usize {
    std::thread::available_parallelism().map(|n| (n.get() / 2).clamp(1, 4)).unwrap_or(1)
}

#[cfg(test)]
mod tests {
    use kit_core::picture::Appearance;

    use super::*;

    /// The pixel in the middle and the one in the corner of a terminal in a rounded panel, on a
    /// magenta window. No terminal is open under its name, so it is its ground alone.
    fn ground(window: Appearance, panel: &str) -> [[u8; 3]; 2] {
        let ops = format!(
            r##"{{"ops":[["c",1,"view",{{"tw":{{"w":40,"h":40,"fill":"#ff00ff"}}}}],["c",2,"view",{{{panel}"tw":{{"w":40,"h":40,"radius":10,"clip":true}}}}],["c",3,"terminal",{{"source":"none","tw":{{"w":40,"h":40}}}}],["a",2,3,0],["a",1,2,0],["a",0,1,0]]}}"##
        );
        let (send, got) = channel();
        let spec = Spec { width: 40.0, height: 40.0, scale: 1.0, appearance: window, accent: None };
        render(spec, kit_core::protocol::decode_batch(&ops).unwrap(), Box::new(move |r| send.send(r).unwrap()));
        let picture = got.recv().unwrap().unwrap();
        [20 * 40 + 20, 0].map(|at| picture.pixels[at * 4..][..3].try_into().unwrap())
    }

    #[test]
    fn a_terminals_ground_is_the_content_panels_color() {
        let (white, black, window) = ([255; 3], [4; 3], [255, 0, 255]);
        assert_eq!(ground(Appearance::Light, ""), [white, window]);
        assert_eq!(ground(Appearance::Dark, ""), [black, window]);
        // A black panel (`WindowContent`'s `isBlack`), in a window of either appearance.
        assert_eq!(ground(Appearance::Light, r#""appearance":"dark","#), [black, window]);
        assert_eq!(ground(Appearance::Dark, r#""appearance":"dark","#), [black, window]);
    }
}
