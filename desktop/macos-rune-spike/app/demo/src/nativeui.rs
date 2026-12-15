//! The macOS additions to the demo: hosted native text fields and controls, their Rune-drawn
//! twins bound to the same state, and the screens that exercise them.

use rune::tok::{self, Theme, type_};
use rune::{Align, Color, Cx, El, ScrollSpec, Side, Spring, TextEdit, Tx, col, el, row, text, text_input};

use crate::native::{self, Look};
use crate::{State, button};

// Ids of hosted views; the bridge reports events with them.
pub const N_SINGLE: u32 = 1;
pub const N_MULTI: u32 = 2;
pub const N_SECURE: u32 = 3;
pub const N_NEW_TASK: u32 = 10;
pub const N_TITLE: u32 = 11;
pub const N_NOTES: u32 = 12;
pub const N_SWITCH: u32 = 20;
pub const N_SLIDER: u32 = 21;
pub const N_BUTTON: u32 = 22;
pub const N_POPUP: u32 = 23;
pub const N_PROBE: u32 = 30; // the field used by the motion, fade, transform, scroll and overlay probes
pub const N_MANY: u32 = 1000;

pub const POPUP_ITEMS: [&str; 3] = ["Small", "Medium", "Large"];

#[cfg(target_os = "macos")]
pub use native::{CtlKind, NControl, NText, TextKind};

/// Every hosted view the demo owns. Created once in `init` (they need the main thread).
#[cfg(target_os = "macos")]
#[derive(Default)]
pub struct Nat {
    pub single: Option<NText>,
    pub multi: Option<NText>,
    pub secure: Option<NText>,
    pub new_task: Option<NText>,
    pub title: Option<NText>,
    pub notes: Option<NText>,
    pub probe: Option<NText>,
    pub switch: Option<NControl>,
    pub slider: Option<NControl>,
    pub button: Option<NControl>,
    pub popup: Option<NControl>,
    pub many: Vec<NText>,
}

#[cfg(not(target_os = "macos"))]
#[derive(Default)]
pub struct Nat;

/// State the native screens use (shared by the native control and its Rune-drawn twin).
pub struct NState {
    pub single: TextEdit,
    pub multi: TextEdit,
    pub secure: TextEdit,
    pub probe: TextEdit,
    pub switch_on: bool,
    pub slider: f64,
    pub presses: u32,
    pub popup: usize,
    pub focus: Option<u32>,
    pub submits: u32,
    /// Task list fields: Rune's own (false) or native (true). DEMO_NATIVE_TASKS=1 or the toggle.
    pub native_tasks: bool,
    pub many: Vec<TextEdit>,
    // Probe toggles.
    pub wide: bool,
    pub faded: bool,
    pub transformed: bool,
    pub popover: bool,
    pub glass: bool,
}

impl Default for NState {
    fn default() -> Self {
        let many_n: usize = std::env::var("DEMO_FIELDS").ok().and_then(|v| v.parse().ok()).unwrap_or(20);
        let mut single = TextEdit::default();
        single.replace_text("Native and Rune share this text");
        let mut multi = TextEdit::default();
        multi.replace_text("A multi-line field.\nSecond line.");
        NState {
            single, multi, secure: TextEdit::default(), probe: TextEdit::default(),
            switch_on: true, slider: 40.0, presses: 0, popup: 1, focus: None, submits: 0,
            native_tasks: std::env::var("DEMO_NATIVE_TASKS").is_ok_and(|v| v == "1"),
            many: (0..many_n).map(|i| { let mut e = TextEdit::default(); e.replace_text(format!("Field {i}")); e }).collect(),
            wide: false, faded: false, transformed: false, popover: false, glass: false,
        }
    }
}

pub fn native_enabled() -> bool { cfg!(target_os = "macos") && std::env::var("DEMO_NATIVE").map_or(true, |v| v != "0") }

#[cfg(target_os = "macos")]
pub fn create() -> Nat {
    if !native_enabled() { return Nat::default() }
    let many_n: usize = std::env::var("DEMO_FIELDS").ok().and_then(|v| v.parse().ok()).unwrap_or(20);
    Nat {
        single: NText::new(TextKind::Single, N_SINGLE, "ntv-single", "Native single-line", "Type here"),
        multi: NText::new(TextKind::Multi, N_MULTI, "ntv-multi", "Native multi-line", ""),
        secure: NText::new(TextKind::Secure, N_SECURE, "ntv-secure", "Native password", "Password"),
        new_task: NText::new(TextKind::Single, N_NEW_TASK, "ntv-new-task", "New task", "New task, press Return"),
        title: NText::new(TextKind::Single, N_TITLE, "ntv-draft-title", "Title", ""),
        notes: NText::new(TextKind::Multi, N_NOTES, "ntv-draft-notes", "Notes", ""),
        probe: NText::new(TextKind::Single, N_PROBE, "ntv-probe", "Probe field", "Probe field"),
        switch: NControl::new(CtlKind::Switch, N_SWITCH, "ntv-switch", "Native switch", &[]),
        slider: NControl::new(CtlKind::Slider, N_SLIDER, "ntv-slider", "Native slider", &[]),
        button: NControl::new(CtlKind::Button, N_BUTTON, "ntv-button", "Native button", &[]),
        popup: NControl::new(CtlKind::PopUp, N_POPUP, "ntv-popup", "Native size", &POPUP_ITEMS),
        many: (0..many_n).filter_map(|i| NText::new(TextKind::Single, N_MANY + i as u32, &format!("ntv-many-{i}"), &format!("Many {i}"), "")).collect(),
    }
}

#[cfg(not(target_os = "macos"))]
pub fn create() -> Nat { Nat }

/// The text model a hosted text view is bound to.
pub fn edit_for(s: &mut State, id: u32) -> Option<&mut TextEdit> {
    Some(match id {
        N_SINGLE => &mut s.ns.single,
        N_MULTI => &mut s.ns.multi,
        N_SECURE => &mut s.ns.secure,
        N_PROBE => &mut s.ns.probe,
        N_NEW_TASK => &mut s.new_task,
        N_TITLE => &mut s.draft_title,
        N_NOTES => &mut s.draft_notes,
        i if i >= N_MANY => s.ns.many.get_mut((i - N_MANY) as usize)?,
        _ => return None,
    })
}

#[cfg(target_os = "macos")]
fn ntext_for(s: &State, id: u32) -> Option<&NText> {
    match id {
        N_SINGLE => s.nat.single.as_ref(),
        N_MULTI => s.nat.multi.as_ref(),
        N_SECURE => s.nat.secure.as_ref(),
        N_PROBE => s.nat.probe.as_ref(),
        N_NEW_TASK => s.nat.new_task.as_ref(),
        N_TITLE => s.nat.title.as_ref(),
        N_NOTES => s.nat.notes.as_ref(),
        i if i >= N_MANY => s.nat.many.get((i - N_MANY) as usize),
        _ => None,
    }
}

/// Native to state. Runs in `poll`; returns true when something changed.
pub fn apply_events(s: &mut State, tx: &mut Tx) -> bool {
    let evs = native::drain();
    let changed = !evs.is_empty();
    for ev in evs {
        match ev {
            native::Ev::Text { id, text, sel } => {
                if let Some(e) = edit_for(s, id) { e.replace_text(text); e.set_selection(sel.0, sel.1); }
                #[cfg(target_os = "macos")]
                if let Some(n) = ntext_for(s, id) { n.note_sel(sel) }
            }
            native::Ev::Sel { id, sel } => {
                if let Some(e) = edit_for(s, id) { let l = e.text.len(); e.set_selection(sel.0.min(l), sel.1.min(l)); }
                #[cfg(target_os = "macos")]
                if let Some(n) = ntext_for(s, id) { n.note_sel(sel) }
            }
            native::Ev::Submit { id } => {
                s.ns.submits += 1;
                match id {
                    N_NEW_TASK => crate::tasks::submit_new_task(s),
                    N_TITLE => crate::tasks::save_draft(s),
                    _ => {}
                }
            }
            native::Ev::Focus { id, on } => {
                if on { s.ns.focus = Some(id) } else if s.ns.focus == Some(id) { s.ns.focus = None }
            }
            native::Ev::Value { id, v } => match id {
                N_SWITCH => s.ns.switch_on = v >= 0.5,
                N_SLIDER => s.ns.slider = v,
                N_BUTTON => s.ns.presses += 1,
                N_POPUP => s.ns.popup = (v.max(0.0) as usize).min(POPUP_ITEMS.len() - 1),
                _ => {}
            },
        }
    }
    let _ = tx;
    changed
}

pub fn look(t: Theme, dark: bool) -> Look {
    Look { font_size: type_::BODY.size as f64, text: t.text, placeholder: t.text_secondary, accent: tok::accent(0, dark), dark }
}

/// A hosted text view, in a box drawn by Rune that matches `text_input`'s styling in this demo.
/// `key` names the Rune box; the AppKit view's accessibility identifier is `ntv-…`.
#[cfg(target_os = "macos")]
pub fn native_text(s: &State, n: &NText, edit: &TextEdit, key: &str, t: Theme, lk: &Look, fill: Color, min_h: Option<f32>) -> El {
    n.sync(&edit.text, (edit.anchor, edit.focus), lk);
    let focused = s.ns.focus == Some(n.id);
    // Rune knows when focus is inside the hosted view (Tab, click, programmatic); the box border
    // follows it. AppKit's own begin/end-editing callbacks only fire on the first edit.
    let id = n.id;
    let inner = el().key(format!("{key}-host")).w_full()
        .chain_on_focus_change(move |s: &mut State, on: bool, _tx: &mut Tx| {
            if on { s.ns.focus = Some(id) } else if s.ns.focus == Some(id) { s.ns.focus = None }
        });
    let inner = match min_h { Some(h) => inner.h(h - 12.0), None => inner.h(n.line_height as f32) };
    row().key(key.to_string()).px(10.0).py(6.0).radius(8.0).fill(fill)
        .border(1.0, if focused { lk.accent } else { t.separator }).w_full()
        .child(inner.native_view(&n.slot))
}

/// Text tab addition: native fields next to Rune's, bound to the same state.
pub fn text_pairs(s: &State, t: Theme, dark: bool) -> El {
    let lk = look(t, dark);
    let rune_single = text_input(&s.ns.single, type_::BODY).color(t.text).key("rune-single").label("Rune single-line").single_line().w_full()
        .px(10.0).py(6.0).radius(8.0).fill(t.card).border(1.0, t.separator).on_edit(|s: &mut State| &mut s.ns.single)
        .on_submit(|s: &mut State, _tx: &mut Tx| s.ns.submits += 1);
    let rune_multi = text_input(&s.ns.multi, type_::BODY).color(t.text).key("rune-multi").label("Rune multi-line").w_full().h(70.0)
        .px(10.0).py(6.0).radius(8.0).fill(t.card).border(1.0, t.separator).on_edit(|s: &mut State| &mut s.ns.multi);
    let rune_secure = text_input(&s.ns.secure, type_::BODY).color(t.text).key("rune-secure").label("Rune password").secure().w_full()
        .px(10.0).py(6.0).radius(8.0).fill(t.card).border(1.0, t.separator).on_edit(|s: &mut State| &mut s.ns.secure);
    #[cfg(target_os = "macos")]
    let (n_single, n_multi, n_secure) = (
        s.nat.single.as_ref().map(|n| native_text(s, n, &s.ns.single, "native-single", t, &lk, t.card, None)),
        s.nat.multi.as_ref().map(|n| native_text(s, n, &s.ns.multi, "native-multi", t, &lk, t.card, Some(70.0))),
        s.nat.secure.as_ref().map(|n| native_text(s, n, &s.ns.secure, "native-secure", t, &lk, t.card, None)),
    );
    #[cfg(not(target_os = "macos"))]
    let (n_single, n_multi, n_secure): (Option<El>, Option<El>, Option<El>) = (None, None, None);
    let _ = &lk;
    let missing = || text("(native view unavailable)").font(type_::LABEL).color(t.text_secondary);
    let pair = |label: &str, r: El, n: Option<El>| {
        row().gap(12.0).w_full().center_y()
            .child(text(label.to_string()).font(type_::LABEL).color(t.text_secondary).w(90.0))
            .child(col().gap(2.0).grow(1.0).w(0.0).child(text("Rune").font(type_::LABEL).color(t.text_secondary)).child(r))
            .child(col().gap(2.0).grow(1.0).w(0.0).child(text("AppKit").font(type_::LABEL).color(t.text_secondary)).child(n.unwrap_or_else(missing)))
    };
    col().gap(10.0).w_full()
        .child(text(format!("Same state, two fields. Return pressed {} times. Focus: {:?}", s.ns.submits, s.ns.focus)).key("pair-status").font(type_::LABEL).color(t.text_secondary))
        .child(pair("Single line", rune_single, n_single))
        .child(pair("Password", rune_secure, n_secure))
        .child(pair("Multi-line", rune_multi, n_multi))
}

const PROBE_SPRING: Spring = Spring::new(0.5, 0.3);

/// Controls tab: native controls and Rune-drawn twins on the same state, plus the probes for
/// motion, fade, transform, scroll clipping, a Rune popover and the backdrop blur.
pub fn controls_screen(s: &State, t: Theme, cx: &mut Cx<State>) -> El {
    let dark = cx.system_dark();
    let accent = tok::accent(0, dark);
    let ns = &s.ns;
    // Rune-drawn twins.
    let r_switch = el().key("rune-switch").role("switch").label("Rune switch").checked(ns.switch_on).focusable(true).press_on_return()
        .size(38.0, 22.0).radius(11.0).fill(if ns.switch_on { accent } else { t.control_off })
        .on_press(|s: &mut State| s.ns.switch_on = !s.ns.switch_on)
        .child(el().key("rune-switch-knob").size(18.0, 18.0).radius(9.0).fill(Color::WHITE).absolute(if ns.switch_on { 18.0 } else { 2.0 }, 2.0).motion(Spring::new(0.25, 0.0)));
    let frac = (ns.slider / 100.0) as f32;
    let r_slider = el().key("rune-slider").role("slider").label("Rune slider").range_value(ns.slider, 0.0, 100.0)
        .on_step(|s: &mut State, d: i32, _tx: &mut Tx| s.ns.slider = (s.ns.slider + d as f64 * 5.0).clamp(0.0, 100.0))
        .w(160.0).h(6.0).radius(3.0).fill(t.control_off)
        .child(el().h(6.0).w(160.0 * frac).radius(3.0).fill(accent));
    let r_button = button("rune-button", "Rune button", t).on_press(|s: &mut State| s.ns.presses += 1);
    let r_popup = button("rune-popup", &format!("Size: {} ▾", POPUP_ITEMS[ns.popup]), t)
        .on_press(|s: &mut State| s.ns.popup = (s.ns.popup + 1) % POPUP_ITEMS.len());
    #[cfg(target_os = "macos")]
    let ctl = |c: &Option<NControl>, v: f64, key: &str| -> El {
        match c {
            Some(c) => { c.sync(v, dark, accent); let (w, h) = c.size(); el().key(key.to_string()).size(w.max(20.0), h.max(16.0)).native_view(&c.slot) }
            None => text("(none)").color(t.text_secondary),
        }
    };
    #[cfg(target_os = "macos")]
    let (n_switch, n_slider, n_button, n_popup) = (
        ctl(&s.nat.switch, if ns.switch_on { 1.0 } else { 0.0 }, "native-switch-host"),
        ctl(&s.nat.slider, ns.slider, "native-slider-host").w(160.0),
        ctl(&s.nat.button, 0.0, "native-button-host"),
        ctl(&s.nat.popup, ns.popup as f64, "native-popup-host"),
    );
    #[cfg(not(target_os = "macos"))]
    let (n_switch, n_slider, n_button, n_popup) = (text("-"), text("-"), text("-"), text("-"));
    let line = |label: &str, r: El, n: El| row().gap(16.0).center_y().h(30.0)
        .child(text(label.to_string()).font(type_::LABEL).color(t.text_secondary).w(80.0))
        .child(row().w(200.0).center_y().child(r))
        .child(row().w(200.0).center_y().child(n));
    let controls = col().gap(6.0)
        .child(row().gap(16.0).child(el().w(80.0)).child(text("Rune-drawn").font(type_::LABEL).color(t.text_secondary).w(200.0)).child(text("AppKit, hosted").font(type_::LABEL).color(t.text_secondary).w(200.0)))
        .child(line("Switch", r_switch, n_switch))
        .child(line("Slider", r_slider, n_slider))
        .child(line("Button", r_button, n_button))
        .child(line("Pop-up", r_popup, n_popup))
        .child(text(format!("switch={} slider={:.0} presses={} size={}", ns.switch_on, ns.slider, ns.presses, POPUP_ITEMS[ns.popup]))
            .key("controls-status").role("status").font(type_::LABEL).color(t.text_secondary));

    // Probes around one hosted field.
    let lk = look(t, dark);
    #[cfg(target_os = "macos")]
    let probe = s.nat.probe.as_ref().map(|n| native_text(s, n, &ns.probe, "native-probe", t, &lk, t.card, None)).unwrap_or_else(|| text("-"));
    #[cfg(not(target_os = "macos"))]
    let probe = text("-");
    let _ = &lk;
    let mut holder = col().key("probe-holder").w(if ns.wide { 420.0 } else { 220.0 }).motion(PROBE_SPRING).padding(6.0).radius(10.0).fill(accent.alpha(0.12));
    if ns.faded { holder = holder.opacity(0.3) }
    if ns.transformed { holder = holder.scale(0.8).rotate(0.12) }
    holder = holder.child(probe);
    let toggles = row().gap(8.0)
        .child(button("probe-wide", "Spring width", t).on_press(|s: &mut State| s.ns.wide = !s.ns.wide))
        .child(button("probe-fade", "Fade", t).on_press(|s: &mut State| s.ns.faded = !s.ns.faded))
        .child(button("probe-transform", "Scale+rotate", t).on_press(|s: &mut State| s.ns.transformed = !s.ns.transformed))
        .child(button("probe-popover", "Popover", t).on_press(|s: &mut State| s.ns.popover = !s.ns.popover))
        .child(button("probe-glass", "Blur over", t).on_press(|s: &mut State| s.ns.glass = !s.ns.glass));
    let mut stage = el().key("probe-stage").h(90.0).w_full().child(holder);
    if ns.glass {
        stage = stage.child(el().key("probe-glass-pane").absolute(40.0, 10.0).size(160.0, 60.0).radius(14.0)
            .backdrop_blur(18.0).fill(Color::WHITE.alpha(0.25)).border(1.0, Color::WHITE.alpha(0.4)));
    }
    let mut screen = col().gap(14.0).w_full()
        .child(controls)
        .child(text("A hosted field under motion, fade, transform, an overlay and blur").font(type_::LABEL).color(t.text_secondary))
        .child(toggles)
        .child(stage)
        .child(scroll_probe(s, t, dark));
    if ns.popover {
        screen = screen.child(col().key("probe-popover").anchored("native-probe", Side::Bottom, Align::Start, -20.0)
            .w(200.0).padding(10.0).radius(10.0).fill(t.card).border(1.0, t.separator).shadow(8.0, 20.0, Color::srgb(0).alpha(0.3))
            .child(text("A Rune popover over the field").font(type_::LABEL).color(t.text)));
    }
    screen
}

/// A scroll view holding the first many-fields, so clipping while scrolling can be checked.
fn scroll_probe(s: &State, t: Theme, dark: bool) -> El {
    let lk = look(t, dark);
    let mut list = col().key("scroll-probe-list").gap(6.0).w_full();
    for i in 0..s.ns.many.len().min(8) {
        list = list.child(text(format!("Row above field {i}")).font(type_::LABEL).color(t.text_secondary));
        #[cfg(target_os = "macos")]
        if let Some(n) = s.nat.many.get(i) { list = list.child(native_text(s, n, &s.ns.many[i], &format!("many-{i}"), t, &lk, t.bg, None)); }
    }
    let _ = &lk;
    list.scroll(ScrollSpec::default()).key("scroll-probe").h(120.0).w(420.0).padding(8.0).radius(8.0).fill(t.card)
}

/// Many fields at once (DEMO_FIELDS, default 20): the per-field cost.
pub fn many_screen(s: &State, t: Theme, dark: bool) -> El {
    let lk = look(t, dark);
    let native = std::env::var("DEMO_MANY_RUNE").is_err();
    let mut list = col().key("many-list").gap(4.0).w_full();
    for i in 0..s.ns.many.len() {
        #[cfg(target_os = "macos")]
        if native {
            if let Some(n) = s.nat.many.get(i) { list = list.child(native_text(s, n, &s.ns.many[i], &format!("many-{i}"), t, &lk, t.card, None)); continue }
        }
        let _ = native;
        list = list.child(text_input(&s.ns.many[i], type_::BODY).color(t.text).key(format!("rmany-{i}")).label(format!("Rune many {i}")).w_full()
            .px(10.0).py(6.0).radius(8.0).fill(t.card).border(1.0, t.separator)
            .on_edit(move |s: &mut State| &mut s.ns.many[i]));
    }
    let _ = &lk;
    col().gap(8.0).h_full().min_h(0.0)
        .child(text(format!("{} fields ({})", s.ns.many.len(), if native { "AppKit, hosted" } else { "Rune-drawn" })).font(type_::LABEL).color(t.text_secondary))
        .child(list.scroll(ScrollSpec::default()).key("many-scroll").grow(1.0).min_h(0.0).w_full())
}
