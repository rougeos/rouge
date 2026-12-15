//! `AXI_MODE=scroll`: a trackpad gesture fed to NSH's own scroll handling inside the app, with
//! the list's offset sampled as the frames show it, for a curve next to the Rune job's
//! (`results/scroll/trace-*.json` there).
//!
//! The method is NSH's own test's (`crates/nsh-platform-macos/tests/native/momentum_bounce.rs`):
//! scroll `NSEvent`s built from `CGEvent`s (pixel units, the gesture and momentum phase fields
//! set, stamped with the current uptime) and handed to the view under the list's centre with
//! `scrollWheel:`, the run loop pumped between them; the offset is read through the layers
//! (where the list's content layer sits in the list's layer, the scroll's transform included).
//! Nothing is posted to the system: the events are objects handed to our own view.
//!
//! Two gestures, each from the top of the 1,000-row list (`DEMO_TAB=scroll`):
//! - `rune`: the Rune job's trace: a 120-pt finger pull past the top (12 events of 10 pt at
//!   120 Hz), then AppKit-style momentum, 11 pt per frame decaying by 0.95 per frame for 0.6 s.
//! - `nsh-flick`: NSH's own test's flick into the top: 300 pt down with the fingers, then 300 pt
//!   back up at 60 pt per event, and momentum at 40 pt per event for 150 events.
//!
//! Writes `<AXI_OUT>/trace-nsh-<gesture>.json` with frames `{t, ev, dy, offset}` (offset in
//! points, negative past the top, as Rune's).

use std::ffi::c_void;
use std::time::{Duration, Instant};

use objc2::{msg_send, rc::Retained, runtime::AnyObject};
use objc2_foundation::{NSPoint, NSRect};
use serde_json::{Value, json};

#[repr(C)]
#[derive(Clone, Copy)]
struct CGPoint {
    x: f64,
    y: f64,
}

#[link(name = "CoreGraphics", kind = "framework")]
unsafe extern "C" {
    fn CGEventCreateScrollWheelEvent2(source: *const c_void, units: u32, count: u32, w1: i32, w2: i32, w3: i32) -> *mut c_void;
    fn CGEventSetIntegerValueField(ev: *mut c_void, field: u32, value: i64);
    fn CGEventSetLocation(ev: *mut c_void, p: CGPoint);
    fn CGEventSetTimestamp(ev: *mut c_void, t: u64);
    fn CFRelease(p: *const c_void);
}

const SCROLL_PHASE: u32 = 99;
const MOMENTUM_PHASE: u32 = 123;

fn find_view(v: &AnyObject, id: &str) -> Option<Retained<AnyObject>> {
    let ident: Option<Retained<objc2_foundation::NSString>> = unsafe { msg_send![v, accessibilityIdentifier] };
    if ident.is_some_and(|s| s.to_string() == id) {
        return Some(unsafe { Retained::retain(v as *const _ as *mut AnyObject) }.unwrap());
    }
    let subs: Retained<objc2_foundation::NSArray<AnyObject>> = unsafe { msg_send![v, subviews] };
    subs.to_vec().iter().find_map(|s| find_view(s, id))
}

fn pump(ms: u64) {
    let deadline = Instant::now() + Duration::from_millis(ms);
    let cls = objc2::runtime::AnyClass::get(c"NSRunLoop").unwrap();
    let date_cls = objc2::runtime::AnyClass::get(c"NSDate").unwrap();
    while Instant::now() < deadline {
        let rl: Retained<AnyObject> = unsafe { msg_send![cls, currentRunLoop] };
        let d: Retained<AnyObject> = unsafe { msg_send![date_cls, dateWithTimeIntervalSinceNow: 0.001f64] };
        let _: () = unsafe { msg_send![&*rl, runUntilDate: &*d] };
    }
}

fn uptime() -> f64 {
    let cls = objc2::runtime::AnyClass::get(c"NSProcessInfo").unwrap();
    let p: Retained<AnyObject> = unsafe { msg_send![cls, processInfo] };
    unsafe { msg_send![&*p, systemUptime] }
}

struct Rig {
    root: Retained<AnyObject>,
    window: Retained<AnyObject>,
    list: Retained<AnyObject>,
    content: Retained<AnyObject>,
    at: CGPoint,
    rest: f64,
    sign: f64,
}

impl Rig {
    fn shown(&self) -> f64 {
        let ll: Retained<AnyObject> = unsafe { msg_send![&*self.list, layer] };
        let cl: Retained<AnyObject> = unsafe { msg_send![&*self.content, layer] };
        let p: NSPoint = unsafe { msg_send![&*cl, convertPoint: NSPoint::new(0.0, 0.0), toLayer: &*ll] };
        p.y
    }

    /// The offset as Rune's trace has it: 0 at the top, negative past it.
    fn offset(&self) -> f64 {
        self.sign * (self.shown() - self.rest)
    }

    /// `dy`: content up (scrolling down the list) is positive, as NSH's test has it.
    fn send(&self, dy: i32, phase: i64, momentum: i64) {
        unsafe {
            let ev = CGEventCreateScrollWheelEvent2(std::ptr::null(), 0, 2, -dy, 0, 0);
            if ev.is_null() {
                return;
            }
            CGEventSetLocation(ev, self.at);
            if phase != 0 {
                CGEventSetIntegerValueField(ev, SCROLL_PHASE, phase);
            }
            if momentum != 0 {
                CGEventSetIntegerValueField(ev, MOMENTUM_PHASE, momentum);
            }
            CGEventSetTimestamp(ev, (uptime() * 1e9) as u64);
            let cls = objc2::runtime::AnyClass::get(c"NSEvent").unwrap();
            let ns: Option<Retained<AnyObject>> = msg_send![cls, eventWithCGEvent: ev];
            CFRelease(ev);
            if let Some(ns) = ns {
                // As NSH's test: the fingers' events through the window, the momentum's to the
                // view (AppKit drops synthesized momentum events at the window).
                if momentum == 0 {
                    let _: () = msg_send![&*self.window, sendEvent: &*ns];
                } else {
                    let _: () = msg_send![&*self.root, scrollWheel: &*ns];
                }
            }
        }
    }
}

fn rig(window: &AnyObject, id: &str) -> Result<Rig, String> {
    let cv: Retained<AnyObject> = unsafe { msg_send![window, contentView] };
    let list = find_view(&cv, id).ok_or("no list")?;
    let subs: Retained<objc2_foundation::NSArray<AnyObject>> = unsafe { msg_send![&*list, subviews] };
    let content = subs.to_vec().into_iter().next().ok_or("no content")?;
    let b: NSRect = unsafe { msg_send![&*list, bounds] };
    let centre = NSPoint::new(b.origin.x + b.size.width / 2.0, b.origin.y + b.size.height / 2.0);
    let in_window: NSPoint = unsafe { msg_send![&*list, convertPoint: centre, toView: std::ptr::null::<AnyObject>()] };
    let outer: Option<Retained<AnyObject>> = unsafe { msg_send![&*cv, superview] };
    let p = match &outer {
        Some(o) => unsafe { msg_send![&**o, convertPoint: in_window, fromView: std::ptr::null::<AnyObject>()] },
        None => in_window,
    };
    let root: Option<Retained<AnyObject>> = unsafe { msg_send![&*cv, hitTest: p] };
    let root = root.ok_or("no view under the list's centre")?;
    // A window-less event's locationInWindow is its screen point (y up from the primary
    // display's bottom): NSH's test places it at the window point the same way.
    let screens: Retained<objc2_foundation::NSArray<AnyObject>> =
        unsafe { msg_send![objc2::runtime::AnyClass::get(c"NSScreen").unwrap(), screens] };
    let main_h = screens.to_vec().first().map_or(0.0, |s| {
        let f: NSRect = unsafe { msg_send![&**s, frame] };
        f.size.height
    });
    let at = CGPoint { x: in_window.x, y: main_h - in_window.y };
    let window = unsafe { Retained::retain(window as *const _ as *mut AnyObject) }.unwrap();
    let mut r = Rig { root, window, list, content, at, rest: 0.0, sign: 1.0 };
    r.rest = r.shown();
    // Which way is "down the list" along the layers' y: scroll 50 pt down with the fingers.
    r.send(0, 1, 0);
    for _ in 0..5 {
        r.send(10, 2, 0);
        pump(8);
    }
    r.send(0, 4, 0);
    pump(400);
    let moved = r.shown() - r.rest;
    // Back to the top.
    r.send(0, 1, 0);
    for _ in 0..5 {
        r.send(-10, 2, 0);
        pump(8);
    }
    r.send(0, 4, 0);
    pump(1200);
    r.rest = r.shown();
    r.sign = if moved < 0.0 { -1.0 } else { 1.0 };
    if moved.abs() < 1.0 {
        let bounds: NSRect = unsafe { msg_send![&*r.list, bounds] };
        return Err(format!(
            "the list did not move with the fingers (moved {moved} pt): root {} list {} content {} bounds y {} at {},{}",
            r.root.class().name().to_string_lossy(),
            r.list.class().name().to_string_lossy(),
            r.content.class().name().to_string_lossy(),
            bounds.origin.y, r.at.x, r.at.y
        ));
    }
    Ok(r)
}

/// One gesture: `(dy, phase, momentum)` events at 120 Hz, then frames until `total` seconds.
fn trace(r: &Rig, events: &[(i32, i64, i64)], total: f64) -> Value {
    let frame = 1.0 / 120.0;
    let t0 = Instant::now();
    let mut frames = vec![];
    let mut i = 0;
    loop {
        let t = t0.elapsed().as_secs_f64();
        if t > total {
            break;
        }
        let (ev, dy) = if let Some(&(dy, ph, mo)) = events.get(i) {
            r.send(dy, ph, mo);
            i += 1;
            let name = match (ph, mo) {
                (1, _) => "began",
                (2, _) => "changed",
                (4, _) => "ended",
                (_, 1) => "momentum-began",
                (_, 2) => "momentum",
                (_, 3) => "momentum-ended",
                _ => "?",
            };
            (json!(name), json!(-dy))
        } else {
            (Value::Null, Value::Null)
        };
        let next = t0 + Duration::from_secs_f64((frames.len() + 1) as f64 * frame);
        let now = Instant::now();
        if next > now {
            pump((next - now).as_millis() as u64);
        }
        frames.push(json!({"t": (t * 10000.0).round() / 10000.0, "ev": ev, "dy": dy, "offset": (r.offset() * 100.0).round() / 100.0}));
    }
    json!(frames)
}

pub fn run(window: &AnyObject, out: &std::path::Path) -> Value {
    let r = match rig(window, "scroll-list") {
        Ok(r) => r,
        Err(e) => return json!({"error": e}),
    };
    // Rune's trace: a 120-pt pull past the top, then momentum 11 pt per frame x 0.95 for 0.6 s.
    let mut rune = vec![(0, 1, 0)];
    rune.extend(std::iter::repeat_n((-10, 2, 0), 12));
    rune.push((0, 4, 0));
    let n = (0.6f64 * 120.0) as i32;
    for k in 0..n {
        let dy = -(11.0 * 0.95f64.powi(k)).round() as i32;
        rune.push((dy, 0, if k == 0 { 1 } else { 2 }));
    }
    rune.push((0, 0, 3));
    let a = trace(&r, &rune, 1.5);
    pump(1500);
    // NSH's own test's flick into the top: 300 pt down first, then the flick back up.
    let mut down = vec![(0, 1, 0)];
    down.extend(std::iter::repeat_n((20, 2, 0), 15));
    down.push((0, 4, 0));
    let _ = trace(&r, &down, 0.6);
    pump(600);
    let mut flick = vec![(0, 1, 0)];
    flick.extend(std::iter::repeat_n((-60, 2, 0), 5));
    flick.push((0, 4, 0));
    flick.push((-40, 0, 1));
    flick.extend(std::iter::repeat_n((-40, 0, 2), 150));
    flick.push((0, 0, 3));
    let b = trace(&r, &flick, 2.0);
    let notes = "In-process: CGEvent-built scroll NSEvents handed to the view under the list with scrollWheel:, as NSH's own momentum_bounce test does; offset read through the layers. Rune's trace ran on a virtual 120 Hz clock; this one on the real clock at about 120 Hz.";
    for (name, frames) in [("rune", &a), ("nsh-flick", &b)] {
        let doc = json!({"mode": format!("nsh-{name}"), "notes": notes, "frames": frames});
        let _ = std::fs::write(out.join(format!("trace-nsh-{name}.json")), serde_json::to_string_pretty(&doc).unwrap());
    }
    let summary = |f: &Value| {
        let offs: Vec<f64> = f.as_array().unwrap().iter().filter_map(|x| x["offset"].as_f64()).collect();
        let min = offs.iter().cloned().fold(0.0, f64::min);
        json!({"frames": offs.len(), "most_past_top": min, "last": offs.last()})
    };
    json!({"rune": summary(&a), "nsh-flick": summary(&b), "sign": r.sign})
}
