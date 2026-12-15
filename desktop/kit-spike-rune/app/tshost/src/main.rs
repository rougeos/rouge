//! Prototype: a Rune window driven from TypeScript. The TypeScript process (Node or Bun) sends
//! the whole UI tree as one JSON line on our stdin each time it renders; we keep the last tree
//! in Rune's state and `view` turns it into `El`s. Keys carry identity, so Rune's springs,
//! layout animation, enter/exit transitions and renderer-owned loops run here, in Rust, without
//! JavaScript taking part in any frame. Presses and text edits go back as JSON lines on stdout.
//!
//! This is the quickest transport (a child process over stdio). A product would load Rune into
//! the Node or Bun process as a native addon and send patches instead of whole trees; Rune's own
//! `rune-embed` crate already defines such a patch protocol, without motion or effects props.

use std::io::{BufRead, Write};
use std::sync::{Arc, Mutex};

use rune::tok::{self, type_};
use rune::{App, AppSpec, Color, Cx, El, LoopSpec, Spring, TextEdit, TextStyle, Transition, col, el, row, text, text_input};
use serde::Deserialize;

#[derive(Deserialize, Default, Clone)]
#[serde(default)]
struct Node {
    t: String,                 // "col" | "row" | "box" | "text" | "input"
    key: Option<String>,
    text: Option<String>,
    children: Vec<Node>,
    // Layout
    w: Option<f32>, h: Option<f32>, w_full: bool, grow: Option<f32>, pad: Option<f32>, px: Option<f32>, py: Option<f32>,
    gap: Option<f32>, center: bool, center_y: bool, absolute: Option<[f32; 2]>,
    // Paint
    fill: Option<String>, color: Option<String>, radius: Option<f32>, size: Option<f32>, weight: Option<f32>,
    shadow: Option<(f32, f32, String)>, gradient: Option<(f32, String, String)>, opacity: Option<f32>, hover: Option<String>,
    // Motion: a spring for layout and paint changes, an enter/exit transition, a renderer-owned loop.
    spring: Option<(f32, f32)>, transition: Option<String>, spin: Option<f64>,
    // Semantics and events
    role: Option<String>, label: Option<String>, press: bool, scroll: bool,
}

struct State {
    tree: Option<Node>,
    inputs: std::collections::HashMap<String, TextEdit>,
    out: Arc<Mutex<std::io::Stdout>>,
    sent: std::collections::HashMap<String, String>,
}

fn send(out: &Arc<Mutex<std::io::Stdout>>, v: serde_json::Value) {
    let mut o = out.lock().unwrap();
    let _ = writeln!(o, "{v}");
    let _ = o.flush();
}

fn hex(s: &str) -> Color { rune::color::hex(s).unwrap_or(Color::srgb(0xff00ff)) }

fn build(n: &Node, s: &State) -> El {
    let mut e = match n.t.as_str() {
        "row" => row(),
        "col" => col(),
        "text" => text(n.text.clone().unwrap_or_default())
            .font(TextStyle::new(n.size.unwrap_or(type_::BODY.size), n.weight.unwrap_or(type_::BODY.weight))),
        "input" => {
            let k = n.key.clone().unwrap_or_default();
            let edit = s.inputs.get(&k).cloned().unwrap_or_default();
            let k2 = k.clone();
            let _ = k;
            text_input(&edit, type_::BODY).color(hex("#1c1d22")).on_edit(rune::edit_access(move |s: &mut State| s.inputs.entry(k2.clone()).or_default()))
        }
        _ => el(),
    };
    if let Some(k) = &n.key { e = e.key(k.clone()) }
    if let Some(v) = n.w { e = e.w(v) }
    if let Some(v) = n.h { e = e.h(v) }
    if n.w_full { e = e.w_full() }
    if let Some(v) = n.grow { e = e.grow(v) }
    if let Some(v) = n.pad { e = e.padding(v) }
    if let Some(v) = n.px { e = e.px(v) }
    if let Some(v) = n.py { e = e.py(v) }
    if let Some(v) = n.gap { e = e.gap(v) }
    if n.center { e = e.center() }
    if n.center_y { e = e.center_y() }
    if let Some([x, y]) = n.absolute { e = e.absolute(x, y) }
    if let Some(c) = &n.fill { e = e.fill(hex(c)) }
    if let Some(c) = &n.color { e = e.color(hex(c)) }
    if let Some(r) = n.radius { e = e.radius(r) }
    if let Some((y, blur, c)) = &n.shadow { e = e.shadow(*y, *blur, hex(c)) }
    if let Some((a, c0, c1)) = &n.gradient { e = e.linear_gradient(*a, [(0.0, hex(c0)), (1.0, hex(c1))]) }
    if let Some(o) = n.opacity { e = e.opacity(o) }
    if let Some(c) = &n.hover { e = e.hover_fill(hex(c)) }
    if let Some((d, b)) = n.spring { e = e.motion(Spring::new(d, b)) }
    match n.transition.as_deref() {
        Some("scale") => e = e.transition(Transition::scale(0.8)),
        Some("slide") => e = e.transition(Transition::offset(0.0, 16.0)),
        Some("opacity") => e = e.transition(Transition::opacity()),
        _ => {}
    }
    if let Some(p) = n.spin { e = e.looping(LoopSpec::rotation(p)) }
    if let Some(r) = &n.role {
        // Roles are `&'static str` in Rune: map the script's string onto the ones it knows.
        let r: &'static str = match r.as_str() { "button" => "button", "list" => "list", "listitem" => "listitem", "status" => "status", _ => "group" };
        e = e.role(r).focusable(true)
    }
    if let Some(l) = &n.label { e = e.label(l.clone()) }
    if n.press {
        let k = n.key.clone().unwrap_or_default();
        e = e.on_press(move |s: &mut State| send(&s.out, serde_json::json!({"type": "press", "key": k})));
    }
    if n.scroll { e = e.scroll(rune::ScrollSpec::default()).min_h(0.0) }
    for c in &n.children { e = e.child(build(c, s)) }
    e
}

fn view(s: &State, cx: &mut Cx<State>) -> El {
    let t = tok::theme(cx.system_dark());
    match &s.tree {
        Some(n) => build(n, s),
        None => col().w_full().h_full().center().fill(t.bg).child(text("Waiting for the script").color(t.text_secondary)),
    }
}

fn init() -> State {
    State { tree: None, inputs: Default::default(), out: Arc::new(Mutex::new(std::io::stdout())), sent: Default::default() }
}

/// Runs at frame start: report text fields whose contents changed since the last report.
fn poll(s: &mut State, _now: f64, _tx: &mut rune::Tx) -> bool {
    for (k, e) in &s.inputs {
        if s.sent.get(k) != Some(&e.text) {
            s.sent.insert(k.clone(), e.text.clone());
            send(&s.out, serde_json::json!({"type": "input", "key": k, "value": e.text}));
        }
    }
    false
}

fn main() {
    let app = App::new(AppSpec::<State> { poll: Some(poll), ..AppSpec::new("Rune from TypeScript", (800.0, 600.0), init, view) });
    let handle = app.handle();
    std::thread::spawn(move || {
        let stdin = std::io::stdin();
        for line in stdin.lock().lines() {
            let Ok(line) = line else { break };
            match serde_json::from_str::<Node>(&line) {
                Ok(tree) => handle.update(move |s, _| s.tree = Some(tree)),
                Err(e) => eprintln!("tshost: bad tree: {e}"),
            }
        }
        // The script went away: close.
        std::process::exit(0);
    });
    app.run();
}
