//! Feeds a scripted trackpad gesture to the renderer headless (no window) and prints the scroll
//! offset every frame, as the macOS pure-renderer mode would see it: finger phases go in, the
//! system's momentum events are dropped (crates/backend-rune/src/platform.rs), and the renderer's
//! own momentum and elastic edges do the rest. Used to fit our scrolling physics to traces
//! recorded from AppKit (kit/apps/canvas/README.md, "On the Mac"). With
//! `SCROLL_MODE=system-glide`, the system's momentum events are followed instead, as in that mode
//! (docs/scrolling.md).
//!
//!   cargo run --release -p kit-backend-rune --example scroll_trace -- GESTURE.json [FPS]
//!
//! GESTURE.json: {"name", "start": offset, "events": [{"t", "dx", "dy", "phase", "momentum"}]} with
//! CGScrollPhase codes (128 may-begin, 1 began, 2 changed, 4 ended) and momentum codes (0 none);
//! `"line": true` marks a mouse-wheel event, its deltas in lines.
//! Output: one JSON object {"name", "samples": [[t, offset], ...]}; offsets are in points, negative
//! past the top, as AppKit's clip-view origin.

use rune::{Cx, El, Env, GesturePhase, Runtime, ScrollSpec, WheelEvent, col, el};

/// The list's size: 500 x 600 points, or `SCROLL_VIEW_H` points tall.
fn view_size() -> (f32, f32) {
    static H: std::sync::OnceLock<f32> = std::sync::OnceLock::new();
    (500.0, *H.get_or_init(|| std::env::var("SCROLL_VIEW_H").ok().and_then(|v| v.parse().ok()).unwrap_or(600.0)))
}

fn view(_: &(), _: &mut Cx<()>) -> El {
    col().size(view_size().0, view_size().1).child(
        col().key("list").size(view_size().0, view_size().1).scroll(ScrollSpec { stick_bottom: false }).child(el().w_full().h(28.0 * 1000.0)),
    )
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let g: serde_json::Value = serde_json::from_slice(&std::fs::read(&args[0]).expect("gesture file")).expect("json");
    let fps: f64 = args.get(1).and_then(|s| s.parse().ok()).unwrap_or(120.0);
    let dt = 1.0 / fps;
    let start = g["start"].as_f64().unwrap_or(0.0);
    let events = g["events"].as_array().expect("events");

    // SCROLL_PHYSICS=mac-list (ours, the default: a native macOS list's)|classic (the first fit)|
    // appkit (WebKit's model)|rune, then optional overrides of single values.
    use kit_core::backend::ScrollPhysics;
    let ours = !matches!(std::env::var("SCROLL_PHYSICS").as_deref(), Ok("appkit") | Ok("rune"));
    let mut p = match std::env::var("SCROLL_PHYSICS").as_deref() {
        Ok("appkit") => rune::ScrollPhysics::APPKIT,
        Ok("rune") => rune::ScrollPhysics::RUNE,
        Ok("classic") => kit_backend_rune::scroll_physics(ScrollPhysics::Classic),
        _ => kit_backend_rune::scroll_physics(ScrollPhysics::default()),
    };
    let num = |k: &str| std::env::var(k).ok().and_then(|v| v.parse::<f64>().ok());
    if let Some(v) = num("RUBBER_COEFF") { p.rubber_coeff = v; }
    if let Some(v) = num("RUBBER_DIM") { p.rubber_dim = v; }
    if let Some(v) = num("REBOUND_RATE") { p.rebound_rate = v; }
    if let Some(v) = num("REBOUND_CARRY") { p.rebound_carry = v as f32; }
    if let Some(v) = num("REBOUND_KICK") { p.rebound_kick = v != 0.0; }
    if let Some(v) = num("MOMENTUM_DECAY") { p.momentum_decay = v as f32; }
    if let Some(v) = num("RELEASE_GAIN") { p.release_gain = v as f32; }
    if let Some(v) = num("MAX_GLIDE_SPEED") { p.max_glide_speed = v as f32; }
    // RELEASE_AVERAGE=weight: the release as a weighted average of each movement's speed;
    // RELEASE_AVERAGE=0: least squares over the last 60 ms.
    if let Some(w) = num("RELEASE_AVERAGE") {
        p.release = if w > 0.0 { rune::Release::Average { weight: w as f32, min_gap: 0.002, reset: 0.2 } } else { rune::Release::LeastSquares };
    }
    // SCROLL_MODE=own (the default: the system's momentum dropped) or system-glide (the
    // system's momentum followed, with our stretch and return where it reaches an end).
    let system_glide = std::env::var("SCROLL_MODE").as_deref() == Ok("system-glide");
    p.system_momentum = system_glide;
    rune::set_scroll_physics(p);

    let mut rt = Runtime::new((), view, view_size(), Env::new(true, 2.0));
    rt.set_trackpad_momentum(true);
    if ours {
        rt.set_wheel_line(Some(kit_backend_rune::mac_wheel_line()));
        rt.set_wheel_glide(false);
    }
    rt.frame(0.0);
    rt.pointer_move(view_size().0 / 2.0, view_size().1 / 2.0);
    // The runtime's clock when the trace starts.
    let mut clock0 = 0.0;
    if start > 0.0 {
        rt.update(move |_, tx| tx.scroll_to_instant("list", 0.0, start as f32));
        for _ in 0..30 {
            rt.frame(dt);
            clock0 += dt;
        }
    }
    let offset = |rt: &Runtime<()>| rt.scroll_offset_f64("list").map(|o| o.1).unwrap_or(f64::NAN);

    // Events are posted 0.1 s into the trace, as the AppKit reference does.
    let lead = 0.1;
    let mut samples = vec![[0.0, offset(&rt)]];
    let (mut t, mut i) = (0.0f64, 0usize);
    let end = lead + events.last().and_then(|e| e["t"].as_f64()).unwrap_or(0.0) + 2.5;
    while t < end {
        t += dt;
        while i < events.len() && lead + events[i]["t"].as_f64().unwrap_or(0.0) <= t {
            let e = &events[i];
            i += 1;
            let dx = e["dx"].as_f64().unwrap_or(0.0) as f32;
            let dy = e["dy"].as_f64().unwrap_or(0.0) as f32;
            if e["line"].as_bool() == Some(true) {
                // A wheel notch: lines, made points as the window does (its line size).
                let line = rt.wheel_line().unwrap_or(40.0);
                let mut w = WheelEvent::new(dx * line, dy * line).at(view_size().0 / 2.0, view_size().1 / 2.0);
                w.notch = true;
                w.ticks = Some(dy);
                w.ticks_x = Some(dx);
                rt.wheel_event(w);
                continue;
            }
            let momentum = e["momentum"].as_i64().unwrap_or(0);
            if momentum != 0 {
                if !system_glide {
                    continue; // the system's momentum: dropped in our mode
                }
                // CGMomentumPhase: 1 begin, 2 continue, 3 end.
                let phase = match momentum {
                    1 => GesturePhase::Began,
                    3 => GesturePhase::Ended,
                    _ => GesturePhase::Moved,
                };
                // With the event's own time (the runtime's clock, which the frames advance): the
                // speed the glide arrives at an end with is measured between events, which would
                // otherwise be the frames they were fed at.
                let at = clock0 + lead + e["t"].as_f64().unwrap_or(0.0);
                rt.wheel_event(
                    WheelEvent::new(dx, dy).at(view_size().0 / 2.0, view_size().1 / 2.0).phase(phase).precise(true).momentum(true).time(Some(at)),
                );
                continue;
            }
            let phase = match e["phase"].as_i64().unwrap_or(0) {
                128 | 1 => GesturePhase::Began,
                4 | 8 => GesturePhase::Ended,
                _ => GesturePhase::Moved,
            };
            rt.wheel_event(WheelEvent::new(dx, dy).at(view_size().0 / 2.0, view_size().1 / 2.0).phase(phase).precise(true));
        }
        rt.frame(dt);
        samples.push([t, offset(&rt)]);
    }
    println!("{}", serde_json::json!({ "name": g["name"], "samples": samples }));
}
