//! Native AppKit controls hosted in the Rune window through `El::native_view`, bound to Rune state
//! both ways. macOS only; elsewhere every constructor returns `None` and the demo uses Rune's own
//! controls.
//!
//! The pattern, per control:
//! - **State to native:** `sync_*` runs in the view (the view sees the latest state). It writes to
//!   the AppKit object only when the value differs, so an unchanged state never moves the caret,
//!   and restores the caret after a programmatic text change.
//! - **Native to state:** a `Bridge` object (one Objective-C class) is the delegate and the
//!   target of every hosted control. Its callbacks push an `Ev` into a main-thread queue and wake
//!   Rune; the app's `poll` drains the queue into the state at the start of the next frame.
//! - **Layout, clipping, opacity, z-order, Tab order:** Rune's `El::native_view` does it. The Rune
//!   element draws the box (fill, border, radius); the AppKit control is borderless and
//!   transparent inside it.

#![allow(clippy::missing_safety_doc)]

use std::cell::{Cell, RefCell};

#[derive(Clone, Debug, PartialEq)]
pub enum Ev {
    /// The text changed by user input (typing, input method, dictation, paste, undo, Writing Tools…).
    Text { id: u32, text: String, sel: (usize, usize) },
    /// The selection moved (byte offsets, anchor..focus).
    Sel { id: u32, sel: (usize, usize) },
    /// Return in a single-line field.
    Submit { id: u32 },
    /// The field gained (`true`) or lost first responder.
    Focus { id: u32, on: bool },
    /// A control's value: switch 0/1, slider value, pop-up index, button press count +1.
    Value { id: u32, v: f64 },
}

thread_local! {
    static QUEUE: RefCell<Vec<Ev>> = const { RefCell::new(Vec::new()) };
    static WAKER: RefCell<Option<rune::Waker>> = const { RefCell::new(None) };
    static EVENTS_SEEN: Cell<u64> = const { Cell::new(0) };
}

pub fn set_waker(w: rune::Waker) { WAKER.with(|c| *c.borrow_mut() = Some(w)) }

pub fn drain() -> Vec<Ev> { QUEUE.with(|q| std::mem::take(&mut *q.borrow_mut())) }

pub fn events_seen() -> u64 { EVENTS_SEEN.with(Cell::get) }

#[allow(dead_code)]
fn push(ev: Ev) {
    if std::env::var_os("DEMO_NATIVE_TRACE").is_some() { eprintln!("native event {ev:?}") }
    EVENTS_SEEN.with(|c| c.set(c.get() + 1));
    QUEUE.with(|q| q.borrow_mut().push(ev));
    let w = WAKER.with(|c| c.borrow().clone());
    if let Some(w) = w { w() }
}

/// Byte offset in `s` to UTF-16 offset, and back (AppKit counts UTF-16 units; Rune bytes).
pub fn byte_to_u16(s: &str, b: usize) -> usize { s[..b.min(s.len())].encode_utf16().count() }
pub fn u16_to_byte(s: &str, u: usize) -> usize {
    let mut n = 0;
    for (i, ch) in s.char_indices() {
        if n >= u { return i }
        n += ch.len_utf16();
    }
    s.len()
}

/// Theme values the hosted control takes, from Rune's theme.
#[derive(Clone, Copy, Debug)]
pub struct Look {
    pub font_size: f64,
    pub text: rune::Color,
    pub placeholder: rune::Color,
    pub accent: rune::Color,
    pub dark: bool,
}

#[cfg(target_os = "macos")]
pub use imp::*;

#[cfg(target_os = "macos")]
mod imp {
    use super::*;
    use objc2::rc::{Allocated, Retained};
    use objc2::runtime::{AnyObject, Bool, NSObject, Sel};
    use objc2::{AnyThread, DefinedClass, MainThreadMarker, MainThreadOnly, define_class, msg_send, sel};
    use objc2_app_kit::{NSColor, NSFont, NSScrollView, NSTextField, NSTextView, NSView};
    use objc2_foundation::{NSNotification, NSRange, NSString};
    use rune::NativeView;
    use rune::raw_window_handle::{HasWindowHandle, RawWindowHandle};
    use std::collections::HashMap;

    pub struct BridgeIvars { id: u32 }

    define_class!(
        // SAFETY: NSObject has no subclassing requirements; Bridge does not implement Drop.
        #[unsafe(super(NSObject))]
        #[thread_kind = MainThreadOnly]
        #[name = "RougeNativeBridge"]
        #[ivars = BridgeIvars]
        pub struct Bridge;

        impl Bridge {
            // NSTextField delegate (NSControlTextEditingDelegate).
            #[unsafe(method(controlTextDidChange:))]
            fn control_text_did_change(&self, note: &NSNotification) {
                let Some(obj) = note.object() else { return };
                let field: &NSTextField = unsafe { &*(Retained::as_ptr(&obj) as *const NSTextField) };
                let text = field.stringValue().to_string();
                let sel = field_editor_sel(field, &text).unwrap_or((text.len(), text.len()));
                push(Ev::Text { id: self.ivars().id, text, sel });
            }

            #[unsafe(method(controlTextDidBeginEditing:))]
            fn control_begin(&self, _note: &NSNotification) { push(Ev::Focus { id: self.ivars().id, on: true }) }

            #[unsafe(method(controlTextDidEndEditing:))]
            fn control_end(&self, _note: &NSNotification) { push(Ev::Focus { id: self.ivars().id, on: false }) }

            #[unsafe(method(control:textView:doCommandBySelector:))]
            fn control_command(&self, _control: &AnyObject, _tv: &AnyObject, cmd: Sel) -> Bool {
                if cmd == sel!(insertNewline:) {
                    push(Ev::Submit { id: self.ivars().id });
                    return Bool::YES;
                }
                Bool::NO
            }

            // NSTextView delegate (multi-line field).
            #[unsafe(method(textDidChange:))]
            fn text_did_change(&self, note: &NSNotification) {
                let Some(obj) = note.object() else { return };
                let tv: &NSTextView = unsafe { &*(Retained::as_ptr(&obj) as *const NSTextView) };
                let text = tv.string().to_string();
                let sel = tv_sel(tv, &text);
                push(Ev::Text { id: self.ivars().id, text, sel });
            }

            #[unsafe(method(textViewDidChangeSelection:))]
            fn tv_selection(&self, note: &NSNotification) {
                let Some(obj) = note.object() else { return };
                let tv: &NSTextView = unsafe { &*(Retained::as_ptr(&obj) as *const NSTextView) };
                let text = tv.string().to_string();
                push(Ev::Sel { id: self.ivars().id, sel: tv_sel(tv, &text) });
            }

            #[unsafe(method(textDidBeginEditing:))]
            fn tv_begin(&self, _note: &NSNotification) { push(Ev::Focus { id: self.ivars().id, on: true }) }

            #[unsafe(method(textDidEndEditing:))]
            fn tv_end(&self, _note: &NSNotification) { push(Ev::Focus { id: self.ivars().id, on: false }) }

            /// Tab and Shift-Tab leave a multi-line text view (which would otherwise insert a tab)
            /// through the window's key-view loop, which Rune's sentinel views hand back to Rune.
            #[unsafe(method(textView:doCommandBySelector:))]
            fn tv_command(&self, tv: &NSTextView, cmd: Sel) -> Bool {
                if cmd == sel!(insertTab:) || cmd == sel!(insertBacktab:) {
                    if let Some(w) = tv.window() {
                        if cmd == sel!(insertTab:) { w.selectNextKeyView(None) } else { w.selectPreviousKeyView(None) }
                    }
                    return Bool::YES;
                }
                Bool::NO
            }

            /// Selection changes inside single-line fields come from the shared field editor; one
            /// observer (id 0) maps the field editor's delegate back to the field's id.
            #[unsafe(method(fieldEditorSelection:))]
            fn field_editor_selection(&self, note: &NSNotification) {
                let Some(obj) = note.object() else { return };
                let tv: &NSTextView = unsafe { &*(Retained::as_ptr(&obj) as *const NSTextView) };
                let del: Option<Retained<AnyObject>> = unsafe { msg_send![tv, delegate] };
                let Some(del) = del else { return };
                let key = Retained::as_ptr(&del) as usize;
                let Some(id) = FIELDS.with(|m| m.borrow().get(&key).copied()) else { return };
                let text = tv.string().to_string();
                push(Ev::Sel { id, sel: tv_sel(tv, &text) });
            }

            // Target-action for NSSwitch, NSSlider, NSButton, NSPopUpButton.
            #[unsafe(method(act:))]
            fn act(&self, sender: &AnyObject) {
                let id = self.ivars().id;
                let cls = sender.class().name().to_string_lossy().into_owned();
                let v: f64 = match cls.as_str() {
                    "NSSwitch" => { let s: isize = unsafe { msg_send![sender, state] }; s as f64 }
                    "NSPopUpButton" => { let i: isize = unsafe { msg_send![sender, indexOfSelectedItem] }; i as f64 }
                    "NSButton" => 1.0,
                    _ => unsafe { msg_send![sender, doubleValue] },
                };
                push(Ev::Value { id, v });
            }
        }
    );

    thread_local! {
        /// NSTextField pointer -> id, for the field-editor selection observer.
        static FIELDS: RefCell<HashMap<usize, u32>> = RefCell::new(HashMap::new());
        static OBSERVER: RefCell<Option<Retained<Bridge>>> = const { RefCell::new(None) };
    }

    impl Bridge {
        fn new(mtm: MainThreadMarker, id: u32) -> Retained<Self> {
            let this = Self::alloc(mtm).set_ivars(BridgeIvars { id });
            unsafe { msg_send![super(this), init] }
        }
    }

    fn tv_sel(tv: &NSTextView, text: &str) -> (usize, usize) {
        let r: NSRange = unsafe { msg_send![tv, selectedRange] };
        (u16_to_byte(text, r.location), u16_to_byte(text, r.location + r.length))
    }

    fn field_editor_sel(field: &NSTextField, text: &str) -> Option<(usize, usize)> {
        let ed: Option<Retained<AnyObject>> = unsafe { msg_send![field, currentEditor] };
        let ed = ed?;
        let r: NSRange = unsafe { msg_send![&*ed, selectedRange] };
        Some((u16_to_byte(text, r.location), u16_to_byte(text, r.location + r.length)))
    }

    fn ensure_observer(mtm: MainThreadMarker) {
        OBSERVER.with(|o| {
            if o.borrow().is_some() { return }
            let b = Bridge::new(mtm, 0);
            unsafe {
                let center: Retained<AnyObject> = msg_send![objc2::class!(NSNotificationCenter), defaultCenter];
                let name = NSString::from_str("NSTextViewDidChangeSelectionNotification");
                let _: () = msg_send![&*center, addObserver: &*b, selector: sel!(fieldEditorSelection:), name: &*name, object: std::ptr::null::<AnyObject>()];
            }
            *o.borrow_mut() = Some(b);
        });
    }

    pub fn ns_color(c: rune::Color) -> Retained<NSColor> {
        let e = |x: f32| -> f64 { let x = x.clamp(0.0, 1.0); (if x <= 0.003_130_8 { 12.92 * x } else { 1.055 * x.powf(1.0 / 2.4) - 0.055 }) as f64 };
        NSColor::colorWithSRGBRed_green_blue_alpha(e(c.r), e(c.g), e(c.b), c.a as f64)
    }

    /// Rune's text face on macOS is Inter (embedded) unless the app registers fonts; ask for it
    /// by name and fall back to the system font when AppKit cannot see it.
    fn font(size: f64) -> Retained<NSFont> {
        if std::env::var_os("DEMO_NATIVE_SYSTEM_FONT").is_none() {
            if let Some(f) = NSFont::fontWithName_size(&NSString::from_str("Inter"), size) { return f }
        }
        NSFont::systemFontOfSize(size)
    }

    fn container(slot: &NativeView) -> Option<Retained<NSView>> {
        let h = slot.window_handle().ok()?;
        match h.as_raw() {
            RawWindowHandle::AppKit(ak) => unsafe { Retained::retain(ak.ns_view.as_ptr().cast::<NSView>()) },
            _ => None,
        }
    }

    fn set_ax(view: &AnyObject, ident: &str, label: &str) {
        unsafe {
            let _: () = msg_send![view, setAccessibilityIdentifier: &*NSString::from_str(ident)];
            if !label.is_empty() { let _: () = msg_send![view, setAccessibilityLabel: &*NSString::from_str(label)]; }
        }
    }

    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub enum TextKind { Single, Secure, Multi }

    /// A hosted `NSTextField`, `NSSecureTextField` or `NSTextView` (in an `NSScrollView`).
    pub struct NText {
        pub id: u32,
        pub slot: NativeView,
        pub kind: TextKind,
        field: Option<Retained<NSTextField>>,
        tv: Option<Retained<NSTextView>>,
        _scroll: Option<Retained<NSScrollView>>,
        _bridge: Retained<Bridge>,
        /// The selection last seen from or written to AppKit (byte offsets).
        known_sel: Cell<(usize, usize)>,
        look: Cell<Option<(u64, bool)>>,
        pub line_height: f64,
    }

    impl NText {
        pub fn new(kind: TextKind, id: u32, ident: &str, label: &str, placeholder: &str) -> Option<Self> {
            let mtm = MainThreadMarker::new()?;
            let slot = NativeView::new();
            let host = container(&slot)?;
            let bridge = Bridge::new(mtm, id);
            ensure_observer(mtm);
            let frame = objc2_foundation::NSRect::new(objc2_foundation::NSPoint::new(0.0, 0.0), objc2_foundation::NSSize::new(200.0, 22.0));
            let (field, tv, scroll, line_height) = match kind {
                TextKind::Single | TextKind::Secure => {
                    let f: Retained<NSTextField> = if kind == TextKind::Secure {
                        let s: Retained<objc2_app_kit::NSSecureTextField> = objc2_app_kit::NSSecureTextField::initWithFrame(mtm.alloc(), frame);
                        Retained::into_super(s)
                    } else {
                        NSTextField::initWithFrame(mtm.alloc(), frame)
                    };
                    f.setEditable(true);
                    f.setSelectable(true);
                    f.setBezeled(false);
                    f.setBordered(false);
                    f.setDrawsBackground(false);
                    unsafe {
                        let _: () = msg_send![&*f, setFocusRingType: 1isize]; // NSFocusRingTypeNone
                        let _: () = msg_send![&*f, setDelegate: &*bridge];
                        let cell: Retained<AnyObject> = msg_send![&*f, cell];
                        let _: () = msg_send![&*cell, setScrollable: true];
                        let _: () = msg_send![&*cell, setUsesSingleLineMode: true];
                        let _: () = msg_send![&*cell, setLineBreakMode: 4isize]; // clipping... NSLineBreakByClipping = 2
                        let _: () = msg_send![&*cell, setLineBreakMode: 2isize];
                        if kind == TextKind::Secure {
                            // Password AutoFill hint (NSTextContent).
                            let _: () = msg_send![&*f, setContentType: &*NSString::from_str("password")];
                        }
                    }
                    f.setPlaceholderString(Some(&NSString::from_str(placeholder)));
                    set_ax(&f, ident, label);
                    host.addSubview(&f);
                    FIELDS.with(|m| m.borrow_mut().insert(Retained::as_ptr(&f) as usize, id));
                    let h = f.fittingSize().height.ceil().max(16.0);
                    (Some(f), None, None, h)
                }
                TextKind::Multi => {
                    let scroll = NSTextView::scrollableTextView(mtm);
                    let tv: Retained<NSTextView> = unsafe {
                        let d: Retained<AnyObject> = msg_send![&*scroll, documentView];
                        Retained::cast_unchecked(d)
                    };
                    scroll.setDrawsBackground(false);
                    scroll.setBorderType(objc2_app_kit::NSBorderType::NoBorder);
                    scroll.setHasVerticalScroller(true);
                    scroll.setAutohidesScrollers(true);
                    tv.setDrawsBackground(false);
                    tv.setRichText(false);
                    tv.setAllowsUndo(true);
                    unsafe {
                        let _: () = msg_send![&*tv, setDelegate: &*bridge];
                        let _: () = msg_send![&*tv, setTextContainerInset: objc2_foundation::NSSize::new(0.0, 0.0)];
                        let tc: Retained<AnyObject> = msg_send![&*tv, textContainer];
                        let _: () = msg_send![&*tc, setLineFragmentPadding: 0.0f64];
                    }
                    set_ax(&tv, ident, label);
                    host.addSubview(&scroll);
                    (None, Some(tv), Some(scroll), 0.0)
                }
            };
            Some(NText { id, slot, kind, field, tv, _scroll: scroll, _bridge: bridge, known_sel: Cell::new((0, 0)), look: Cell::new(None), line_height })
        }

        fn native_text(&self) -> String {
            match (&self.field, &self.tv) {
                (Some(f), _) => f.stringValue().to_string(),
                (_, Some(tv)) => tv.string().to_string(),
                _ => String::new(),
            }
        }

        fn editor(&self) -> Option<Retained<AnyObject>> {
            match (&self.field, &self.tv) {
                (Some(f), _) => unsafe { msg_send![&**f, currentEditor] },
                (_, Some(tv)) => Some(unsafe { Retained::cast_unchecked(tv.clone()) }),
                _ => None,
            }
        }

        fn native_sel_u16(&self) -> Option<NSRange> {
            let ed = self.editor()?;
            Some(unsafe { msg_send![&*ed, selectedRange] })
        }

        fn set_native_sel_u16(&self, r: NSRange) {
            if let Some(ed) = self.editor() { let _: () = unsafe { msg_send![&*ed, setSelectedRange: r] }; }
        }

        /// Called when AppKit reported a selection: remember it so `sync` does not echo it back.
        pub fn note_sel(&self, sel: (usize, usize)) { self.known_sel.set(sel) }

        /// State to native: text (keeping the caret), selection (only when the state moved it),
        /// and look (font, colours, appearance) when the theme changed.
        pub fn sync(&self, text: &str, sel: (usize, usize), look: &Look) {
            let key = (look.font_size.to_bits() ^ (look.text.r.to_bits() as u64) << 1 ^ (look.text.g.to_bits() as u64) << 2, look.dark);
            if self.look.get() != Some(key) {
                self.look.set(Some(key));
                self.apply_look(look);
            }
            let cur = self.native_text();
            if cur != text {
                let old = self.native_sel_u16();
                match (&self.field, &self.tv) {
                    (Some(f), _) => f.setStringValue(&NSString::from_str(text)),
                    (_, Some(tv)) => tv.setString(&NSString::from_str(text)),
                    _ => {}
                }
                // Keep the caret where it was (clamped), unless the state also moved the selection.
                let n = text.encode_utf16().count();
                if let Some(old) = old {
                    if sel == self.known_sel.get() || sel.1 > text.len() {
                        let loc = old.location.min(n);
                        self.set_native_sel_u16(NSRange::new(loc, old.length.min(n - loc)));
                    }
                }
            }
            if sel != self.known_sel.get() && sel.0 <= text.len() && sel.1 <= text.len() {
                let (a, b) = (byte_to_u16(text, sel.0.min(sel.1)), byte_to_u16(text, sel.0.max(sel.1)));
                self.set_native_sel_u16(NSRange::new(a, b - a));
                self.known_sel.set(sel);
            }
        }

        fn apply_look(&self, look: &Look) {
            let f = font(look.font_size);
            let color = ns_color(look.text);
            let appearance_name = if look.dark { "NSAppearanceNameDarkAqua" } else { "NSAppearanceNameAqua" };
            unsafe {
                let ap: Option<Retained<AnyObject>> = msg_send![objc2::class!(NSAppearance), appearanceNamed: &*NSString::from_str(appearance_name)];
                let target: &AnyObject = match (&self.field, &self._scroll) { (Some(f), _) => f, (_, Some(s)) => s, _ => return };
                let _: () = msg_send![target, setAppearance: ap.as_deref()];
            }
            match (&self.field, &self.tv) {
                (Some(field), _) => {
                    field.setFont(Some(&f));
                    field.setTextColor(Some(&color));
                    // Placeholder in the theme's secondary colour.
                    let ph = field.placeholderString().map(|s| s.to_string()).unwrap_or_default();
                    unsafe {
                        let attrs: Retained<AnyObject> = msg_send![objc2::class!(NSMutableDictionary), dictionary];
                        let _: () = msg_send![&*attrs, setObject: &*ns_color(look.placeholder), forKey: &*NSString::from_str("NSColor")];
                        let _: () = msg_send![&*attrs, setObject: &*f, forKey: &*NSString::from_str("NSFont")];
                        let a: Allocated<AnyObject> = msg_send![objc2::class!(NSAttributedString), alloc];
                        let s: Retained<AnyObject> = msg_send![a, initWithString: &*NSString::from_str(&ph), attributes: &*attrs];
                        let _: () = msg_send![&**field, setPlaceholderAttributedString: &*s];
                    }
                }
                (_, Some(tv)) => {
                    tv.setFont(Some(&f));
                    tv.setTextColor(Some(&color));
                    tv.setInsertionPointColor(Some(&color));
                    unsafe {
                        let attrs: Retained<AnyObject> = msg_send![objc2::class!(NSMutableDictionary), dictionary];
                        let _: () = msg_send![&*attrs, setObject: &*f, forKey: &*NSString::from_str("NSFont")];
                        let _: () = msg_send![&*attrs, setObject: &*color, forKey: &*NSString::from_str("NSColor")];
                        let _: () = msg_send![&**tv, setTypingAttributes: &*attrs];
                    }
                }
                _ => {}
            }
        }

        /// The AppKit view itself (for tests and the accessibility dump).
        pub fn view(&self) -> Retained<NSView> {
            match (&self.field, &self._scroll) {
                (Some(f), _) => Retained::into_super(Retained::into_super(f.clone())),
                (_, Some(s)) => Retained::into_super(s.clone()),
                _ => unreachable!(),
            }
        }

        pub fn text_view(&self) -> Option<Retained<NSTextView>> { self.tv.clone() }
        pub fn text_field(&self) -> Option<Retained<NSTextField>> { self.field.clone() }

        /// Make this field first responder (tests).
        pub fn focus(&self) -> bool {
            let v: Retained<NSView> = match (&self.field, &self.tv) {
                (Some(f), _) => Retained::into_super(Retained::into_super(f.clone())),
                (_, Some(tv)) => Retained::into_super(Retained::into_super(tv.clone())),
                _ => return false,
            };
            v.window().is_some_and(|w| w.makeFirstResponder(Some(&v)))
        }
    }

    impl Drop for NText {
        fn drop(&mut self) {
            if let Some(f) = &self.field { FIELDS.with(|m| m.borrow_mut().remove(&(Retained::as_ptr(f) as usize))); }
        }
    }

    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub enum CtlKind { Switch, Slider, Button, PopUp }

    /// A hosted `NSSwitch`, `NSSlider`, `NSButton` or `NSPopUpButton`.
    pub struct NControl {
        pub id: u32,
        pub slot: NativeView,
        pub kind: CtlKind,
        view: Retained<NSView>,
        _bridge: Retained<Bridge>,
        dark: Cell<Option<bool>>,
    }

    impl NControl {
        pub fn new(kind: CtlKind, id: u32, ident: &str, label: &str, items: &[&str]) -> Option<Self> {
            let mtm = MainThreadMarker::new()?;
            let slot = NativeView::new();
            let host = container(&slot)?;
            let bridge = Bridge::new(mtm, id);
            let frame = objc2_foundation::NSRect::new(objc2_foundation::NSPoint::new(0.0, 0.0), objc2_foundation::NSSize::new(120.0, 24.0));
            let view: Retained<NSView> = unsafe {
                let v: Retained<AnyObject> = match kind {
                    CtlKind::Switch => { let a: Allocated<AnyObject> = msg_send![objc2::class!(NSSwitch), alloc]; msg_send![a, initWithFrame: frame] }
                    CtlKind::Slider => {
                        let a: Allocated<AnyObject> = msg_send![objc2::class!(NSSlider), alloc];
                        let s: Retained<AnyObject> = msg_send![a, initWithFrame: frame];
                        let _: () = msg_send![&*s, setMinValue: 0.0f64];
                        let _: () = msg_send![&*s, setMaxValue: 100.0f64];
                        let _: () = msg_send![&*s, setContinuous: true];
                        s
                    }
                    CtlKind::Button => {
                        let a: Allocated<AnyObject> = msg_send![objc2::class!(NSButton), alloc];
                        let b: Retained<AnyObject> = msg_send![a, initWithFrame: frame];
                        let _: () = msg_send![&*b, setBezelStyle: 1isize]; // push
                        let _: () = msg_send![&*b, setTitle: &*NSString::from_str(label)];
                        b
                    }
                    CtlKind::PopUp => {
                        let a: Allocated<AnyObject> = msg_send![objc2::class!(NSPopUpButton), alloc];
                        let p: Retained<AnyObject> = msg_send![a, initWithFrame: frame, pullsDown: false];
                        for it in items { let _: () = msg_send![&*p, addItemWithTitle: &*NSString::from_str(it)]; }
                        p
                    }
                };
                let _: () = msg_send![&*v, setTarget: &*bridge];
                let _: () = msg_send![&*v, setAction: sel!(act:)];
                Retained::cast_unchecked(v)
            };
            set_ax(&view, ident, if kind == CtlKind::Button { "" } else { label });
            host.addSubview(&view);
            Some(NControl { id, slot, kind, view, _bridge: bridge, dark: Cell::new(None) })
        }

        /// The control's natural size, for the Rune element.
        pub fn size(&self) -> (f32, f32) {
            let s = self.view.fittingSize();
            (s.width.ceil() as f32, s.height.ceil() as f32)
        }

        pub fn sync(&self, v: f64, dark: bool, accent: rune::Color) {
            if self.dark.get() != Some(dark) {
                self.dark.set(Some(dark));
                unsafe {
                    let name = if dark { "NSAppearanceNameDarkAqua" } else { "NSAppearanceNameAqua" };
                    let ap: Option<Retained<AnyObject>> = msg_send![objc2::class!(NSAppearance), appearanceNamed: &*NSString::from_str(name)];
                    let _: () = msg_send![&*self.view, setAppearance: ap.as_deref()];
                    if self.kind == CtlKind::Slider || self.kind == CtlKind::Switch {
                        // Tint with Rune's accent where AppKit allows it (NSSlider.trackFillColor, macOS 10.12.2+).
                        if self.kind == CtlKind::Slider { let _: () = msg_send![&*self.view, setTrackFillColor: &*ns_color(accent)]; }
                    }
                }
            }
            let cur: f64 = unsafe {
                match self.kind {
                    CtlKind::Switch => { let s: isize = msg_send![&*self.view, state]; s as f64 }
                    CtlKind::PopUp => { let i: isize = msg_send![&*self.view, indexOfSelectedItem]; i as f64 }
                    CtlKind::Slider => msg_send![&*self.view, doubleValue],
                    CtlKind::Button => return,
                }
            };
            if (cur - v).abs() > 1e-9 {
                unsafe {
                    match self.kind {
                        CtlKind::Switch => { let _: () = msg_send![&*self.view, setState: v as isize]; }
                        CtlKind::PopUp => { let _: () = msg_send![&*self.view, selectItemAtIndex: v as isize]; }
                        CtlKind::Slider => { let _: () = msg_send![&*self.view, setDoubleValue: v]; }
                        CtlKind::Button => {}
                    }
                }
            }
        }

        pub fn view(&self) -> Retained<NSView> { self.view.clone() }
    }

    /// Unused-import guard for builds where only some kinds are used.
    #[allow(dead_code)]
    fn _unused(_: &dyn AnyThread) {}
}

/// Non-macOS stand-ins so the demo compiles everywhere; constructors return `None`.
#[cfg(not(target_os = "macos"))]
mod imp_stub {}
