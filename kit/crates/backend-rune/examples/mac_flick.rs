//! A window of the renderer's with our scrolling, as every app's window has it on macOS
//! (`kit_backend_rune::with_our_scrolling`: the physics, the wheel, the system's momentum
//! dropped), for the macOS flick check (tests/conformance/mac_flick.py): a list 500 x 600 points
//! over 28,000, scrolled by gestures posted through the system (tests/conformance/mac/post_scroll.swift).
//!
//!   cargo run --release -p kit-backend-rune --example mac_flick -- [SECONDS]
//!
//! Prints one JSON object a line: `{"ready": pid}` at the first frame, then `{"t", "y"}` at each
//! drawn frame whose offset changed (t: seconds of the system's uptime, the clock of the posted
//! events; y: the list's offset in points, negative past the top). Exits after SECONDS (10).

#[cfg(target_os = "macos")]
fn main() {
    use rune::{App, AppSpec, Cx, El, Runtime, ScrollSpec, col, el};
    use std::io::Write;
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::Mutex;

    fn view(_: &(), _: &mut Cx<()>) -> El {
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
    static LAST: Mutex<Option<f64>> = Mutex::new(None);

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
            let y = rt.scroll_offset_f64("list").map(|o| o.1);
            let mut last = LAST.lock().unwrap_or_else(|e| e.into_inner());
            if let Some(y) = y
                && *last != Some(y)
            {
                *last = Some(y);
                let _ = writeln!(out, "{{\"t\": {:.6}, \"y\": {y}}}", uptime());
            }
            let _ = out.flush();
        })
        .run();
}

#[cfg(not(target_os = "macos"))]
fn main() {
    eprintln!("mac_flick: macOS only");
    std::process::exit(2);
}
