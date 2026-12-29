//! The core's tree and style properties as readable JSON, for the inspect interface's review
//! requests (`node`, `nodes`): what an element is, where it sits, and the style it is drawn
//! with after variants, states and overrides, in points and resolved colours.

use serde_json::{Map, Value, json};

use crate::overrides::Overrides;
use crate::style::{
    AlignItems, AlignSelf, BlurFade, BorderStyle, Color, ColorValue, CornerCurve, Direction, Edge, Env, Inherited, Justify, Length, Style, TextAlign, Truncate, WrapStyle,
};
use crate::tree::Tree;
use crate::{NodeId, ROOT};

/// `#rrggbbaa`.
pub fn hex(c: Color) -> String {
    format!("#{:02x}{:02x}{:02x}{:02x}", c.r, c.g, c.b, c.a)
}

fn color(c: &ColorValue, dark: bool) -> Value {
    json!(hex(c.resolve(dark)))
}

fn length(l: &Length) -> Value {
    match *l {
        Length::Points(v) => json!(v),
        Length::Full => json!("full"),
        Length::Fit => json!("fit"),
        Length::Auto => json!("auto"),
        Length::Fraction(f) => json!(format!("{}%", f * 100.0)),
        Length::Window { width, height, points } => json!({"vw": width, "vh": height, "pt": points}),
        Length::Unknown => json!("unknown"),
    }
}

fn edge(e: &Option<Edge>) -> Value {
    match e {
        Some(Edge::Points(v)) => json!(v),
        Some(Edge::Fraction(f)) => json!(format!("{}%", f * 100.0)),
        None => Value::Null,
    }
}

fn four(v: [Option<f32>; 4]) -> Option<Value> {
    v.iter().any(Option::is_some).then(|| json!(v.map(|x| x.unwrap_or(0.0))))
}

/// A style as readable JSON: only the properties it sets, colours resolved for `dark`, padding,
/// margins and border widths as `[top, right, bottom, left]`. Interaction parts left in a
/// resolved style (`hover`, `press`, `focus`, `focusVisible`) are nested the same way.
pub fn style_json(s: &Style, dark: bool) -> Value {
    let mut m = Map::new();
    let mut put = |k: &str, v: Value| {
        m.insert(k.to_string(), v);
    };
    if let Some(d) = s.dir {
        put("direction", json!(if d == Direction::Row { "row" } else { "column" }));
    }
    if let Some(w) = s.wrap {
        put("wrap", json!(w));
    }
    if let Some(a) = s.items {
        put("alignItems", json!(match a {
            AlignItems::Start => "start",
            AlignItems::Center => "center",
            AlignItems::End => "end",
            AlignItems::Baseline => "baseline",
            AlignItems::Stretch => "stretch",
        }));
    }
    if let Some(j) = s.justify {
        put("justify", json!(match j {
            Justify::Center => "center",
            Justify::End => "end",
            Justify::Between => "between",
            Justify::Around => "around",
            Justify::Evenly => "evenly",
            Justify::Start => "start",
        }));
    }
    if let Some(a) = s.self_ {
        put("alignSelf", json!(match a {
            AlignSelf::Start => "start",
            AlignSelf::Center => "center",
            AlignSelf::End => "end",
            AlignSelf::Baseline => "baseline",
            AlignSelf::Stretch => "stretch",
            AlignSelf::Auto => "auto",
        }));
    }
    for (k, v) in [("width", &s.w), ("height", &s.h), ("minWidth", &s.min_w), ("maxWidth", &s.max_w), ("minHeight", &s.min_h), ("maxHeight", &s.max_h)] {
        if let Some(l) = v {
            put(k, length(l));
        }
    }
    for (k, v) in [("grow", s.grow), ("shrink", s.shrink), ("aspect", s.aspect), ("gap", s.gap)] {
        if let Some(x) = v {
            put(k, json!(x));
        }
    }
    if s.basis_auto == Some(true) {
        put("basisAuto", json!(true));
    }
    if let Some(p) = four([s.pt, s.pr, s.pb, s.pl]) {
        put("padding", p);
    }
    if let Some(p) = four([s.mt, s.mr, s.mb, s.ml]) {
        put("margin", p);
    }
    if let Some(a) = &s.abs {
        put("position", if a.in_flow { json!("flow") } else { json!({"left": edge(&a.left), "top": edge(&a.top), "right": edge(&a.right), "bottom": edge(&a.bottom)}) });
    }
    if let Some(h) = s.hidden {
        put("hidden", json!(h));
    }
    if let Some(c) = &s.fill {
        put("fill", color(c, dark));
    }
    if let Some(g) = &s.grad {
        let mut d = json!({"angle": g.angle, "stops": g.stops.iter().map(|(p, c)| json!([p, color(c, dark)])).collect::<Vec<_>>()});
        if let Some(c) = g.corner { d["corner"] = json!(c) }
        put("gradient", d);
    }
    if let Some(c) = s.corners {
        put("radius", json!(c));
    } else if let Some(r) = s.radius {
        put("radius", json!(r));
    }
    if let Some(c) = s.curve {
        put("cornerCurve", json!(if c == CornerCurve::Continuous { "continuous" } else { "circular" }));
    }
    if let Some(c) = s.corner_smoothing {
        put("cornerSmoothing", json!(c.run - 1.0));
    }
    if let Some(w) = s.bws {
        put("borderWidth", json!(w));
    } else if let Some(w) = s.bw {
        put("borderWidth", json!([w, w, w, w]));
    }
    if let Some(c) = &s.bc {
        put("borderColor", color(c, dark));
    }
    if let Some(b) = s.bstyle {
        put("borderStyle", json!(if b == BorderStyle::Dashed { "dashed" } else { "solid" }));
    }
    for (k, v) in [("opacity", s.opacity), ("blur", s.blur), ("backdropBlur", s.bblur), ("backdropSaturate", s.bsat), ("rotate", s.rot), ("rotateX", s.rotate_x), ("rotateY", s.rotate_y), ("perspective", s.perspective), ("scale", s.scale), ("scaleX", s.scale_x), ("scaleY", s.scale_y)] {
        if let Some(x) = v {
            put(k, json!(x));
        }
    }
    if let Some(o) = s.transform_origin {
        put("transformOrigin", json!(o.0));
    }
    if let Some(sh) = &s.shadow {
        put("shadows", json!(sh.iter().map(|x| json!({"x": x.x, "y": x.y, "blur": x.blur, "spread": x.spread, "color": color(&x.color, dark), "inset": x.inset})).collect::<Vec<_>>()));
    }
    if let Some(o) = s.off {
        put("offset", json!(o));
    }
    if let Some(c) = s.clip {
        put("clip", json!(c));
    }
    if let Some(r) = &s.ring {
        put("ring", json!({"width": r.0, "offset": r.1, "color": color(&r.2, dark)}));
    }
    for (k, v) in [("fontSize", s.size), ("fontWeight", s.weight), ("lineHeight", s.lh), ("lineHeightRatio", s.lhr), ("letterSpacingEm", s.tracking)] {
        if let Some(x) = v {
            put(k, json!(x));
        }
    }
    if let Some(c) = &s.color {
        put("color", color(c, dark));
    }
    for (k, v) in [("italic", s.italic), ("mono", s.mono), ("ligatures", s.liga), ("tabular", s.tabular), ("underline", s.ul), ("wrapText", s.wrap_text), ("selectable", s.select), ("group", s.group), ("ringOff", s.ring_off)] {
        if let Some(x) = v {
            put(k, json!(x));
        }
    }
    if let Some(c) = s.cursor {
        put("cursor", json!(c));
    }
    // As the wire has it: true for an ellipsis, false for neither, "fade", "middle".
    if let Some(t) = s.truncate {
        put("truncate", match t {
            Truncate::Off => json!(false),
            Truncate::Ellipsis => json!(true),
            Truncate::Fade => json!("fade"),
            Truncate::Middle => json!("middle"),
        });
    }
    if let Some(x) = s.truncate_fade {
        put("truncateFade", json!(x));
    }
    if let Some(w) = s.wrap_style {
        put("wrapStyle", json!(match w {
            WrapStyle::Auto => "auto",
            WrapStyle::Balance => "balance",
            WrapStyle::Pretty => "pretty",
        }));
    }
    if let Some(a) = s.align {
        put("textAlign", json!(match a {
            TextAlign::Center => "center",
            TextAlign::End => "end",
            TextAlign::Start => "start",
        }));
    }
    if let Some(n) = s.lines {
        put("lines", json!(n));
    }
    if let Some(mo) = &s.motion {
        put("motion", match mo.bezier {
            Some(b) => json!({"duration": mo.duration, "bezier": b}),
            None => json!({"duration": mo.duration, "bounce": mo.bounce}),
        });
    }
    if let Some(t) = s.enter {
        put("enter", json!(format!("{t:?}")));
    }
    if let Some(d) = s.enter_delay {
        put("enterDelay", json!(d));
    }
    if let Some(t) = s.exit {
        put("exit", json!(format!("{t:?}")));
    }
    if let Some(d) = s.exit_delay {
        put("exitDelay", json!(d));
    }
    if let Some(t) = s.child_exit {
        put("childExit", json!(format!("{t:?}")));
    }
    if let Some(b) = s.blur_fade {
        put("blurFade", match b {
            BlurFade::BySize => json!("auto"),
            BlurFade::ByText => json!("text"),
            BlurFade::Points(p) => json!(p),
        });
    }
    if let Some(t) = s.blur_trail {
        put("blurTrail", json!(t));
    }
    if let Some(a) = s.arc {
        put("arc", json!(a));
    }
    if let Some(l) = &s.loop_ {
        put("loop", json!({"kind": format!("{:?}", l.kind), "period": l.period}));
    }
    for (k, v) in [("hover", &s.hover), ("press", &s.press), ("focus", &s.focus), ("focusVisible", &s.focus_visible)] {
        if let Some(p) = v {
            put(k, style_json(p, dark));
        }
    }
    Value::Object(m)
}

/// The chain from the root's child down to `id`.
fn chain(tree: &Tree, id: NodeId) -> Vec<NodeId> {
    let mut out = vec![];
    let mut at = id;
    while at != ROOT {
        let Some(n) = tree.nodes.get(&at) else { break };
        out.push(at);
        at = n.parent;
    }
    out.reverse();
    out
}

/// What a node inherits for its text (size, weight, line height ...), with overrides.
pub fn inherited(tree: &Tree, ov: &Overrides, id: NodeId, env: &Env) -> Inherited {
    let mut inh = Inherited::default();
    for at in chain(tree, id) {
        inh = inh.with(&ov.effective_style(tree, at, env).0);
    }
    inh
}

fn src(raw: &Map<String, Value>) -> Value {
    raw.get("src").cloned().unwrap_or(Value::Null)
}

fn brief(tree: &Tree, id: NodeId) -> Value {
    let Some(n) = tree.nodes.get(&id) else { return Value::Null };
    let mut v = json!({"id": n.key, "kind": n.kind.name()});
    if let Some(r) = n.props.role {
        v["role"] = json!(r.name());
    }
    if let Some(l) = &n.props.label {
        v["label"] = json!(l);
    }
    if let Some(t) = &n.props.text {
        v["text"] = json!(t);
    }
    if let Some(s) = n.raw.get("src") {
        v["src"] = s.clone();
    }
    v
}

/// One element in full: what it is, where it is in the tree, the source that made it, its
/// declared style (`tw`, `style`) and the style it is drawn with now.
pub fn node_json(tree: &Tree, ov: &Overrides, key: &str, env: &Env) -> Result<Value, String> {
    let id = tree.find_key(key).ok_or_else(|| format!("no element {key:?}"))?;
    let n = &tree.nodes[&id];
    let p = &n.props;
    let (resolved, _) = ov.effective_style(tree, id, env);
    let inh = inherited(tree, ov, id, env);
    let ts = inh.text_style();
    let path: Vec<Value> = chain(tree, id).into_iter().map(|a| brief(tree, a)).collect();
    let mut states = vec![];
    for (on, name) in [(p.checked == Some(true), "checked"), (p.disabled, "disabled"), (p.expanded == Some(true), "open"), (p.selected, "selected"), (p.highlighted, "highlighted"), (p.invalid, "invalid")] {
        if on {
            states.push(name);
        }
    }
    let mut v = json!({
        "id": n.key,
        "kind": n.kind.name(),
        "role": p.role.map(|r| r.name()),
        "label": p.label,
        "description": p.description,
        "text": p.text,
        "states": states,
        "src": src(&n.raw),
        "path": path,
        "children": n.children.iter().map(|c| brief(tree, *c)).collect::<Vec<_>>(),
        "declared": {"tw": n.sent_classes(), "style": n.raw.get("style").cloned().unwrap_or(Value::Null)},
        "style": style_json(&resolved, env.dark),
        "font": {"size": ts.size, "weight": ts.weight, "lineHeight": ts.line_height_pt(), "letterSpacing": ts.tracking.unwrap_or(0.0), "mono": ts.mono, "italic": ts.italic},
        "env": {"dark": env.dark, "window": [env.width, env.height]},
    });
    if let Some(o) = ov.get(&n.key) {
        let mut x = json!({"states": o.states.names()});
        if let Some(s) = &o.style {
            x["style"] = s.raw.clone();
            x["replace"] = json!(s.replace);
        }
        v["override"] = x;
    }
    Ok(v)
}

/// The whole tree, compactly: each element's id, kind, role, label, text, source and children,
/// for finding elements by role, name, text or source line.
pub fn nodes_json(tree: &Tree) -> Value {
    fn walk(tree: &Tree, id: NodeId) -> Value {
        let mut v = brief(tree, id);
        let n = &tree.nodes[&id];
        if !n.children.is_empty() {
            v["children"] = Value::Array(n.children.iter().filter(|c| tree.nodes.contains_key(c)).map(|c| walk(tree, *c)).collect());
        }
        v
    }
    Value::Array(tree.root.iter().filter(|c| tree.nodes.contains_key(c)).map(|c| walk(tree, *c)).collect())
}
