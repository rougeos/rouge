//! A window of the renderer's with our scrolling, as every app's window has it on macOS
//! (`kit_backend_rune::with_our_scrolling`: the physics, the wheel, the system's momentum
//! dropped), for the macOS flick check (tests/conformance/mac_flick.py): a list 500 x 600 points
//! over 28,000, scrolled by gestures posted through the system (tests/conformance/mac/post_scroll.swift).
//!
//!   cargo run --release -p kit-backend-rune --example mac_flick -- [SECONDS]
//!
//! Prints one JSON object a line: `{"ready": pid}` at the first frame, then `{"t", "y"}` at each
//! drawn frame, `{"t", "undrawn": why}` at each frame not drawn, `{"t", "shown"}` when the window
//! is shown or hidden (t: seconds of the system's uptime, the clock of the posted
//! events; y: the list's offset in points, negative past the top). Exits after SECONDS (10).
//! With `MAC_FLICK_REDUCED_MOTION=1` the window asks for reduced motion through the hook the
//! renderer reads for the system's setting (`Cx::reduced_motion`, as inspect's `reduced_motion`
//! does in our apps; T469).

#[cfg(target_os = "macos")]
fn main() {
    use rune::{App, AppSpec, Cx, El, Runtime, ScrollSpec, col, el};
    use std::io::Write;
    use std::sync::atomic::{AtomicBool, Ordering};

    static REDUCED: AtomicBool = AtomicBool::new(false);
    fn view(_: &(), cx: &mut Cx<()>) -> El {
        if REDUCED.load(Ordering::Relaxed) {
            cx.reduced_motion(true);
        }
        col().size(500.0, 600.0).child(
            col().key("list").size(500.0, 600.0).scroll(ScrollSpec { stick_bottom: false }).child(el().w_full().h(28.0 * 1000.0)),
        )
    }
    unsafe extern "C" {
        fn clock_gettime_nsec_np(clock: u32) -> u64;
    }
    fn uptime() -> f64 {
        // CLOCK_UPTIME_RAW (8) is mach_absolute_time, the clock of the system's uptime.
        unsafe { clock_gettime_nsec_np(8) as f64 / 1e9 }
    }
    static READY: AtomicBool = AtomicBool::new(false);

    REDUCED.store(std::env::var("MAC_FLICK_REDUCED_MOTION").is_ok_and(|v| v == "1"), Ordering::Relaxed);
    let seconds: f64 = std::env::args().nth(1).and_then(|s| s.parse().ok()).unwrap_or(10.0);
    std::thread::spawn(move || {
        std::thread::sleep(std::time::Duration::from_secs_f64(seconds));
        let _ = std::io::stdout().flush();
        std::process::exit(0);
    });
    let app = App::new(AppSpec::new("mac-flick", (500.0, 600.0), || (), view));
    kit_backend_rune::with_our_scrolling(app)
        .on_frame_drawn(|rt: &Runtime<()>| {
            let mut out = std::io::stdout().lock();
            if !READY.swap(true, Ordering::Relaxed) {
                let _ = writeln!(out, "{{\"ready\": {}}}", std::process::id());
            }
            if let Some(y) = rt.scroll_offset_f64("list").map(|o| o.1) {
                let _ = writeln!(out, "{{\"t\": {:.6}, \"y\": {y}}}", uptime());
            }
            let _ = out.flush();
        })
        .on_frame_encoded(|f: &rune::FrameEncoded| {
            // A frame that was not drawn (unchanged or skipped), with why: a window that stops
            // drawing makes the check unjudged, not failed.
            if f.outcome() != rune::FrameOutcome::Drawn {
                let skip = f.skipped().map(|s| format!("{s:?}")).unwrap_or_default();
                let _ = writeln!(std::io::stdout().lock(), "{{\"t\": {:.6}, \"undrawn\": \"{skip}\"}}", uptime());
            }
        })
        .on_visibility(|_: &mut (), shown: bool, _: &mut rune::Tx| {
            let _ = writeln!(std::io::stdout().lock(), "{{\"t\": {:.6}, \"shown\": {shown}}}", uptime());
        })
        .run();
}

#[cfg(not(target_os = "macos"))]
fn main() {
    eprintln!("mac_flick: macOS only");
    std::process::exit(2);
}
