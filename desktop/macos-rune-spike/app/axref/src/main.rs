//! Reference: a plain AppKit window with the same controls the demo hosts (text field, password
//! field, text view, switch, slider, button, pop-up), dumped through the same in-process
//! accessibility walker, so Rune-drawn, hosted and plain AppKit controls can be compared.
//!
//!     axref OUTDIR      (writes ax-appkit-reference.json and .txt, then quits)
//!
//! The window opens without activating the app (no focus is taken) and closes after the dump.

#[cfg(target_os = "macos")]
fn main() {
    use objc2::rc::Retained;
    use objc2::runtime::AnyObject;
    use objc2::{MainThreadMarker, msg_send};
    use objc2_app_kit::{NSApplication, NSApplicationActivationPolicy, NSBackingStoreType, NSTextField, NSTextView, NSView, NSWindow, NSWindowStyleMask};
    use objc2_foundation::{NSPoint, NSRect, NSSize, NSString};

    if std::env::args().nth(1).as_deref() == Some("--scroll") { return scroll_reference() }
    if std::env::args().nth(1).as_deref() == Some("--scroll-trace") { return scroll_trace(std::env::args().nth(2).unwrap_or_else(|| "trace-appkit.json".into())) }
    let out = std::path::PathBuf::from(std::env::args().nth(1).unwrap_or_else(|| ".".into()));
    let mtm = MainThreadMarker::new().expect("main thread");
    let app = NSApplication::sharedApplication(mtm);
    app.setActivationPolicy(NSApplicationActivationPolicy::Accessory);
    let rect = |x: f64, y: f64, w: f64, h: f64| NSRect::new(NSPoint::new(x, y), NSSize::new(w, h));
    let win = unsafe {
        NSWindow::initWithContentRect_styleMask_backing_defer(mtm.alloc(), rect(60.0, 60.0, 420.0, 330.0),
            NSWindowStyleMask::Titled | NSWindowStyleMask::Closable, NSBackingStoreType::Buffered, false)
    };
    unsafe { win.setReleasedWhenClosed(false) };
    win.setTitle(&NSString::from_str("AppKit reference"));
    let content = win.contentView().unwrap();
    let add = |v: &NSView, id: &str| {
        unsafe { let _: () = msg_send![v, setAccessibilityIdentifier: &*NSString::from_str(id)]; }
        content.addSubview(v);
    };
    let label = NSTextField::labelWithString(&NSString::from_str("Name"), mtm);
    label.setFrame(rect(20.0, 290.0, 80.0, 20.0));
    add(&label, "ref-label");
    let tf = NSTextField::initWithFrame(mtm.alloc(), rect(100.0, 288.0, 280.0, 24.0));
    tf.setPlaceholderString(Some(&NSString::from_str("Type here")));
    tf.setStringValue(&NSString::from_str("Native and Rune share this text"));
    add(&tf, "ref-single");
    let mk = |cls: &str, frame: NSRect| -> Retained<NSView> {
        unsafe {
            let c = objc2::runtime::AnyClass::get(&std::ffi::CString::new(cls).unwrap()).unwrap();
            let a: objc2::rc::Allocated<AnyObject> = msg_send![c, alloc];
            let v: Retained<AnyObject> = msg_send![a, initWithFrame: frame];
            Retained::cast_unchecked(v)
        }
    };
    let secure: Retained<NSTextField> = unsafe { Retained::cast_unchecked(mk("NSSecureTextField", rect(100.0, 254.0, 280.0, 24.0))) };
    secure.setPlaceholderString(Some(&NSString::from_str("Password")));
    add(&secure, "ref-secure");
    let scroll = NSTextView::scrollableTextView(mtm);
    scroll.setFrame(rect(100.0, 170.0, 280.0, 70.0));
    let tv: Retained<NSTextView> = unsafe { let d: Retained<AnyObject> = msg_send![&*scroll, documentView]; Retained::cast_unchecked(d) };
    tv.setString(&NSString::from_str("A multi-line field.\nSecond line."));
    unsafe { let _: () = msg_send![&*tv, setAccessibilityIdentifier: &*NSString::from_str("ref-multi")]; }
    content.addSubview(&scroll);
    let sw = mk("NSSwitch", rect(100.0, 130.0, 50.0, 26.0));
    unsafe { let _: () = msg_send![&*sw, setState: 1isize]; let _: () = msg_send![&*sw, setAccessibilityLabel: &*NSString::from_str("Native switch")]; }
    add(&sw, "ref-switch");
    let sl = mk("NSSlider", rect(100.0, 100.0, 200.0, 24.0));
    unsafe { let _: () = msg_send![&*sl, setMaxValue: 100.0f64]; let _: () = msg_send![&*sl, setDoubleValue: 40.0f64]; let _: () = msg_send![&*sl, setAccessibilityLabel: &*NSString::from_str("Native slider")]; }
    add(&sl, "ref-slider");
    let bt = mk("NSButton", rect(100.0, 60.0, 140.0, 30.0));
    unsafe { let _: () = msg_send![&*bt, setBezelStyle: 1isize]; let _: () = msg_send![&*bt, setTitle: &*NSString::from_str("Native button")]; }
    add(&bt, "ref-button");
    let pu: Retained<NSView> = unsafe {
        let a: objc2::rc::Allocated<AnyObject> = msg_send![objc2::class!(NSPopUpButton), alloc];
        let v: Retained<AnyObject> = msg_send![a, initWithFrame: rect(100.0, 20.0, 140.0, 26.0), pullsDown: false];
        for it in ["Small", "Medium", "Large"] { let _: () = msg_send![&*v, addItemWithTitle: &*NSString::from_str(it)]; }
        let _: () = msg_send![&*v, selectItemAtIndex: 1isize];
        let _: () = msg_send![&*v, setAccessibilityLabel: &*NSString::from_str("Native size")];
        Retained::cast_unchecked(v)
    };
    add(&pu, "ref-popup");
    win.orderFrontRegardless();

    let w2 = win.clone();
    let block = block2::RcBlock::new(move |_t: std::ptr::NonNull<objc2_foundation::NSTimer>| {
        let app_obj: Retained<AnyObject> = unsafe { Retained::cast_unchecked(NSApplication::sharedApplication(MainThreadMarker::new().unwrap())) };
        let tree = axdump::app_tree(&app_obj, 40, 80);
        let mut outline = String::new();
        axdump::outline(&tree, 0, &mut outline);
        let _ = std::fs::create_dir_all(&out);
        let _ = std::fs::write(out.join("ax-appkit-reference.json"), serde_json::to_string_pretty(&tree).unwrap());
        let _ = std::fs::write(out.join("ax-appkit-reference.txt"), &outline);
        // The same in-process actions as the demo's self-test.
        let mut res = vec![];
        if let Some(e) = axdump::find_in_windows(&app_obj, "ref-switch") { axdump::perform(&e, "AXPress"); res.push(format!("switch after AXPress: {:?}", axdump::attr(&e, "AXValue").map(|v| axdump::describe(&v, 0)))); }
        if let Some(e) = axdump::find_in_windows(&app_obj, "ref-slider") { axdump::perform(&e, "AXIncrement"); res.push(format!("slider after AXIncrement: {:?}", axdump::attr(&e, "AXValue").map(|v| axdump::describe(&v, 0)))); }
        if let Some(e) = axdump::find_in_windows(&app_obj, "ref-single") { axdump::set_attr(&e, "AXValue", &NSString::from_str("Set through AX")); res.push(format!("text after set AXValue: {:?}", axdump::attr(&e, "AXValue").map(|v| axdump::describe(&v, 0)))); }
        let _ = std::fs::write(out.join("axref-actions.txt"), res.join("\n") + "\n");
        w2.close();
        std::process::exit(0);
    });
    unsafe { let _ = objc2_foundation::NSTimer::scheduledTimerWithTimeInterval_repeats_block(1.0, false, &block); }
    app.run();
}

/// `axref --scroll`: the AppKit feel to compare Rune's scrolling with, by hand. The same content
/// as the demo's Scroll tab: a 1,000-row list in an `NSScrollView` (rows are plain label views,
/// stacked; AppKit's own elastic edges and momentum), and a 50-row list nested in a 40-row list.
/// A normal app window: it stays open until closed.
#[cfg(target_os = "macos")]
fn scroll_reference() {
    use objc2::rc::Retained;
    use objc2::MainThreadMarker;
    use objc2_app_kit::{NSApplication, NSApplicationActivationPolicy, NSBackingStoreType, NSScrollView, NSTextField, NSView, NSWindow, NSWindowStyleMask};
    use objc2_foundation::{NSPoint, NSRect, NSSize, NSString};

    let mtm = MainThreadMarker::new().expect("main thread");
    let app = NSApplication::sharedApplication(mtm);
    app.setActivationPolicy(NSApplicationActivationPolicy::Regular);
    let rect = |x: f64, y: f64, w: f64, h: f64| NSRect::new(NSPoint::new(x, y), NSSize::new(w, h));
    let win = unsafe {
        NSWindow::initWithContentRect_styleMask_backing_defer(mtm.alloc(), rect(80.0, 80.0, 1000.0, 760.0),
            NSWindowStyleMask::Titled | NSWindowStyleMask::Closable | NSWindowStyleMask::Resizable | NSWindowStyleMask::Miniaturizable,
            NSBackingStoreType::Buffered, false)
    };
    unsafe { win.setReleasedWhenClosed(false) };
    win.setTitle(&NSString::from_str("AppKit scroll reference"));
    let content = win.contentView().unwrap();
    const ROW: f64 = 28.0;
    // A scroll view whose document is `n` label rows, stacked from the top (AppKit's y grows up).
    let list = |frame: NSRect, n: usize, extra: Option<(usize, Retained<NSScrollView>)>| -> Retained<NSScrollView> {
        let sv = NSScrollView::initWithFrame(mtm.alloc(), frame);
        sv.setHasVerticalScroller(true);
        sv.setAutohidesScrollers(true);
        let inner_h = extra.as_ref().map(|(_, v)| v.frame().size.height + 8.0).unwrap_or(0.0);
        let total = n as f64 * ROW + inner_h;
        let doc = NSView::initWithFrame(mtm.alloc(), rect(0.0, 0.0, frame.size.width, total));
        let mut y = total;
        for i in 0..n {
            if let Some((at, v)) = &extra && *at == i {
                y -= inner_h;
                v.setFrameOrigin(NSPoint::new(8.0, y + 4.0));
                doc.addSubview(v);
            }
            y -= ROW;
            let l = NSTextField::labelWithString(&NSString::from_str(&format!("Row {}        {}", i + 1, (i * 7919) % 1000)), mtm);
            l.setFrame(rect(12.0, y + 5.0, frame.size.width - 24.0, 18.0));
            doc.addSubview(&l);
        }
        sv.setDocumentView(Some(&doc));
        // Start at the top.
        let clip = sv.contentView();
        clip.scrollToPoint(NSPoint::new(0.0, total - frame.size.height));
        sv.reflectScrolledClipView(&clip);
        sv
    };
    let main = list(rect(16.0, 16.0, 630.0, 700.0), 1000, None);
    main.setAutoresizingMask(objc2_app_kit::NSAutoresizingMaskOptions::ViewWidthSizable | objc2_app_kit::NSAutoresizingMaskOptions::ViewHeightSizable);
    content.addSubview(&main);
    let inner = list(rect(0.0, 0.0, 300.0, 220.0), 50, None);
    let outer = list(rect(662.0, 16.0, 320.0, 700.0), 40, Some((15, inner)));
    outer.setAutoresizingMask(objc2_app_kit::NSAutoresizingMaskOptions::ViewMinXMargin | objc2_app_kit::NSAutoresizingMaskOptions::ViewHeightSizable);
    content.addSubview(&outer);
    let label = NSTextField::labelWithString(&NSString::from_str("1,000 rows in an NSScrollView (left); a 50-row list nested in a 40-row list (right)"), mtm);
    label.setFrame(rect(16.0, 724.0, 900.0, 20.0));
    label.setAutoresizingMask(objc2_app_kit::NSAutoresizingMaskOptions::ViewMinYMargin);
    content.addSubview(&label);
    if std::env::var("RUNE_OPEN_INACTIVE").is_ok_and(|v| v == "1") {
        win.orderFrontRegardless();
        // Unattended smoke test: report the scroll geometry and quit.
        let (m, o) = (main.clone(), outer.clone());
        let block = block2::RcBlock::new(move |_t: std::ptr::NonNull<objc2_foundation::NSTimer>| {
            let d = |s: &NSScrollView| { let b = s.contentView().bounds(); let doc = s.documentView().map(|d| d.frame().size.height).unwrap_or(0.0); (b.origin.y, b.size.height, doc) };
            println!("main {:?} outer {:?} elastic {:?}", d(&m), d(&o), m.verticalScrollElasticity());
            std::process::exit(0);
        });
        unsafe { let _ = objc2_foundation::NSTimer::scheduledTimerWithTimeInterval_repeats_block(1.0, false, &block); }
    } else {
        win.makeKeyAndOrderFront(None);
        #[allow(deprecated)]
        app.activateIgnoringOtherApps(true);
    }
    // Quit when the window closes.
    let center = objc2_foundation::NSNotificationCenter::defaultCenter();
    let block = block2::RcBlock::new(|_n: std::ptr::NonNull<objc2_foundation::NSNotification>| std::process::exit(0));
    unsafe { let _ = center.addObserverForName_object_queue_usingBlock(Some(objc2_app_kit::NSWindowWillCloseNotification), Some(&win), None, &block); }
    app.run();
}

/// `axref --scroll-trace OUT.json`: the same synthetic gesture as dev/scroll_trace.py, handed to an
/// `NSScrollView` in this process by calling its `scrollWheel:` with NSEvents built from
/// CGEvents (nothing is posted to the system), sampling the clip view's origin every 1/120 s.
/// Scroll events built this way carry the phase fields AppKit reads for elastic scrolling.
#[cfg(target_os = "macos")]
fn scroll_trace(out: String) {
    use objc2::rc::Retained;
    use objc2::runtime::AnyObject;
    use objc2::{MainThreadMarker, msg_send};
    use objc2_app_kit::{NSApplication, NSApplicationActivationPolicy, NSBackingStoreType, NSScrollView, NSView, NSWindow, NSWindowStyleMask};
    use objc2_foundation::{NSPoint, NSRect, NSSize, NSString};
    use std::cell::RefCell;
    use std::rc::Rc;

    #[link(name = "ApplicationServices", kind = "framework")]
    unsafe extern "C" {
        fn CGEventCreateScrollWheelEvent2(source: *const std::ffi::c_void, units: u32, count: u32, w1: i32, w2: i32, w3: i32) -> *mut std::ffi::c_void;
        fn CGEventSetIntegerValueField(ev: *mut std::ffi::c_void, field: u32, value: i64);
        fn CGEventSetDoubleValueField(ev: *mut std::ffi::c_void, field: u32, value: f64);
        fn CFRelease(cf: *const std::ffi::c_void);
    }
    // CGEventField numbers (CGEventTypes.h).
    const DELTA_AXIS1: u32 = 11; const POINT_DELTA_AXIS1: u32 = 96; const FIXED_DELTA_AXIS1: u32 = 93;
    const IS_CONTINUOUS: u32 = 88; const SCROLL_PHASE: u32 = 99; const MOMENTUM_PHASE: u32 = 123;

    let mtm = MainThreadMarker::new().expect("main thread");
    let app = NSApplication::sharedApplication(mtm);
    app.setActivationPolicy(NSApplicationActivationPolicy::Accessory);
    let rect = |x: f64, y: f64, w: f64, h: f64| NSRect::new(NSPoint::new(x, y), NSSize::new(w, h));
    let win = unsafe {
        NSWindow::initWithContentRect_styleMask_backing_defer(mtm.alloc(), rect(80.0, 80.0, 660.0, 700.0),
            NSWindowStyleMask::Titled, NSBackingStoreType::Buffered, false)
    };
    unsafe { win.setReleasedWhenClosed(false) };
    win.setTitle(&NSString::from_str("AppKit scroll trace"));
    let sv = NSScrollView::initWithFrame(mtm.alloc(), rect(0.0, 0.0, 636.0, 666.0));
    sv.setHasVerticalScroller(true);
    let total = 1000.0 * 28.0;
    let doc = NSView::initWithFrame(mtm.alloc(), rect(0.0, 0.0, 636.0, total));
    sv.setDocumentView(Some(&doc));
    win.contentView().unwrap().addSubview(&sv);
    let clip = sv.contentView();
    let top = total - 666.0;
    // AXREF_TRACE_MID=1 starts mid-list, to check that the events are taken at all.
    let start = if std::env::var("AXREF_TRACE_MID").is_ok() { top - 5000.0 } else { top };
    clip.scrollToPoint(NSPoint::new(0.0, start));
    sv.reflectScrolledClipView(&clip);
    win.orderFrontRegardless();

    // The trace: (phase, momentum phase, dy) per 1/120 s tick; None = no event that tick.
    let mut trace: Vec<Option<(i64, i64, f64)>> = vec![None; 3];
    trace.push(Some((1, 0, 0.0)));
    for _ in 0..10 { trace.push(Some((4, 0, 12.0))) }
    trace.push(Some((8, 0, 0.0)));
    trace.push(None);
    trace.push(Some((0, 1, 11.0)));
    let mut d = 11.0f64;
    while d > 0.3 { d *= 0.95; trace.push(Some((0, 2, (d * 100.0).round() / 100.0))) }
    trace.push(Some((0, 3, 0.0)));
    for _ in 0..90 { trace.push(None) }
    let trace = Rc::new(trace);
    let samples: Rc<RefCell<Vec<serde_json::Value>>> = Rc::new(RefCell::new(vec![]));
    let tick = Rc::new(RefCell::new(0usize));
    let t0 = std::time::Instant::now();
    let (sv2, clip2, tr, sm, tk) = (sv.clone(), clip.clone(), trace.clone(), samples.clone(), tick.clone());
    let block = block2::RcBlock::new(move |timer: std::ptr::NonNull<objc2_foundation::NSTimer>| {
        let i = { let mut t = tk.borrow_mut(); let v = *t; *t += 1; v };
        if i >= tr.len() {
            unsafe { timer.as_ref().invalidate() };
            let json = serde_json::json!({"mode": "appkit", "note": "NSScrollView fed the same trace in-process; offset = distance from the top (negative = pulled past it)", "frames": *sm.borrow()});
            let _ = std::fs::write(&out, serde_json::to_string_pretty(&json).unwrap());
            std::process::exit(0);
        }
        let ev = tr[i];
        if let Some((phase, momentum, dy)) = ev {
            unsafe {
                let cg = CGEventCreateScrollWheelEvent2(std::ptr::null(), 0 /* pixel */, 1, dy.round() as i32, 0, 0);
                CGEventSetIntegerValueField(cg, IS_CONTINUOUS, 1);
                CGEventSetIntegerValueField(cg, DELTA_AXIS1, dy.signum() as i64);
                CGEventSetDoubleValueField(cg, POINT_DELTA_AXIS1, dy);
                CGEventSetDoubleValueField(cg, FIXED_DELTA_AXIS1, dy / 10.0);
                CGEventSetIntegerValueField(cg, SCROLL_PHASE, phase);
                CGEventSetIntegerValueField(cg, MOMENTUM_PHASE, momentum);
                let nse: Option<Retained<AnyObject>> = msg_send![objc2::class!(NSEvent), eventWithCGEvent: cg];
                if let Some(nse) = nse { let _: () = msg_send![&*sv2, scrollWheel: &*nse]; }
                CFRelease(cg);
            }
        }
        let y = clip2.bounds().origin.y;
        sm.borrow_mut().push(serde_json::json!({"t": t0.elapsed().as_secs_f64(), "tick": i, "ev": ev.map(|e| if e.1 > 0 { format!("momentum{}", e.1) } else { format!("phase{}", e.0) }),
            "dy": ev.map(|e| e.2), "offset": ((top - y) * 100.0).round() / 100.0}));
    });
    unsafe { let _ = objc2_foundation::NSTimer::scheduledTimerWithTimeInterval_repeats_block(1.0 / 120.0, true, &block); }
    app.run();
}

#[cfg(not(target_os = "macos"))]
fn main() { eprintln!("macOS only") }
