//! An inserted library (`DYLD_INSERT_LIBRARIES`) for the packaged NSH demo, which is not ours to
//! link into. It runs inside the app's own process only and sends nothing through the system:
//!
//! - `AXI_BACKGROUND=1`: the app is made a background app before its code runs, by forcing every
//!   `-[NSApplication setActivationPolicy:]` to `Prohibited`. This is the policy NSH's own test
//!   host uses (`nsh-macos-host --background`): the window shows without taking the keyboard from
//!   the app in use, and there is no Dock icon or menu bar.
//! - `AXI_OUT=<dir>` with `AXI_MODE=selftest` (default): after `AXI_DELAY` seconds, walks the
//!   app's windows through the NSAccessibility protocol with the Rune job's walker (`axdump.rs`,
//!   copied unchanged), dumps every screen, calls accessibility actions on our controls, types into
//!   the real AppKit fields through their field editor, records the view classes, writes
//!   `<dir>/selftest.json` and quits the app.
//! - `AXI_MODE=dump`: one dump of the screen as launched (`ax-<AXI_NAME>.txt/.json`), then quits.
//! - `AXI_MODE=probe`: how each NSH view answers the attribute API and the methods.
//! - `AXI_MODE=scroll`: a trackpad gesture fed to the 1,000-row list in-process, offsets traced
//!   (`scrolltrace.rs`).
//! - `AXI_MODE=none`: only the background policy (for measurements and the owner's runs).
//! - `AXI_INACTIVE=1`: a regular app whose activation calls are dropped (the window opens without
//!   taking the focus); `AXI_FIRST_FRAME=<file>`: notes the time and CPU to the first frame.

mod axdump;
mod axmethod;
mod scrolltrace;

use std::{cell::RefCell, ffi::c_void, path::PathBuf, time::Instant};

use objc2::{
    msg_send,
    rc::Retained,
    runtime::{AnyClass, AnyObject, Bool, Imp, Sel},
    sel,
};
use objc2_foundation::{NSNumber, NSRange, NSString, NSValue};
use serde_json::{Map, Value, json};

unsafe extern "C" {
    static _dispatch_main_q: c_void;
    fn dispatch_after_f(when: u64, queue: *const c_void, ctx: *mut c_void, work: extern "C" fn(*mut c_void));
    fn dispatch_time(when: u64, delta: i64) -> u64;
}

fn after(secs: f64, f: extern "C" fn(*mut c_void)) {
    unsafe {
        dispatch_after_f(dispatch_time(0, (secs * 1e9) as i64), &raw const _dispatch_main_q, std::ptr::null_mut(), f)
    }
}

// ---- background policy ----------------------------------------------------------------------

static mut ORIG_SET_POLICY: Option<unsafe extern "C-unwind" fn(*mut AnyObject, Sel, isize) -> Bool> = None;

unsafe extern "C-unwind" fn set_policy_prohibited(this: *mut AnyObject, sel: Sel, _policy: isize) -> Bool {
    // NSApplicationActivationPolicyProhibited = 2
    // AXI_POLICY=accessory: NSApplicationActivationPolicyAccessory (1) instead: no Dock icon, but
    // a UI app for the accessibility server (a Prohibited app's window is not resolvable there).
    let policy = if std::env::var("AXI_POLICY").as_deref() == Ok("accessory") { 1 } else { 2 };
    unsafe { (ORIG_SET_POLICY.unwrap())(this, sel, policy) }
}

fn force_background() {
    let Some(cls) = AnyClass::get(c"NSApplication") else { return };
    unsafe {
        let m = objc2::ffi::class_getInstanceMethod(cls, sel!(setActivationPolicy:));
        if m.is_null() {
            return;
        }
        let new: Imp = std::mem::transmute(set_policy_prohibited as unsafe extern "C-unwind" fn(*mut AnyObject, Sel, isize) -> Bool);
        let old = objc2::ffi::method_setImplementation(m as *mut _, new);
        ORIG_SET_POLICY = Some(std::mem::transmute(old));
    }
}

unsafe extern "C-unwind" fn no_activate(_this: *mut AnyObject, _sel: Sel) {}
unsafe extern "C-unwind" fn no_activate_flag(_this: *mut AnyObject, _sel: Sel, _flag: Bool) {}

/// `AXI_INACTIVE=1`: a regular app (Dock icon, menu bar while active) that never activates
/// itself: NSApplication's `activate` and `activateIgnoringOtherApps:` do nothing, so the
/// window comes up in front of the other apps' windows without taking the keyboard, as the
/// Rune job's `RUNE_OPEN_INACTIVE=1` did.
fn never_activate() {
    let Some(cls) = AnyClass::get(c"NSApplication") else { return };
    unsafe {
        for (s, imp) in [
            (sel!(activate), std::mem::transmute::<unsafe extern "C-unwind" fn(*mut AnyObject, Sel), Imp>(no_activate)),
            (sel!(activateIgnoringOtherApps:), std::mem::transmute::<unsafe extern "C-unwind" fn(*mut AnyObject, Sel, Bool), Imp>(no_activate_flag)),
        ] {
            let m = objc2::ffi::class_getInstanceMethod(cls, s);
            if !m.is_null() {
                objc2::ffi::method_setImplementation(m as *mut _, imp);
            }
        }
    }
}

// ---- first frame ----------------------------------------------------------------------------
//
// `AXI_FIRST_FRAME=<file>` (with `AXI_T0`, the launcher's clock just before it spawned the app):
// a run-loop observer on the main thread, ordered after Core Animation's commit, notes the first
// pass at which a visible window holds the app's mounted content (an NSH view with an
// identifier: a `testID`), and appends one JSON line with the wall time since `AXI_T0` and the
// process's CPU time (user + system) at that point. The commit of that pass is the first frame
// with content.

unsafe extern "C" {
    fn CFRunLoopGetMain() -> *mut c_void;
    fn CFRunLoopObserverCreate(alloc: *const c_void, activities: usize, repeats: u8, order: isize,
        callout: extern "C" fn(*mut c_void, usize, *mut c_void), ctx: *mut c_void) -> *mut c_void;
    fn CFRunLoopAddObserver(rl: *mut c_void, obs: *mut c_void, mode: *const c_void);
    fn CFRunLoopObserverInvalidate(obs: *mut c_void);
    static kCFRunLoopCommonModes: *const c_void;
}

fn has_content(v: &AnyObject, depth: u32) -> bool {
    if depth > 40 {
        return false;
    }
    if axdump::class_name(v).starts_with("Nsh") {
        let id: Option<Retained<NSString>> = axdump::guarded(|| unsafe { msg_send![v, accessibilityIdentifier] }).flatten();
        if id.is_some_and(|s| s.length() > 0) {
            return true;
        }
    }
    let subs: Option<Retained<objc2_foundation::NSArray<AnyObject>>> = unsafe { msg_send![v, subviews] };
    subs.map(|s| s.to_vec()).unwrap_or_default().iter().any(|s| has_content(s, depth + 1))
}

fn cpu_ms() -> f64 {
    let mut ru: libc_rusage = unsafe { std::mem::zeroed() };
    unsafe { getrusage(0, &mut ru) };
    (ru.utime_s as f64 + ru.stime_s as f64) * 1000.0 + (ru.utime_us as f64 + ru.stime_us as f64) / 1000.0
}

#[repr(C)]
struct libc_rusage {
    utime_s: i64,
    utime_us: i32,
    _p1: i32,
    stime_s: i64,
    stime_us: i32,
    _p2: i32,
    rest: [i64; 14],
}

unsafe extern "C" {
    fn getrusage(who: i32, usage: *mut libc_rusage) -> i32;
}

extern "C" fn first_frame_check(obs: *mut c_void, _activity: usize, _ctx: *mut c_void) {
    let shown = objc2::exception::catch(std::panic::AssertUnwindSafe(|| {
        ns_windows().iter().any(|w| {
            let cv: Option<Retained<AnyObject>> = unsafe { msg_send![&**w, contentView] };
            cv.is_some_and(|cv| has_content(&cv, 0))
        })
    }))
    .unwrap_or(false);
    if !shown {
        return;
    }
    unsafe { CFRunLoopObserverInvalidate(obs) };
    let cpu = cpu_ms();
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs_f64()).unwrap_or(0.0);
    let t0: f64 = std::env::var("AXI_T0").ok().and_then(|v| v.parse().ok()).unwrap_or(now);
    if let Ok(path) = std::env::var("AXI_FIRST_FRAME") {
        use std::io::Write;
        if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(path) {
            let _ = writeln!(f, "{}", json!({"wall_ms": ((now - t0) * 1000.0 * 10.0).round() / 10.0, "cpu_ms": (cpu * 10.0).round() / 10.0}));
        }
    }
}

fn watch_first_frame() {
    unsafe {
        // kCFRunLoopBeforeWaiting = 1 << 5; after Core Animation's commit observer (order 2000000).
        let obs = CFRunLoopObserverCreate(std::ptr::null(), 1 << 5, 1, 3_000_000, first_frame_check, std::ptr::null_mut());
        CFRunLoopAddObserver(CFRunLoopGetMain(), obs, kCFRunLoopCommonModes);
    }
}

#[used]
#[unsafe(link_section = "__DATA,__mod_init_func")]
static INIT: extern "C" fn() = init;

extern "C" fn init() {
    if std::env::var("AXI_BACKGROUND").as_deref() == Ok("1") {
        force_background();
    }
    if std::env::var("AXI_INACTIVE").as_deref() == Ok("1") {
        never_activate();
    }
    if std::env::var("AXI_FIRST_FRAME").is_ok() {
        watch_first_frame();
    }
    let Ok(out) = std::env::var("AXI_OUT") else { return };
    let mode = std::env::var("AXI_MODE").unwrap_or_else(|_| "selftest".into());
    if mode == "none" {
        return;
    }
    let delay: f64 = std::env::var("AXI_DELAY").ok().and_then(|v| v.parse().ok()).unwrap_or(3.0);
    let _ = std::fs::create_dir_all(&out);
    let steps = match mode.as_str() {
        "dump" => dump_steps(),
        "probe" => vec![
            ("probe-views", 0.5, (|_| probe_views()) as StepFn),
            ("windows", 0.1, |d| views("probe", d)),
            ("manual-accessibility", 1.0, |_| { axdump::set_attr(&app(), "AXManualAccessibility", &yes()); json!({}) }),
            ("probe-views-after-manual", 0.1, |_| probe_views()),
            ("dump", 0.1, |d| dump("probe", d)),
        ],
        "scroll" => vec![
            ("scroll-trace", 0.1, (|d| match ns_windows().first() {
                Some(w) => scrolltrace::run(w, d),
                None => json!({"error": "no window"}),
            }) as StepFn),
        ],
        _ => selftest_steps(),
    };
    RUNNER.with(|r| {
        *r.borrow_mut() = Some(Runner { steps, idx: 0, out: PathBuf::from(out), results: vec![], t0: Instant::now() })
    });
    after(delay, run_step);
}

// ---- the step runner ------------------------------------------------------------------------

type StepFn = fn(&std::path::Path) -> Value;

struct Runner {
    steps: Vec<(&'static str, f64, StepFn)>,
    idx: usize,
    out: PathBuf,
    results: Vec<Value>,
    t0: Instant,
}

thread_local! { static RUNNER: RefCell<Option<Runner>> = const { RefCell::new(None) }; }

extern "C" fn run_step(_: *mut c_void) {
    let next = RUNNER.with(|r| {
        let mut r = r.borrow_mut();
        let r = r.as_mut()?;
        let (name, wait, f) = *r.steps.get(r.idx)?;
        r.idx += 1;
        let t = r.t0.elapsed().as_secs_f64();
        let out = r.out.clone();
        let v = objc2::exception::catch(std::panic::AssertUnwindSafe(|| f(&out)))
            .unwrap_or_else(|e| json!({"exception": format!("{e:?}")}));
        r.results.push(json!({"step": name, "t": (t * 1000.0).round() / 1000.0, "result": v}));
        let _ = std::fs::write(r.out.join("selftest.json"), serde_json::to_string_pretty(&r.results).unwrap());
        Some(wait)
    });
    match next {
        Some(wait) => after(wait, run_step),
        None => quit(),
    }
}

fn quit() {
    if std::env::var("AXI_KEEP").as_deref() == Ok("1") {
        return;
    }
    let app = app();
    let _: () = unsafe { msg_send![&*app, terminate: std::ptr::null::<AnyObject>()] };
    // NSH may keep running after terminate: (a quit request the app can answer); make sure.
    after(2.0, hard_exit);
}

extern "C" fn hard_exit(_: *mut c_void) {
    std::process::exit(0)
}

// ---- helpers --------------------------------------------------------------------------------

fn app() -> Retained<AnyObject> {
    let cls = AnyClass::get(c"NSApplication").unwrap();
    unsafe { msg_send![cls, sharedApplication] }
}

fn windows() -> Vec<Retained<AnyObject>> {
    axdump::app_windows(&app())
}

/// The app's visible windows (NSWindow objects; each is its own accessibility element).
fn ns_windows() -> Vec<Retained<AnyObject>> {
    let wins: Option<Retained<objc2_foundation::NSArray<AnyObject>>> = axdump::guarded(|| unsafe { msg_send![&*app(), windows] }).flatten();
    wins.map(|w| w.to_vec()).unwrap_or_default().into_iter().filter(|w| {
        let b: Bool = unsafe { msg_send![&**w, isVisible] };
        b.as_bool()
    }).collect()
}

/// By accessibility identifier, else by label (description) or title: first through the attribute
/// API (the Rune job's walker), then through the methods (`axmethod`), which reach NSH's views.
fn find(key: &str) -> Option<Retained<AnyObject>> {
    if let Some(e) = axdump::find_in_windows(&app(), key) {
        return Some(e);
    }
    if let Some(e) = ns_windows().iter().find_map(|w| axmethod::find_by(w, "AXIdentifier", key)) {
        return Some(e);
    }
    for w in windows() {
        if let Some(e) = axdump::find(&w, &|e| {
            axdump::attr_string(e, "AXDescription").as_deref() == Some(key) || axdump::attr_string(e, "AXTitle").as_deref() == Some(key)
        }) {
            return Some(e);
        }
    }
    if let Some(e) = ns_windows().iter().find_map(|w| axmethod::find(w, key)) {
        return Some(e);
    }
    // The demo's testIDs that never reach an accessibility element (the text fields', whose
    // testID stays on the NSH view around the AppKit field, and the slider's and select's, which
    // sit on a wrapper): found by their label instead, and reported as such by `found_by`.
    let label = match key {
        "name" => "Name",
        "task-input" => "New task",
        "rtl-input" => "Right-to-left field",
        "password" => "Password",
        "notes" => "Notes",
        "slider" => "Volume",
        "select" => "Size",
        _ => return None,
    };
    ns_windows().iter().find_map(|w| axmethod::find(w, label))
}

fn found_by(key: &str) -> &'static str {
    if axdump::find_in_windows(&app(), key).is_some() {
        "attribute-api:identifier"
    } else if let Some(e) = find(key) {
        if get(&e, "AXIdentifier").as_deref() == Some(key) { "methods:identifier" } else { "label" }
    } else {
        "missing"
    }
}

/// An attribute as a client reads it: through the methods for NSH's own views (whose attribute
/// API answers AXUnknown), through the attribute API for AppKit's.
fn get(e: &AnyObject, name: &str) -> Option<String> {
    let cls = axdump::class_name(e);
    let v = if cls.starts_with("Nsh") && !cls.contains("Field") && !cls.contains("TextView") {
        axdump::method_attr(e, name)
    } else {
        axdump::attr(e, name)
    };
    v.map(|v| match axdump::describe(&v, 1) { Value::String(s) => s, o => o.to_string() })
}

fn kids_of(e: &AnyObject) -> Vec<Retained<AnyObject>> {
    let a = axdump::unignored_children(e);
    if a.is_empty() { axmethod::element_children(e, 0) } else { a }
}

fn brief(e: &AnyObject) -> Value {
    json!({
        "class": axdump::class_name(e),
        "role": get(e, "AXRole"),
        "subrole": get(e, "AXSubrole"),
        "id": get(e, "AXIdentifier"),
        "title": get(e, "AXTitle"),
        "desc": get(e, "AXDescription"),
        "value": get(e, "AXValue"),
        "attribute_api_role": axdump::attr_string(e, "AXRole"),
    })
}

fn read(key: &str) -> Value {
    match find(key) {
        Some(e) => brief(&e),
        None => json!({"missing": key}),
    }
}

/// Text of an element: its value, else its title or label, else the concatenated static texts
/// below it.
fn text_of(key: &str) -> Value {
    let Some(e) = find(key) else { return json!(null) };
    for a in ["AXValue", "AXTitle", "AXDescription"] {
        if let Some(s) = get(&e, a)
            && !s.is_empty()
        {
            return json!(s);
        }
    }
    let mut out = vec![];
    collect_text(&e, &mut out, 0);
    json!(out.join(" "))
}

fn collect_text(e: &AnyObject, out: &mut Vec<String>, depth: u32) {
    if depth > 8 {
        return;
    }
    for c in kids_of(e) {
        if let Some(s) = get(&c, "AXValue").filter(|s| !s.is_empty()) {
            out.push(s);
        } else if let Some(s) = get(&c, "AXTitle").filter(|s| !s.is_empty()) {
            out.push(s);
        }
        collect_text(&c, out, depth + 1);
    }
}

fn act(key: &str, action: &str) -> Value {
    match find(key) {
        Some(e) => {
            let mut before = axdump::names(&e, "actions");
            before.extend(axdump::method_caps(&e).0);
            axdump::perform(&e, action);
            json!({"found": found_by(key), "action": action, "offered": before.iter().any(|a| a == action), "target": brief(&e)})
        }
        None => json!({"found": "missing", "action": action}),
    }
}

fn set_value(key: &str, v: &AnyObject, attr: &str) -> Value {
    match find(key) {
        Some(e) => {
            let settable = axdump::settable(&e, attr);
            axdump::set_attr(&e, attr, v);
            json!({"found": found_by(key), "attr": attr, "settable": settable})
        }
        None => json!({"found": "missing"}),
    }
}

fn ns(s: &str) -> Retained<AnyObject> {
    unsafe { Retained::cast_unchecked(NSString::from_str(s)) }
}

fn yes() -> Retained<AnyObject> {
    unsafe { Retained::cast_unchecked(NSNumber::new_bool(true)) }
}

fn num(v: f64) -> Retained<AnyObject> {
    unsafe { Retained::cast_unchecked(NSNumber::new_f64(v)) }
}

fn dump(name: &str, dir: &std::path::Path) -> Value {
    let root = app();
    let t0 = Instant::now();
    let tree = axdump::app_tree(&root, 60, 80);
    let ms = t0.elapsed().as_secs_f64() * 1000.0;
    let mut outline = String::new();
    axdump::outline(&tree, 0, &mut outline);
    let _ = std::fs::write(dir.join(format!("ax-{name}.json")), serde_json::to_string_pretty(&tree).unwrap());
    let _ = std::fs::write(dir.join(format!("ax-{name}.txt")), &outline);
    // The same screen through the methods (see axmethod.rs).
    let t1 = Instant::now();
    let mut m = axmethod::record(&root);
    m.insert("children".into(), Value::Array(ns_windows().iter().map(|w| axmethod::tree(w, 60, 120)).collect()));
    let mtree = Value::Object(m);
    let mms = t1.elapsed().as_secs_f64() * 1000.0;
    let mut moutline = String::new();
    axdump::outline(&mtree, 0, &mut moutline);
    let _ = std::fs::write(dir.join(format!("axm-{name}.json")), serde_json::to_string_pretty(&mtree).unwrap());
    let _ = std::fs::write(dir.join(format!("axm-{name}.txt")), &moutline);
    json!({"dump": name, "lines": outline.lines().count(), "ms": (ms * 10.0).round() / 10.0,
           "method_lines": moutline.lines().count(), "method_ms": (mms * 10.0).round() / 10.0})
}

/// The AppKit view hierarchy of every window: class, frame, hidden, whether the view is an
/// accessibility element, its role and identifier. Shows which views are real AppKit controls.
fn views(name: &str, dir: &std::path::Path) -> Value {
    let mut out = String::new();
    let mut classes: Map<String, Value> = Map::new();
    let wins: Option<Retained<objc2_foundation::NSArray<AnyObject>>> = axdump::guarded(|| unsafe { msg_send![&*app(), windows] }).flatten();
    for w in wins.map(|w| w.to_vec()).unwrap_or_default() {
        let visible: Bool = unsafe { msg_send![&*w, isVisible] };
        let active_space: Bool = unsafe { msg_send![&*w, isOnActiveSpace] };
        let occlusion: usize = unsafe { msg_send![&*w, occlusionState] };
        let f: objc2_foundation::NSRect = unsafe { msg_send![&*w, frame] };
        out += &format!("window {} visible={} on_active_space={} occlusion_visible={} frame=[{:.0},{:.0} {:.0}x{:.0}]\n", axdump::class_name(&w), visible.as_bool(),
            active_space.as_bool(), occlusion & 2 != 0, f.origin.x, f.origin.y, f.size.width, f.size.height);
        let cv: Option<Retained<AnyObject>> = unsafe { msg_send![&*w, contentView] };
        // The theme frame (the content view's superview) holds the title bar too.
        if let Some(cv) = cv {
            let frame: Option<Retained<AnyObject>> = unsafe { msg_send![&*cv, superview] };
            walk_views(&frame.unwrap_or(cv), 1, &mut out, &mut classes);
        }
    }
    let _ = std::fs::write(dir.join(format!("views-{name}.txt")), &out);
    json!({"views": name, "lines": out.lines().count(), "classes": classes})
}

fn walk_views(v: &AnyObject, depth: usize, out: &mut String, classes: &mut Map<String, Value>) {
    if depth > 60 || out.len() > 2_000_000 {
        return;
    }
    let cls = axdump::class_name(v);
    *classes.entry(cls.clone()).or_insert(json!(0)) = json!(classes.get(&cls).and_then(|c| c.as_u64()).unwrap_or(0) + 1);
    let f: objc2_foundation::NSRect = unsafe { msg_send![v, frame] };
    let hidden: Bool = unsafe { msg_send![v, isHidden] };
    let el = axdump::guarded(|| {
        let b: Bool = unsafe { msg_send![v, isAccessibilityElement] };
        b.as_bool()
    })
    .unwrap_or(false);
    let role = axdump::attr_string(v, "AXRole").unwrap_or_default();
    let id = axdump::attr_string(v, "AXIdentifier").unwrap_or_default();
    out.push_str(&format!(
        "{}{} [{:.0},{:.0} {:.0}x{:.0}]{}{}{}{}\n",
        "  ".repeat(depth),
        cls,
        f.origin.x,
        f.origin.y,
        f.size.width,
        f.size.height,
        if hidden.as_bool() { " hidden" } else { "" },
        if el { " ax-element" } else { "" },
        if role.is_empty() { String::new() } else { format!(" role={role}") },
        if id.is_empty() { String::new() } else { format!(" id={id:?}") },
    ));
    let subs: Option<Retained<objc2_foundation::NSArray<AnyObject>>> = unsafe { msg_send![v, subviews] };
    for s in subs.map(|s| s.to_vec()).unwrap_or_default() {
        walk_views(&s, depth + 1, out, classes);
    }
}

/// The AppKit view behind an accessibility element (a cell's control view, or the view itself).
fn view_of(e: &AnyObject) -> Retained<AnyObject> {
    let is_cell = AnyClass::get(c"NSCell").is_some_and(|c| {
        let b: Bool = unsafe { msg_send![e, isKindOfClass: c] };
        b.as_bool()
    });
    if is_cell {
        let v: Option<Retained<AnyObject>> = unsafe { msg_send![e, controlView] };
        if let Some(v) = v {
            return v;
        }
    }
    unsafe { Retained::retain(e as *const AnyObject as *mut AnyObject).unwrap() }
}

fn first_responder() -> Value {
    for w in windows() {
        let isw = AnyClass::get(c"NSWindow").is_some_and(|c| {
            let b: Bool = unsafe { msg_send![&*w, isKindOfClass: c] };
            b.as_bool()
        });
        if !isw {
            continue;
        }
        let r: Option<Retained<AnyObject>> = unsafe { msg_send![&*w, firstResponder] };
        if let Some(r) = r {
            return json!(axdump::class_name(&r));
        }
    }
    json!(null)
}

/// Types `text` into a field the way the keyboard's text arrives: the field is made first
/// responder of its own window, and `insertText:` goes to the responder AppKit picked (the
/// field editor for an NSTextField, the text view itself for a multi-line input). In-process,
/// to our own window only.
fn type_into(key: &str, text: &str) -> Value {
    let Some(e) = find(key) else { return json!({"found": "missing"}) };
    let v = view_of(&e);
    let w: Option<Retained<AnyObject>> = unsafe { msg_send![&*v, window] };
    let Some(w) = w else { return json!({"found": found_by(key), "window": null}) };
    let ok: Bool = unsafe { msg_send![&*w, makeFirstResponder: &*v] };
    let r: Option<Retained<AnyObject>> = unsafe { msg_send![&*w, firstResponder] };
    let Some(r) = r else { return json!({"made_first_responder": ok.as_bool(), "responder": null}) };
    let s = NSString::from_str(text);
    let _: () = unsafe { msg_send![&*r, insertText: &*s] };
    json!({"found": found_by(key), "view": axdump::class_name(&v), "made_first_responder": ok.as_bool(), "responder": axdump::class_name(&r)})
}

fn count_rows(key: &str) -> Value {
    let Some(e) = find(key) else { return json!(null) };
    let kids = kids_of(&e);
    let mut texts = vec![];
    collect_text(&e, &mut texts, 0);
    json!({"role": get(&e, "AXRole"), "children": kids.len(), "texts": texts.len(),
           "first": texts.first(), "last": texts.last(),
           "rows_attr": axdump::attr(&e, "AXRows").map(|v| axdump::describe(&v, 1)),
           "row_count": axdump::attr(&e, "AXRowCount").map(|v| axdump::describe(&v, 1))})
}

/// ScrollToVisible on the deepest last descendant of `key` that offers it.
fn scroll_last_into_view(key: &str) -> Value {
    let Some(e) = find(key) else { return json!({"found": "missing"}) };
    let mut cur = e;
    let mut path = vec![];
    for _ in 0..12 {
        let kids = kids_of(&cur);
        let Some(last) = kids.last().cloned() else { break };
        path.push(get(&last, "AXRole").unwrap_or_default());
        cur = last;
    }
    let mut offered = axdump::names(&cur, "actions");
    offered.extend(axdump::method_caps(&cur).0);
    axdump::perform(&cur, "AXScrollToVisible");
    json!({"target": brief(&cur), "path": path, "actions_offered": offered})
}

fn tab(name: &str) -> Value {
    act(&format!("tab-{name}"), "AXPress")
}

// ---- the plans ------------------------------------------------------------------------------

fn dump_steps() -> Vec<(&'static str, f64, StepFn)> {
    vec![
        ("manual-accessibility", 0.5, |_| {
            axdump::set_attr(&app(), "AXManualAccessibility", &yes());
            json!({})
        }),
        ("dump", 0.2, |d| dump(&std::env::var("AXI_NAME").unwrap_or_else(|_| "screen".into()), d)),
    ]
}

/// How the views with an identifier answer the two accessibility APIs: the method-based protocol
/// (`accessibilityRole`, `accessibilityChildren`) and the attribute API AppKit's accessibility
/// server uses (`accessibilityAttributeValue:`).
fn probe_views() -> Value {
    let mut out = vec![];
    let wins: Option<Retained<objc2_foundation::NSArray<AnyObject>>> = axdump::guarded(|| unsafe { msg_send![&*app(), windows] }).flatten();
    for w in wins.map(|w| w.to_vec()).unwrap_or_default() {
        let cv: Option<Retained<AnyObject>> = unsafe { msg_send![&*w, contentView] };
        let Some(cv) = cv else { continue };
        let mut stack = vec![cv];
        while let Some(v) = stack.pop() {
            let id = axdump::guarded(|| { let s: Option<Retained<NSString>> = unsafe { msg_send![&*v, accessibilityIdentifier] }; s }).flatten();
            if let Some(id) = id.filter(|s| s.length() > 0) {
                let mrole: Option<Retained<NSString>> = axdump::guarded(|| unsafe { msg_send![&*v, accessibilityRole] }).flatten();
                let mlabel: Option<Retained<NSString>> = axdump::guarded(|| unsafe { msg_send![&*v, accessibilityLabel] }).flatten();
                let mkids: Option<Retained<objc2_foundation::NSArray<AnyObject>>> = axdump::guarded(|| unsafe { msg_send![&*v, accessibilityChildren] }).flatten();
                let el = axdump::guarded(|| { let b: Bool = unsafe { msg_send![&*v, isAccessibilityElement] }; b.as_bool() });
                let ign = axdump::ignored(&v);
                out.push(json!({"id": id.to_string(), "class": axdump::class_name(&v),
                    "method_role": mrole.map(|r| r.to_string()), "method_label": mlabel.map(|r| r.to_string()),
                    "method_children": mkids.map(|k| k.len()), "is_element": el, "attr_ignored": ign,
                    "attr_role": axdump::guarded(|| { let n = NSString::from_str("AXRole"); let r: Option<Retained<AnyObject>> = unsafe { msg_send![&*v, accessibilityAttributeValue: &*n] }; r }).flatten().map(|r| axdump::describe(&r, 1)),
                    "attr_children": axdump::children(&v).len(),
                    "parent": axdump::attr(&v, "AXParent").map(|p| axdump::class_name(&p))}));
            }
            let subs: Option<Retained<objc2_foundation::NSArray<AnyObject>>> = unsafe { msg_send![&*v, subviews] };
            for s in subs.map(|s| s.to_vec()).unwrap_or_default() { stack.push(s) }
        }
    }
    json!(out)
}

fn selftest_steps() -> Vec<(&'static str, f64, StepFn)> {
    vec![
        ("probe-views", 0.1, |_| probe_views()),
        // Before any assistive client has asked: is the tree there already?
        ("basics-before-manual", 0.2, |d| dump("basics-before-manual", d)),
        ("manual-accessibility", 0.5, |_| {
            axdump::set_attr(&app(), "AXManualAccessibility", &yes());
            json!({"first_responder": first_responder()})
        }),
        ("dump-basics", 0.1, |d| { let mut v = dump("basics", d); v["views"] = views("basics", d); v }),
        ("ids", 0.1, |_| {
            let keys = ["tab-basics", "tab-tasks", "dec", "inc", "count", "local-inc", "name", "upper", "async", "list-add", "big-list"];
            json!(keys.iter().map(|k| (k.to_string(), json!(found_by(k)))).collect::<Map<_, _>>())
        }),
        ("press-inc", 0.3, |_| json!({"before": text_of("count"), "press": act("inc", "AXPress")})),
        ("press-inc-again", 0.4, |_| { act("inc", "AXPress"); json!({}) }),
        ("count-after", 0.1, |_| json!({"count": text_of("count"), "inc": read("inc")})),
        ("set-name-value", 0.4, |_| set_value("name", &ns("Set through AX"), "AXValue")),
        ("name-after-set", 0.1, |_| json!({"name": read("name"), "upper": text_of("upper")})),
        ("focus-name", 0.4, |_| set_value("name", &yes(), "AXFocused")),
        ("focus-after", 0.1, |_| {
            let f = axdump::attr(&app(), "AXFocusedUIElement");
            json!({"first_responder": first_responder(), "ax_focused": f.map(|f| brief(&f))})
        }),
        ("type-name", 0.4, |_| type_into("name", " typed")),
        ("name-after-typing", 0.1, |_| json!({"name": read("name"), "upper": text_of("upper")})),
        ("select-range", 0.3, |_| {
            let r = unsafe { NSValue::valueWithRange(NSRange::new(2, 3)) };
            let r: Retained<AnyObject> = unsafe { Retained::cast_unchecked(r) };
            set_value("name", &r, "AXSelectedTextRange")
        }),
        ("range-after", 0.1, |_| {
            let e = find("name");
            json!({"selected_range": e.as_ref().and_then(|e| axdump::attr(e, "AXSelectedTextRange")).map(|v| axdump::describe(&v, 1)),
                   "selected_text": e.as_ref().and_then(|e| axdump::attr_string(e, "AXSelectedText"))})
        }),
        ("big-list-before", 0.1, |_| count_rows("big-list")),
        ("big-list-scroll-to-last", 0.8, |_| scroll_last_into_view("big-list")),
        ("big-list-after", 0.1, |_| count_rows("big-list")),
        ("big-list-page-down", 0.8, |_| act("big-list", "AXScrollDownByPage")),
        ("big-list-after-page", 0.1, |_| count_rows("big-list")),
        // NSH's own way to scroll from accessibility: its scroll bar element (AXIncrement, and
        // a settable value).
        ("big-list-scrollbar-increment", 0.6, |_| {
            let Some(list) = find("big-list") else { return json!({"found": "missing"}) };
            let Some(bar) = kids_of(&list).into_iter().find(|k| get(k, "AXRole").as_deref() == Some("AXScrollBar")) else { return json!({"bar": "missing"}) };
            let before = get(&bar, "AXValue");
            axdump::perform(&bar, "AXIncrement");
            json!({"before": before, "after": get(&bar, "AXValue"), "settable_value": axdump::settable(&bar, "AXValue")})
        }),
        ("big-list-after-increment", 0.1, |d| { let v = count_rows("big-list"); dump("basics-big-list-scrolled", d); v }),
        // Tasks
        ("tab-tasks", 1.0, |_| tab("tasks")),
        ("dump-tasks", 0.1, |d| { let mut v = dump("tasks", d); v["views"] = views("tasks", d); v }),
        ("task-ids", 0.1, |_| {
            let keys = ["task-input", "task-add", "task-add-10k", "task-summary", "task-list", "task-1", "task-1-done", "task-1-delete"];
            json!(keys.iter().map(|k| (k.to_string(), json!(found_by(k)))).collect::<Map<_, _>>())
        }),
        ("press-task-1-done", 0.6, |_| json!({"before": read("task-1-done"), "press": act("task-1-done", "AXPress")})),
        ("task-1-after", 0.1, |_| json!({"done": read("task-1-done"), "summary": text_of("task-summary")})),
        ("set-task-input", 0.3, |_| set_value("task-input", &ns("Added through AX"), "AXValue")),
        ("confirm-task-input", 0.6, |_| act("task-input", "AXConfirm")),
        ("tasks-after-confirm", 0.1, |_| json!({"summary": text_of("task-summary"), "input": read("task-input")})),
        ("type-task", 0.3, |_| type_into("task-input", "Typed task")),
        ("submit-typed-task", 0.6, |_| {
            // Return, as key handling sends it: doCommandBySelector:(insertNewline:) to the field
            // editor (in-process), which asks the field's delegate (NSH's) first.
            let Some(e) = find("task-input") else { return json!({"found": "missing"}) };
            let v = view_of(&e);
            let w: Option<Retained<AnyObject>> = unsafe { msg_send![&*v, window] };
            let r: Option<Retained<AnyObject>> = w.and_then(|w| unsafe { msg_send![&*w, firstResponder] });
            if let Some(r) = r {
                let _: () = unsafe { msg_send![&*r, doCommandBySelector: objc2::sel!(insertNewline:)] };
                json!({"responder": axdump::class_name(&r)})
            } else {
                json!({"responder": null})
            }
        }),
        ("tasks-after-typing", 0.1, |d| { let v = json!({"summary": text_of("task-summary"), "rows": count_rows("task-list")}); dump("tasks-after", d); v }),
        // Text
        ("tab-text", 1.0, |_| tab("text")),
        ("dump-text", 0.1, |d| { let mut v = dump("text", d); v["views"] = views("text", d); v }),
        ("type-rtl", 0.4, |_| type_into("rtl-input", " עוד")),
        ("text-after", 0.1, |_| json!({"echo": text_of("rtl-echo"), "rtl": read("rtl-input")})),
        // Controls
        ("tab-controls", 1.0, |_| tab("controls")),
        ("dump-controls", 0.1, |d| { let mut v = dump("controls", d); v["views"] = views("controls", d); v }),
        ("control-ids", 0.1, |_| {
            let keys = ["heading", "switch", "checkbox", "slider", "select", "press-me", "password", "notes", "status", "scroll"];
            json!(keys.iter().map(|k| (k.to_string(), json!(found_by(k)))).collect::<Map<_, _>>())
        }),
        ("press-switch", 0.4, |_| json!({"before": read("switch"), "press": act("switch", "AXPress")})),
        ("press-checkbox", 0.4, |_| json!({"before": read("checkbox"), "press": act("checkbox", "AXPress")})),
        ("increment-slider", 0.4, |_| json!({"before": read("slider"), "inc": act("slider", "AXIncrement")})),
        ("set-slider", 0.4, |_| json!({"after_inc": read("slider"), "set": set_value("slider", &num(75.0), "AXValue")})),
        ("press-button", 0.4, |_| act("press-me", "AXPress")),
        // What a client is told it may set on NSH's views, through the methods (what the
        // accessibility server asks NSView-based elements), and what setting the value does.
        ("settable-methods", 0.1, |_| {
            let mut m = Map::new();
            for key in ["slider", "switch", "press-me", "select", "scroll"] {
                if let Some(e) = find(key) {
                    m.insert(key.into(), json!({
                        "setAccessibilityValue:": axdump::allowed(&e, sel!(setAccessibilityValue:)),
                        "setAccessibilityFocused:": axdump::allowed(&e, sel!(setAccessibilityFocused:)),
                        "accessibilityPerformScrollToVisible": axdump::allowed(&e, sel!(accessibilityPerformScrollToVisible)),
                    }));
                }
            }
            json!(m)
        }),
        ("set-slider-through-method", 0.4, |_| {
            let Some(e) = find("slider") else { return json!({"found": "missing"}) };
            let v = num(75.0);
            let _: () = unsafe { msg_send![&*e, setAccessibilityValue: &*v] };
            json!({"ax_value_after": get(&e, "AXValue")})
        }),
        ("slider-status-after-set", 0.1, |_| json!({"status": text_of("status")})),
        ("focus-button-through-method", 0.3, |_| {
            let Some(e) = find("press-me") else { return json!({"found": "missing"}) };
            let _: () = unsafe { msg_send![&*e, setAccessibilityFocused: Bool::YES] };
            json!({"first_responder": first_responder(), "ax_focused_after": get(&e, "AXFocused")})
        }),
        ("set-password", 0.3, |_| set_value("password", &ns("s3cret!"), "AXValue")),
        ("set-notes", 0.3, |_| set_value("notes", &ns("Notes set\nthrough AX"), "AXValue")),
        ("status-after", 0.1, |_| json!({"status": text_of("status"), "switch": read("switch"), "checkbox": read("checkbox"), "slider": read("slider"), "password": read("password"), "notes": read("notes")})),
        ("type-notes", 0.4, |_| type_into("notes", " typed")),
        ("notes-after-typing", 0.1, |_| json!({"status": text_of("status"), "notes": read("notes")})),
        ("select-show-menu", 0.8, |_| json!({"before": read("select"), "show_menu": act("select", "AXShowMenu")})),
        ("select-open", 0.1, |d| { let v = dump("controls-select-open", d); json!({"dump": v, "windows": views("controls-select-open", d)}) }),
        ("select-press", 0.8, |_| act("select", "AXPress")),
        ("select-open-after-press", 0.1, |d| dump("controls-select-press", d)),
        ("select-pick-large", 0.8, |_| act("Large", "AXPress")),
        ("controls-after", 0.1, |d| { let v = json!({"status": text_of("status"), "select": read("select")}); dump("controls-after", d); v }),
        ("scroll-view-page-down", 0.6, |_| act("scroll", "AXScrollDownByPage")),
        ("scroll-view-after", 0.1, |_| count_rows("scroll")),
        // The rest of the screens
        ("tab-visuals", 1.0, |_| tab("visuals")),
        ("dump-visuals", 0.1, |d| dump("visuals", d)),
        ("tab-motion", 1.5, |_| tab("motion")),
        ("dump-motion", 0.1, |d| dump("motion", d)),
        ("tab-scroll", 1.0, |_| tab("scroll")),
        ("dump-scroll", 0.1, |d| { let mut v = dump("scroll", d); v["views"] = views("scroll", d); v }),
        ("focus-at-end", 0.1, |_| json!({"first_responder": first_responder()})),
    ]
}
