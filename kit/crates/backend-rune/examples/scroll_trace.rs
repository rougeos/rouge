//! Feeds a scripted trackpad gesture to the renderer headless (no window) and prints the scroll
//! offset every frame, as the macOS pure-renderer mode would see it: finger phases go in, the
//! system's momentum events are dropped (crates/backend-rune/src/platform.rs), and the renderer's
//! own glide and elastic edges do the rest. Used to compare our scrolling physics with traces
//! recorded from AppKit (docs/scrolling.md).
//!
//!   cargo run --release -p kit-backend-rune --example scroll_trace -- GESTURE.json [FPS]
//!
//! GESTURE.json: {"name", "start": offset, "events": [{"t", "dx", "dy", "phase", "momentum"}]} with
//! CGScrollPhase codes (128 may-begin, 1 began, 2 changed, 4 ended) and momentum codes (0 none);
//! `"line": true` marks a mouse-wheel event, its deltas in lines.
//! Output: one JSON object {"name", "samples": [[t, offset], ...]}; offsets are in points, negative
//! past the top, as AppKit's clip-view origin.
//!
//! `"layout": "both"` scrolls a grid both ways instead (600 x 500 points over 4,000 x 4,000, as
//! the AppKit reference's `--both`), with `"panning": "free"` or `"locked"`; `"start"` is then
//! [x, y] and each sample [t, x, y]. `"view": [w, h]` and `"content": [w, h]` change the grid's
//! sizes (a content smaller than the view on an axis: the canvas's stage with a small entry).
//! An event `{"t", "content": [w, h]}` gives the content a new size there, `{"t", "view": [w, h]}`
//! the view (a window resized).
//!
//! `"layout": "snap"` makes the list's rows 100 points tall, each a snap point (mandatory, at its
//! start). `"reduced": true` asks for reduced motion through the hook the renderer reads for the
//! system's setting (`Cx::reduced_motion`). An event `{"t", "scroll_to": y, "glide_ms": ms}` is a
//! scroll asked by code, a glide of that length (T469).

use rune::{Cx, El, Env, GesturePhase, Runtime, ScrollSnapAlign, ScrollSnapType, ScrollSpec, WheelEvent, col, el};

/// The list's size: 500 x 600 points, or `SCROLL_VIEW_H` points tall.
fn view_size() -> (f32, f32) {
    static H: std::sync::OnceLock<f32> = std::sync::OnceLock::new();
    (500.0, *H.get_or_init(|| std::env::var("SCROLL_VIEW_H").ok().and_then(|v| v.parse().ok()).unwrap_or(600.0)))
}

/// The gesture's layout: a vertical list, or a grid that scrolls both ways (`Some(free)`).
static BOTH: std::sync::OnceLock<Option<bool>> = std::sync::OnceLock::new();
/// A list of snap points (`"layout": "snap"`), and reduced motion asked for (`"reduced"`).
static SNAP: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
static REDUCED: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
/// The two-way grid's view and content sizes at the start.
static GRID: std::sync::OnceLock<((f32, f32), (f32, f32))> = std::sync::OnceLock::new();
/// The two-way grid's view and content sizes now.
type Sizes = ((f32, f32), (f32, f32));

fn view(sizes: &Sizes, cx: &mut Cx<Sizes>) -> El {
    if REDUCED.get().copied().unwrap_or(false) {
        cx.reduced_motion(true);
    }
    if SNAP.get().copied().unwrap_or(false) {
        let mut list = col().key("list").size(view_size().0, view_size().1).scroll(ScrollSpec { stick_bottom: false })
            .scroll_snap_type(ScrollSnapType::y_mandatory());
        for _ in 0..280 {
            list = list.child(el().w_full().h(100.0).scroll_snap_align(ScrollSnapAlign::Start));
        }
        return col().size(view_size().0, view_size().1).child(list);
    }
    if let Some(free) = BOTH.get().copied().flatten() {
        let (v, content) = *sizes;
        return col().size(v.0, v.1).child(
            col().key("list").size(v.0, v.1).scroll_xy().free_pan(free).child(el().size(content.0, content.1)),
        );
    }
    col().size(view_size().0, view_size().1).child(
        col().key("list").size(view_size().0, view_size().1).scroll(ScrollSpec { stick_bottom: false }).child(el().w_full().h(28.0 * 1000.0)),
    )
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let g: serde_json::Value = serde_json::from_slice(&std::fs::read(&args[0]).expect("gesture file")).expect("json");
    let fps: f64 = args.get(1).and_then(|s| s.parse().ok()).unwrap_or(120.0);
    let dt = 1.0 / fps;
    let both = (g["layout"].as_str() == Some("both")).then(|| g["panning"].as_str() == Some("free"));
    BOTH.set(both).ok();
    SNAP.set(g["layout"].as_str() == Some("snap")).ok();
    REDUCED.set(g["reduced"].as_bool() == Some(true)).ok();
    let pair = |k: &str, d: (f32, f32)| match &g[k] {
        serde_json::Value::Array(a) => (a[0].as_f64().unwrap_or(d.0 as f64) as f32, a[1].as_f64().unwrap_or(d.1 as f64) as f32),
        _ => d,
    };
    GRID.set((pair("view", (600.0, 500.0)), pair("content", (4000.0, 4000.0)))).ok();
    let grid = *GRID.get().expect("grid");
    let (start_x, start) = match &g["start"] {
        serde_json::Value::Array(a) => (a[0].as_f64().unwrap_or(0.0), a[1].as_f64().unwrap_or(0.0)),
        v => (0.0, v.as_f64().unwrap_or(0.0)),
    };
    let size = if both.is_some() { grid.0 } else { view_size() };
    let events = g["events"].as_array().expect("events");

    // SCROLL_PHYSICS=mac-list (ours, the default: a native macOS list's)|appkit (WebKit's
    // model)|rune, then optional overrides of single values.
    let ours = !matches!(std::env::var("SCROLL_PHYSICS").as_deref(), Ok("appkit") | Ok("rune"));
    let mut p = match std::env::var("SCROLL_PHYSICS").as_deref() {
        Ok("appkit") => rune::ScrollPhysics::APPKIT,
        Ok("rune") => rune::ScrollPhysics::RUNE,
        _ => kit_backend_rune::scroll_physics(kit_core::backend::ScrollPhysics::default()),
    };
    // SCROLL_LAUNCH=chosen|native: how a flick's glide starts under our physics (unset: the
    // default, GlideLaunch::default()).
    if let (true, Ok(l)) = (ours, std::env::var("SCROLL_LAUNCH")) {
        let launch = kit_core::backend::GlideLaunch::parse(&l).expect("SCROLL_LAUNCH: chosen or native");
        p = kit_backend_rune::with_launch(p, launch);
    }
    // SCROLL_LIFT=native|earlier: how much of the fingers' speed a lift past an end carries into
    // the return under our physics (unset: the default, LiftReturn::default()).
    if let (true, Ok(l)) = (ours, std::env::var("SCROLL_LIFT")) {
        let lift = kit_core::backend::LiftReturn::parse(&l).expect("SCROLL_LIFT: native or earlier");
        p = kit_backend_rune::with_lift(p, lift);
    }
    let num = |k: &str| std::env::var(k).ok().and_then(|v| v.parse::<f64>().ok());
    if let Some(v) = num("RUBBER_COEFF") { p.rubber_coeff = v; }
    if let Some(v) = num("RUBBER_DIM") { p.rubber_dim = v; }
    if let Some(v) = num("REBOUND_RATE") { p.rebound_rate = v; }
    if let Some(v) = num("REBOUND_CARRY") { p.rebound_carry = v as f32; }
    if let Some(v) = num("LIFT_CARRY") { p.lift_carry = v as f32; }
    if let Some(v) = num("REBOUND_KICK") { p.rebound_kick = v != 0.0; }
    if let Some(v) = num("MOMENTUM_DECAY") { p.momentum_decay = v as f32; }
    if let Some(v) = num("MAX_GLIDE_SPEED") { p.max_glide_speed = v as f32; }
    // RELEASE_AVERAGE=weight: the release as a weighted average of each movement's speed;
    // RELEASE_AVERAGE=0: least squares over the last 60 ms.
    if let Some(w) = num("RELEASE_AVERAGE") {
        p.release = if w > 0.0 { rune::Release::Average { weight: w as f32, min_gap: 0.002, reset: 0.2 } } else { rune::Release::LeastSquares };
    }
    rune::set_scroll_physics(p);

    let mut rt = Runtime::new(grid, view, size, Env::new(true, 2.0));
    rt.set_trackpad_momentum(true);
    if ours {
        rt.set_wheel_line(Some(kit_backend_rune::mac_wheel_line()));
        rt.set_wheel_glide(false);
    }
    rt.frame(0.0);
    let (cx, cy) = (size.0 / 2.0, size.1 / 2.0);
    rt.pointer_move(cx, cy);
    if start > 0.0 || start_x > 0.0 {
        rt.update(move |_, tx| tx.scroll_to_instant("list", start_x as f32, start as f32));
        for _ in 0..30 {
            rt.frame(dt);
        }
    }
    let offset = |rt: &Runtime<Sizes>| rt.scroll_offset_f64("list").map(|o| o.1).unwrap_or(f64::NAN);
    let sample = |t: f64, rt: &Runtime<Sizes>| match (both, rt.scroll_offset_f64("list")) {
        (Some(_), Some(o)) => vec![t, o.0, o.1],
        (Some(_), None) => vec![t, f64::NAN, f64::NAN],
        (None, _) => vec![t, offset(rt)],
    };

    // Events are posted 0.1 s into the trace, as the AppKit reference does.
    let lead = 0.1;
    let mut samples = vec![sample(0.0, &rt)];
    let (mut t, mut i) = (0.0f64, 0usize);
    let end = lead + events.last().and_then(|e| e["t"].as_f64()).unwrap_or(0.0) + 2.5;
    while t < end {
        t += dt;
        while i < events.len() && lead + events[i]["t"].as_f64().unwrap_or(0.0) <= t {
            let e = &events[i];
            i += 1;
            let size_of = |k: &str| e[k].as_array().map(|r| (r[0].as_f64().unwrap_or(0.0) as f32, r[1].as_f64().unwrap_or(0.0) as f32));
            if let Some(c) = size_of("content") {
                rt.update(move |s, _| s.1 = c);
                continue;
            }
            if let Some(y) = e["scroll_to"].as_f64() {
                let ms = e["glide_ms"].as_f64().unwrap_or(300.0) as f32;
                let glide = rune::ScrollGlide::new().spring(rune::Spring::new(ms / 1000.0, 0.0)).pre_jump(false);
                rt.update(move |_, tx| tx.scroll_to_glide("list", 0.0, y as f32, glide));
                continue;
            }
            if let Some(v) = size_of("view") {
                rt.set_viewport(v, 2.0);
                rt.update(move |s, _| s.0 = v);
                continue;
            }
            let dx = e["dx"].as_f64().unwrap_or(0.0) as f32;
            let dy = e["dy"].as_f64().unwrap_or(0.0) as f32;
            if e["line"].as_bool() == Some(true) {
                // A wheel notch: lines, made points as the window does (its line size).
                let line = rt.wheel_line().unwrap_or(40.0);
                let mut w = WheelEvent::new(dx * line, dy * line).at(cx, cy);
                w.notch = true;
                w.ticks = Some(dy);
                w.ticks_x = Some(dx);
                rt.wheel_event(w);
                continue;
            }
            if e["momentum"].as_i64().unwrap_or(0) != 0 {
                continue; // the system's momentum: dropped, as the window drops it
            }
            let phase = match e["phase"].as_i64().unwrap_or(0) {
                128 | 1 => GesturePhase::Began,
                4 | 8 => GesturePhase::Ended,
                _ => GesturePhase::Moved,
            };
            rt.wheel_event(WheelEvent::new(dx, dy).at(cx, cy).phase(phase).precise(true));
        }
        rt.frame(dt);
        samples.push(sample(t, &rt));
    }
    println!("{}", serde_json::json!({ "name": g["name"], "samples": samples }));
}
