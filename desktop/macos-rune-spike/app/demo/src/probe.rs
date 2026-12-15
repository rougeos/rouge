//! Measurement and test hooks that run inside the app, so nothing is sent to the desktop:
//!
//! - `DEMO_FRAMES=FILE`: one JSON line per frame Rune reports (`App::on_frame_encoded`), with the
//!   process CPU time (getrusage) at that moment, plus `mark` lines for timed changes.
//! - `DEMO_AUTO=spring|rows|layout`: timed state changes for the frame-rate and CPU measurements.
//! - `DEMO_SELFTEST=DIR` (macOS): a scripted run that switches tabs, dumps the accessibility tree
//!   of the app's own window, drives the hosted AppKit fields through the same entry points the
//!   system's text input uses (`insertText:`, `doCommandBySelector:`), sends Tab key events to our
//!   own window object only (`-[NSWindow sendEvent:]`, never to the desktop), calls accessibility
//!   actions in-process, records the hosted views' geometry during motion, then quits.

use std::cell::RefCell;
use std::fs::File;
use std::io::Write;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use rune::Tx;
use serde_json::{Value, json};

use crate::{State, model};

#[derive(Default)]
pub struct Probe {
    pub auto: Option<String>,
    pub next_auto: f64,
    pub flips: u64,
    pub step: usize,
    pub next_at: f64,
    pub results: Vec<Value>,
    pub data: Value,
}

thread_local! {
    static FRAMES: RefCell<Option<File>> = const { RefCell::new(None) };
    static FIRST: RefCell<bool> = const { RefCell::new(true) };
}

pub fn cpu_us() -> u64 {
    let mut ru: libc::rusage = unsafe { std::mem::zeroed() };
    unsafe { libc::getrusage(libc::RUSAGE_SELF, &mut ru) };
    let tv = |t: libc::timeval| t.tv_sec as u64 * 1_000_000 + t.tv_usec as u64;
    tv(ru.ru_utime) + tv(ru.ru_stime)
}

fn epoch() -> f64 { SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs_f64()).unwrap_or(0.0) }

pub fn mark(what: &str) {
    FRAMES.with(|f| if let Some(f) = f.borrow_mut().as_mut() {
        let _ = writeln!(f, "{}", json!({"mark": what, "epoch": epoch(), "cpu_us": cpu_us()}));
    });
}

pub fn on_frame(fe: &rune::FrameEncoded) {
    FRAMES.with(|f| {
        let mut f = f.borrow_mut();
        if f.is_none() {
            if let Some(p) = std::env::var_os("DEMO_FRAMES") { *f = File::create(p).ok() }
        }
        let Some(f) = f.as_mut() else { return };
        let first = FIRST.with(|x| x.replace(false));
        let _ = writeln!(f, "{}", json!({
            "seq": fe.seq(), "outcome": format!("{:?}", fe.outcome()), "update_ms": fe.update_ms(), "encode_ms": fe.encode_ms(),
            "hz": fe.refresh_hz(), "epoch": epoch(), "cpu_us": cpu_us(), "first": first,
        }));
    });
}

pub fn setup(s: &mut State, _waker: rune::Waker) {
    s.probe.auto = std::env::var("DEMO_AUTO").ok();
}

pub fn poll(s: &mut State, now: f64, tx: &mut Tx) -> bool {
    let mut changed = false;
    if let Some(a) = s.probe.auto.clone() {
        if now >= s.probe.next_auto {
            let period = std::env::var("DEMO_AUTO_PERIOD").ok().and_then(|v| v.parse().ok()).unwrap_or(1.5);
            if s.probe.next_auto > 0.0 {
                s.probe.flips += 1;
                match a.as_str() {
                    "spring" => { mark("spring"); s.vis.wide = !s.vis.wide; changed = true }
                    "layout" => { mark("layout"); s.vis.order.rotate_left(2); changed = true }
                    "rows" => {
                        // One-row change in the task list: toggle one task's done flag in SQLite.
                        let id = s.tasks.rows().get(((s.probe.flips * 37) % s.tasks.rows().len().max(1) as u64) as usize).map(|t| (t.id, t.done));
                        if let Some((id, done)) = id { mark("row"); model::set_done(&s.db, id, !done); s.sync(); changed = true }
                    }
                    "native-probe" => { mark("native-probe"); s.ns.wide = !s.ns.wide; changed = true }
                    _ => {}
                }
            }
            s.probe.next_auto = now + period;
        }
        tx.wake_after(Duration::from_secs_f64((s.probe.next_auto - now).max(0.01)));
    }
    #[cfg(target_os = "macos")]
    if let Some(dir) = std::env::var_os("DEMO_SELFTEST") {
        changed |= selftest::step(s, now, tx, std::path::Path::new(&dir));
    }
    changed
}

#[cfg(target_os = "macos")]
mod selftest {
    use super::*;
    use crate::nativeui::*;
    use objc2::rc::Retained;
    use objc2::runtime::AnyObject;
    use objc2::{MainThreadMarker, msg_send, sel};
    use objc2_app_kit::{NSApplication, NSView};
    use objc2_foundation::{NSRange, NSString};
    use std::path::Path;

    type StepFn = fn(&mut State, &mut Tx, &Path) -> Value;

    fn app() -> Retained<NSApplication> { NSApplication::sharedApplication(MainThreadMarker::new().unwrap()) }
    fn app_obj() -> Retained<AnyObject> { unsafe { Retained::cast_unchecked(app()) } }

    fn set_tab(s: &mut State, tab: &str) { model::set_tab(&s.db, tab); s.sync(); }

    fn dump(name: &str, dir: &Path) -> Value {
        let root = app_obj();
        let t0 = std::time::Instant::now();
        let tree = axdump::app_tree(&root, 60, 80);
        let ms = t0.elapsed().as_secs_f64() * 1000.0;
        let mut outline = String::new();
        axdump::outline(&tree, 0, &mut outline);
        let _ = std::fs::write(dir.join(format!("ax-{name}.json")), serde_json::to_string_pretty(&tree).unwrap());
        let _ = std::fs::write(dir.join(format!("ax-{name}.txt")), &outline);
        let wins: Vec<Value> = app().windows().iter().map(|w| json!({"class": axdump::class_name(&w), "visible": w.isVisible(),
            "title": w.title().to_string(), "ax_role": axdump::attr_string(&w, "AXRole")})).collect();
        json!({"dump": name, "lines": outline.lines().count(), "ms": ms, "windows": wins})
    }

    fn debug_ak() -> Value {
        let Some(w) = window() else { return json!("no window") };
        let cv = w.contentView().unwrap();
        let kids: Option<Retained<objc2_foundation::NSArray<AnyObject>>> = unsafe { msg_send![&*cv, accessibilityChildren] };
        let kids: Vec<Retained<AnyObject>> = kids.map(|k| k.iter().collect()).unwrap_or_default();
        let desc = |o: &AnyObject| {
            let role: Option<Retained<NSString>> = axdump::guarded(|| unsafe { msg_send![o, accessibilityRole] }).flatten();
            let ch: Option<Retained<objc2_foundation::NSArray<AnyObject>>> = axdump::guarded(|| unsafe { msg_send![o, accessibilityChildren] }).flatten();
            json!({"class": axdump::class_name(o), "new_role": role.map(|r| r.to_string()), "new_children": ch.map(|c| c.len()),
                   "old_role": axdump::attr_string(o, "AXRole"), "old_attrs": axdump::names(o, "attrs").len(), "old_children": axdump::children(o).len()})
        };
        json!({"content_view": axdump::class_name(&cv), "kids": kids.iter().map(|k| desc(k)).collect::<Vec<_>>(),
               "first_grandkids": kids.first().map(|k| { let ch: Option<Retained<objc2_foundation::NSArray<AnyObject>>> = unsafe { msg_send![&**k, accessibilityChildren] }; ch.map(|c| c.iter().take(5).map(|g| desc(&g)).collect::<Vec<_>>()) })})
    }

    fn find(id: &str) -> Option<Retained<AnyObject>> { axdump::find_in_windows(&app_obj(), id) }

    fn focused_desc() -> Value {
        let f = axdump::attr(&app_obj(), "AXFocusedUIElement");
        match f {
            Some(e) => json!({"role": axdump::attr_string(&e, "AXRole"), "id": axdump::attr_string(&e, "AXIdentifier"),
                "desc": axdump::attr_string(&e, "AXDescription"), "class": axdump::class_name(&e)}),
            None => Value::Null,
        }
    }

    fn window() -> Option<Retained<objc2_app_kit::NSWindow>> {
        let a = app();
        let ws = a.windows();
        ws.iter().find(|w| w.isVisible())
    }

    /// A Tab key event delivered to our own window object (never posted to the system).
    fn send_tab(shift: bool) -> bool {
        let Some(w) = window() else { return false };
        unsafe {
            let chars = NSString::from_str(if shift { "\u{19}" } else { "\t" });
            let flags: usize = if shift { 1 << 17 } else { 0 };
            let num: isize = w.windowNumber();
            for ty in [10usize, 11usize] { // NSEventTypeKeyDown, KeyUp
                let ev: Option<Retained<AnyObject>> = msg_send![objc2::class!(NSEvent), keyEventWithType: ty, location: objc2_foundation::NSPoint::new(0.0, 0.0),
                    modifierFlags: flags, timestamp: 0.0f64, windowNumber: num, context: std::ptr::null::<AnyObject>(),
                    characters: &*chars, charactersIgnoringModifiers: &*chars, isARepeat: false, keyCode: 48u16];
                if let Some(ev) = ev { let _: () = msg_send![&*w, sendEvent: &*ev]; }
            }
        }
        true
    }

    fn editor_of(n: &NText) -> Option<Retained<AnyObject>> {
        if let Some(tv) = n.text_view() { return Some(unsafe { Retained::cast_unchecked(tv) }) }
        let f = n.text_field()?;
        unsafe { msg_send![&*f, currentEditor] }
    }

    fn ins(n: &NText, text: &str) {
        if let Some(ed) = editor_of(n) {
            unsafe {
                let len: usize = { let s: Retained<NSString> = msg_send![&*ed, string]; s.length() };
                let _: () = msg_send![&*ed, setSelectedRange: NSRange::new(0, len)];
                let _: () = msg_send![&*ed, insertText: &*NSString::from_str(text), replacementRange: NSRange::new(usize::MAX as isize as usize, 0)];
            }
        }
    }

    fn host_geometry(n: &objc2::rc::Retained<NSView>) -> Value {
        // The hosted view's container (Rune's RuneNativeViewHost) and the clip view above it.
        let mut out = vec![];
        let mut v = unsafe { n.superview() };
        for _ in 0..3 {
            let Some(cur) = v else { break };
            let r = cur.convertRect_toView(cur.bounds(), None);
            let (alpha, hidden, mask, opacity): (f64, bool, bool, f32) = unsafe {
                let layer: Option<Retained<AnyObject>> = msg_send![&*cur, layer];
                let (m, o) = match &layer { Some(l) => { let m: Option<Retained<AnyObject>> = msg_send![&**l, mask]; let o: f32 = msg_send![&**l, opacity]; (m.is_some(), o) } None => (false, 1.0) };
                (msg_send![&*cur, alphaValue], msg_send![&*cur, isHidden], m, o)
            };
            out.push(json!({"class": axdump::class_name(&cur), "frame_in_window": [r.origin.x, r.origin.y, r.size.width, r.size.height],
                "alpha": alpha, "hidden": hidden, "layer_mask": mask, "layer_opacity": opacity}));
            v = unsafe { cur.superview() };
        }
        json!(out)
    }

    fn ax_frame(id: &str) -> Value {
        match find(id) {
            Some(e) => json!({"pos": axdump::attr(&e, "AXPosition").map(|v| axdump::describe(&v, 1)), "size": axdump::attr(&e, "AXSize").map(|v| axdump::describe(&v, 1)),
                "frame": axdump::attr(&e, "AXFrame").map(|v| axdump::describe(&v, 1))}),
            None => Value::Null,
        }
    }

    fn tv_text(n: &NText) -> String {
        if let Some(tv) = n.text_view() { return tv.string().to_string() }
        n.text_field().map(|f| f.stringValue().to_string()).unwrap_or_default()
    }

    fn native_sel(n: &NText) -> Value {
        editor_of(n).map(|ed| { let r: NSRange = unsafe { msg_send![&*ed, selectedRange] }; json!([r.location, r.length]) }).unwrap_or(Value::Null)
    }

    const STEPS: &[(&str, f64, StepFn)] = &[
        // Hosted AppKit views are placed only on presented frames, and a covered window presents
        // none; so the window is ordered to the front without activating the app (keyboard focus
        // stays where it is). Visible on the screen for the length of the test.
        ("start", 1.5, |_, _, _| {
            let mut visible = vec![];
            for w in app().windows().iter() {
                if w.isVisible() {
                    let before = w.occlusionState().0;
                    // Floating level only while the self-test runs (about a minute), so the
                    // window is drawn even when other apps' windows cover it; never activated.
                    if std::env::var("DEMO_SELFTEST_FLOAT").is_ok_and(|v| v == "1") { w.setLevel(3) }
                    w.orderFrontRegardless();
                    visible.push(json!({"occlusion_before": before, "on_active_space": w.isOnActiveSpace(), "screen": w.screen().is_some()}));
                }
            }
            json!({"ok": true, "windows": visible, "app_active": app().isActive()})
        }),
        ("occlusion", 0.3, |_, _, _| {
            // NSWindowOcclusionStateVisible = 2: some part of the window is visible.
            let w: Vec<Value> = app().windows().iter().filter(|w| w.isVisible()).map(|w| json!({"occlusion": w.occlusionState().0, "level": w.level()})).collect();
            json!({"windows": w})
        }),
        ("debug-ak-1", 0.5, |_, _, _| debug_ak()),
        ("debug-ak-2", 0.5, |_, _, _| debug_ak()),
        // Accessibility dumps of every screen.
        ("tab-basics", 0.8, |s, _, _| { set_tab(s, "basics"); json!({}) }),
        ("dump-basics", 0.2, |_, _, d| dump("basics", d)),
        ("tab-tasks", 0.8, |s, _, _| { s.ns.native_tasks = false; let id = s.tasks.rows().first().map(|t| t.id); model::select_task(&s.db, id); set_tab(s, "tasks"); json!({}) }),
        ("dump-tasks-rune", 0.2, |_, _, d| dump("tasks-rune-fields", d)),
        ("tasks-native", 0.8, |s, _, _| { s.ns.native_tasks = true; json!({}) }),
        ("dump-tasks-native", 0.2, |_, _, d| dump("tasks-native-fields", d)),
        ("tab-big", 0.8, |s, _, _| { set_tab(s, "big"); json!({}) }),
        ("dump-big", 0.2, |_, _, d| dump("big-list", d)),
        ("tab-visual", 0.8, |s, _, _| { set_tab(s, "visual"); json!({}) }),
        ("dump-visual", 0.2, |_, _, d| dump("visual", d)),
        ("tab-text", 0.8, |s, _, _| { set_tab(s, "text"); json!({}) }),
        ("dump-text", 0.2, |_, _, d| dump("text", d)),
        ("tab-controls", 0.8, |s, _, _| { set_tab(s, "controls"); json!({}) }),
        ("dump-controls", 0.2, |_, _, d| dump("controls", d)),
        // Text fields: native to state, state to native, Return, Tab.
        ("text-again", 0.8, |s, _, _| { set_tab(s, "text"); json!({}) }),
        ("focus-native-single", 0.3, |s, _, _| { let ok = s.nat.single.as_ref().map(|n| n.focus()); json!({"made_first_responder": ok}) }),
        ("check-focus", 0.1, |s, tx, _| json!({"ns_focus": s.ns.focus, "rune_focused": tx.focused(), "ax_focused": focused_desc()})),
        ("type-native", 0.3, |s, _, _| { if let Some(n) = &s.nat.single { ins(n, "Hello") } json!({}) }),
        ("check-type", 0.1, |s, _, _| json!({"state_text": s.ns.single.text, "state_sel": [s.ns.single.anchor, s.ns.single.focus], "pass": s.ns.single.text == "Hello" && s.ns.single.focus == 5})),
        ("select-native", 0.3, |s, _, _| { if let Some(ed) = s.nat.single.as_ref().and_then(editor_of) { let _: () = unsafe { msg_send![&*ed, setSelectedRange: NSRange::new(1, 2)] }; } json!({}) }),
        ("check-select", 0.1, |s, _, _| json!({"state_sel": [s.ns.single.anchor, s.ns.single.focus], "pass": (s.ns.single.anchor, s.ns.single.focus) == (1, 3)})),
        ("state-change", 0.3, |s, _, _| { s.ns.single.replace_text("Hello world"); s.ns.single.set_selection(1, 3); json!({}) }),
        ("check-state-change", 0.1, |s, _, _| { let n = s.nat.single.as_ref().unwrap(); json!({"native_text": tv_text(n), "native_sel_utf16": native_sel(n), "pass": tv_text(n) == "Hello world" && native_sel(n) == json!([1, 2])}) }),
        ("return-native", 0.3, |s, _, _| { let before = s.ns.submits; s.probe.data["submits_before"] = json!(before); if let Some(ed) = s.nat.single.as_ref().and_then(editor_of) { let _: () = unsafe { msg_send![&*ed, doCommandBySelector: sel!(insertNewline:)] }; } json!({}) }),
        ("check-return", 0.1, |s, _, _| json!({"submits": s.ns.submits, "pass": s.ns.submits == s.probe.data["submits_before"].as_u64().unwrap_or(0) as u32 + 1})),
        ("tab-out-native", 0.4, |_, _, _| json!({"sent": send_tab(false)})),
        ("check-tab-out", 0.1, |s, tx, _| json!({"ns_focus": s.ns.focus, "rune_focused": tx.focused(), "ax_focused": focused_desc()})),
        ("shift-tab-back", 0.4, |_, _, _| json!({"sent": send_tab(true)})),
        ("check-shift-tab", 0.1, |s, tx, _| json!({"ns_focus": s.ns.focus, "rune_focused": tx.focused(), "ax_focused": focused_desc()})),
        ("shift-tab-again", 0.4, |_, _, _| json!({"sent": send_tab(true)})),
        ("check-shift-tab-2", 0.1, |s, tx, _| json!({"ns_focus": s.ns.focus, "rune_focused": tx.focused(), "ax_focused": focused_desc()})),
        ("rune-focus-single", 0.3, |_, tx, _| { tx.focus("rune-single", true); json!({}) }),
        ("tab-from-rune", 0.4, |_, _, _| json!({"sent": send_tab(false)})),
        ("check-tab-into-native", 0.1, |s, tx, _| json!({"ns_focus": s.ns.focus, "rune_focused": tx.focused(), "ax_focused": focused_desc(), "pass": s.ns.focus == Some(N_SINGLE)})),
        ("multi-focus-type", 0.3, |s, _, _| { if let Some(n) = &s.nat.multi { n.focus(); ins(n, "line one\nline two") } json!({}) }),
        ("check-multi", 0.1, |s, _, _| json!({"state_text": s.ns.multi.text, "pass": s.ns.multi.text == "line one\nline two"})),
        ("multi-tab-out", 0.4, |_, _, _| json!({"sent": send_tab(false)})),
        ("check-multi-tab", 0.1, |s, tx, _| json!({"ns_focus": s.ns.focus, "rune_focused": tx.focused(), "ax_focused": focused_desc(), "multi_text_unchanged": s.ns.multi.text == "line one\nline two"})),
        ("secure-type", 0.3, |s, _, _| { if let Some(n) = &s.nat.secure { n.focus(); ins(n, "hunter2") } json!({}) }),
        ("check-secure", 0.1, |s, _, _| json!({"state_len": s.ns.secure.text.chars().count(), "pass": s.ns.secure.text == "hunter2"})),
        ("dump-text-after", 0.2, |_, _, d| dump("text-after-typing", d)),
        // Accessibility actions called in-process, on Rune-drawn and hosted controls.
        ("ax-actions-controls", 0.8, |s, _, _| { set_tab(s, "controls"); json!({}) }),
        ("ax-press-native-switch", 0.3, |s, _, _| { s.probe.data["sw"] = json!(s.ns.switch_on); find("ntv-switch").map(|e| axdump::perform(&e, "AXPress")); json!({"found": find("ntv-switch").is_some()}) }),
        ("check-native-switch", 0.1, |s, _, _| json!({"switch_on": s.ns.switch_on, "pass": json!(s.ns.switch_on) != s.probe.data["sw"]})),
        ("ax-press-rune-switch", 0.3, |s, _, _| { s.probe.data["sw"] = json!(s.ns.switch_on); find("rune-switch").map(|e| axdump::perform(&e, "AXPress")); json!({"found": find("rune-switch").is_some()}) }),
        ("check-rune-switch", 0.1, |s, _, _| json!({"switch_on": s.ns.switch_on, "pass": json!(s.ns.switch_on) != s.probe.data["sw"]})),
        ("ax-inc-native-slider", 0.3, |s, _, _| { s.probe.data["sl"] = json!(s.ns.slider); find("ntv-slider").map(|e| axdump::perform(&e, "AXIncrement")); json!({}) }),
        ("check-native-slider", 0.1, |s, _, _| json!({"slider": s.ns.slider, "pass": json!(s.ns.slider) != s.probe.data["sl"]})),
        ("ax-inc-rune-slider", 0.3, |s, _, _| { s.probe.data["sl"] = json!(s.ns.slider); find("rune-slider").map(|e| axdump::perform(&e, "AXIncrement")); json!({}) }),
        ("check-rune-slider", 0.1, |s, _, _| json!({"slider": s.ns.slider, "pass": json!(s.ns.slider) != s.probe.data["sl"]})),
        ("ax-press-native-button", 0.3, |s, _, _| { s.probe.data["pr"] = json!(s.ns.presses); find("ntv-button").map(|e| axdump::perform(&e, "AXPress")); json!({}) }),
        ("check-native-button", 0.1, |s, _, _| json!({"presses": s.ns.presses, "pass": json!(s.ns.presses) != s.probe.data["pr"]})),
        ("ax-press-rune-button", 0.3, |s, _, _| { s.probe.data["pr"] = json!(s.ns.presses); find("rune-button").map(|e| axdump::perform(&e, "AXPress")); json!({}) }),
        ("check-rune-button", 0.1, |s, _, _| json!({"presses": s.ns.presses, "pass": json!(s.ns.presses) != s.probe.data["pr"]})),
        ("ax-actions-text", 0.8, |s, _, _| { set_tab(s, "text"); json!({}) }),
        ("ax-setvalue-rune-field", 0.3, |_, _, _| { let e = find("rune-single"); if let Some(e) = &e { axdump::set_attr(e, "AXValue", &NSString::from_str("Set through AX on Rune")) } json!({"found": e.is_some()}) }),
        ("check-setvalue-rune", 0.1, |s, _, _| json!({"state_text": s.ns.single.text, "pass": s.ns.single.text == "Set through AX on Rune"})),
        ("ax-setvalue-native-field", 0.3, |_, _, _| { let e = find("ntv-single"); if let Some(e) = &e { axdump::set_attr(e, "AXValue", &NSString::from_str("Set through AX on AppKit")) } json!({"found": e.is_some()}) }),
        ("check-setvalue-native", 0.1, |s, _, _| { let n = s.nat.single.as_ref().unwrap(); json!({"state_text": s.ns.single.text, "native_text": tv_text(n), "state_followed": s.ns.single.text == "Set through AX on AppKit"}) }),
        ("ax-setsel-rune-field", 0.3, |_, _, _| { if let Some(e) = find("rune-single") { axdump::set_attr(&e, "AXSelectedTextRange", &*unsafe { objc2_foundation::NSValue::valueWithRange(NSRange::new(2, 3)) }) } json!({}) }),
        ("check-setsel-rune", 0.1, |s, tx, _| json!({"state_sel": [s.ns.single.anchor, s.ns.single.focus], "rune_focused": tx.focused()})),
        ("ax-focus-rune-field", 0.3, |_, _, _| { if let Some(e) = find("rune-multi") { axdump::set_attr(&e, "AXFocused", &objc2_foundation::NSNumber::new_bool(true)) } json!({}) }),
        ("check-focus-rune", 0.1, |_, tx, _| json!({"rune_focused": tx.focused(), "ax_focused": focused_desc(), "pass": tx.focused() == Some("rune-multi")})),
        ("ax-focus-native-field", 0.3, |_, _, _| { if let Some(e) = find("ntv-multi") { axdump::set_attr(&e, "AXFocused", &objc2_foundation::NSNumber::new_bool(true)) } json!({}) }),
        ("check-focus-native", 0.1, |s, tx, _| json!({"ns_focus": s.ns.focus, "rune_focused": tx.focused(), "ax_focused": focused_desc(), "pass": s.ns.focus == Some(N_MULTI)})),
        ("big-tab", 0.8, |s, _, _| { set_tab(s, "big"); json!({}) }),
        ("ax-scroll-to-visible", 0.5, |s, _, _| {
            // The last mounted row: ask AppKit to scroll it into view.
            let root = app_obj();
            let list = find("big-list");
            let rows = list.as_ref().map(|l| axdump::unignored_children(l)).unwrap_or_default();
            s.probe.data["rows_before"] = json!(rows.len());
            if let Some(last) = rows.last() { axdump::perform(last, "AXScrollToVisible"); }
            json!({"mounted_rows": rows.len(), "last_row_actions": rows.last().map(|r| axdump::names(r, "actions"))})
        }),
        ("check-scroll", 0.1, |_, _, _| { let list = find("big-list"); let rows = list.as_ref().map(|l| axdump::unignored_children(l)).unwrap_or_default();
            let first = rows.first().map(|r| axdump::attr(r, "AXChildren").map(|c| axdump::describe(&c, 0)));
            json!({"mounted_rows": rows.len(), "first_row": first}) }),
        // Geometry of a hosted field under spring, fade, transform, popover, blur and scroll.
        ("geo-controls", 0.8, |s, _, _| { set_tab(s, "controls"); json!({}) }),
        ("geo-rest", 0.1, |s, _, _| json!({"host": host_geometry(&s.nat.probe.as_ref().unwrap().view()), "rune_box": ax_frame("native-probe")})),
        ("geo-spring-start", 0.12, |s, _, _| { s.ns.wide = true; json!({}) }),
        ("geo-spring-mid", 0.5, |s, _, _| json!({"host": host_geometry(&s.nat.probe.as_ref().unwrap().view()), "rune_box": ax_frame("native-probe")})),
        ("geo-spring-end", 0.1, |s, _, _| json!({"host": host_geometry(&s.nat.probe.as_ref().unwrap().view()), "rune_box": ax_frame("native-probe")})),
        ("geo-fade", 0.6, |s, _, _| { s.ns.faded = true; json!({}) }),
        ("geo-fade-check", 0.1, |s, _, _| json!({"host": host_geometry(&s.nat.probe.as_ref().unwrap().view())})),
        ("geo-transform", 0.6, |s, _, _| { s.ns.faded = false; s.ns.transformed = true; json!({}) }),
        ("geo-transform-check", 0.1, |s, _, _| json!({"host": host_geometry(&s.nat.probe.as_ref().unwrap().view()), "rune_box": ax_frame("native-probe")})),
        ("geo-popover", 0.6, |s, _, _| { s.ns.transformed = false; s.ns.popover = true; json!({}) }),
        ("geo-popover-check", 0.1, |s, _, _| json!({"host": host_geometry(&s.nat.probe.as_ref().unwrap().view()), "popover": ax_frame("probe-popover")})),
        ("geo-glass", 0.6, |s, _, _| { s.ns.popover = false; s.ns.glass = true; json!({}) }),
        ("geo-glass-check", 0.1, |s, _, _| json!({"host": host_geometry(&s.nat.probe.as_ref().unwrap().view()), "glass": ax_frame("probe-glass-pane")})),
        ("geo-scroll", 0.6, |s, tx, _| { s.ns.glass = false; tx.scroll_to_y("scroll-probe", 60.0); json!({}) }),
        ("geo-scroll-check", 0.1, |s, _, _| json!({"field0": host_geometry(&s.nat.many[0].view()), "field2": host_geometry(&s.nat.many[2].view()), "scroller": ax_frame("scroll-probe")})),
        ("dump-controls-after", 0.2, |_, _, d| dump("controls-after", d)),
        ("done", 0.3, |_, tx, _| { let _ = tx; json!({"done": true}) }),
    ];

    pub fn step(s: &mut State, now: f64, tx: &mut Tx, dir: &Path) -> bool {
        if s.probe.data.is_null() { s.probe.data = json!({}); let _ = std::fs::create_dir_all(dir); }
        if s.probe.step >= STEPS.len() {
            if s.probe.step == STEPS.len() {
                s.probe.step += 1;
                let _ = std::fs::write(dir.join("selftest.json"), serde_json::to_string_pretty(&s.probe.results).unwrap());
                eprintln!("selftest: done, {} steps", s.probe.results.len());
                std::process::exit(0);
            }
            return false;
        }
        if now < s.probe.next_at { tx.wake_after(Duration::from_secs_f64((s.probe.next_at - now).max(0.005))); return false }
        let (name, wait, f) = STEPS[s.probe.step];
        let r = f(s, tx, dir);
        if std::env::var_os("DEMO_SELFTEST_TRACE").is_some() { eprintln!("selftest {name}: {r}") }
        s.probe.results.push(json!({"step": name, "t": now, "result": r}));
        s.probe.step += 1;
        s.probe.next_at = now + wait;
        tx.wake_after(Duration::from_secs_f64(wait));
        true
    }
}
