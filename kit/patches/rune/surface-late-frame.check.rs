//! Pushes frames to a native surface in pairs and counts the second ones that never reach the screen.

use std::sync::LazyLock;
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
use std::time::{Duration, Instant};

use rune::native_surface::{NativeSurface, SurfaceFit, synthetic};
use rune::{App, AppSpec, Color, Cx, El, el, row};

static SURFACE: LazyLock<NativeSurface> = LazyLock::new(NativeSurface::new);
static DRAWN: AtomicU64 = AtomicU64::new(0);

/// The surface beside many boxes: hashing them is where the second frame slips in.
fn view(surface: &NativeSurface, _: &mut Cx<NativeSurface>) -> El {
    let boxes = (0..4000).map(|_| el().size(3.0, 3.0).fill(Color::WHITE));
    row()
        .child(el().size(200.0, 200.0).native_surface(surface, SurfaceFit::Fit))
        .child(row().w(600.0).flex_wrap().gap(1.0).children(boxes))
}

fn push_pairs() {
    const PAIRS: u32 = 3000;
    let push = |id: u32| SURFACE.push_bytes(synthetic(64, 64, id.into()), id.into()).unwrap();
    std::thread::sleep(Duration::from_secs(3));
    let mut lost = 0;
    for pair in 1..=PAIRS {
        let at = Instant::now();
        push(2 * pair - 1);
        // From 0 to 8 ms after the first, so that some land as its frame ends.
        while at.elapsed() < Duration::from_millis(8) * (pair % 500) / 500 {
            std::hint::spin_loop();
        }
        push(2 * pair);
        std::thread::sleep(Duration::from_millis(60));
        lost += u32::from(DRAWN.load(Relaxed) != u64::from(2 * pair));
    }
    println!("PAIRS {PAIRS} LOST {lost} DRAWN {}", DRAWN.load(Relaxed));
    std::process::exit(0);
}

fn main() {
    rune::gpu::register_wgsl_compiler();
    std::thread::spawn(push_pairs);
    let spec = AppSpec {
        setup: Some(|surface: &mut NativeSurface, wake| surface.set_waker(wake)),
        ..AppSpec::new("Pairs", (900.0, 600.0), || SURFACE.clone(), view)
    };
    App::new(spec)
        .on_frame_encoded(|frame| {
            if let Some(shown) = frame.sampled_surfaces().last() {
                DRAWN.store(shown.frame_id, Relaxed);
            }
        })
        .run();
}
