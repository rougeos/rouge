//! The semantic tree, built from the retained tree: one walk feeds AccessKit (and through it
//! AT-SPI) and the inspect socket's JSON (the same shape as Rune's inspect `tree`, so the React
//! proof's bench and check scripts run unchanged against this host).

use accesskit::{Action, Live, Node as AkNode, NodeId, Rect as AkRect, Role, Toggled, Tree, TreeId, TreeUpdate};
use serde_json::{Value, json};

use crate::doc::Doc;
use crate::proto::{self, Kind};

pub struct Sem {
    pub id: u32,
    pub key: String,
    pub role: &'static str,
    pub name: Option<String>,
    pub value: Option<String>,
    pub placeholder: Option<String>,
    pub states: Vec<&'static str>,
    pub actions: Vec<&'static str>,
    pub bounds: [f64; 4],
    pub children: Vec<Sem>,
    pub multiline: bool,
    pub author: Option<String>,
}

fn role(r: &str) -> &'static str {
    match r {
        "button" => "button",
        "checkbox" => "checkbox",
        "switch" => "switch",
        "list" => "list",
        "listitem" => "listitem",
        "heading" => "heading",
        "link" => "link",
        "tab" => "tab",
        "tablist" => "tab-list",
        "tabpanel" => "tab-panel",
        "textbox" => "text-input",
        "status" => "status",
        "dialog" => "dialog",
        "toolbar" => "toolbar",
        "region" => "region",
        "main" => "main",
        "navigation" => "navigation",
        "alert" => "alert",
        "separator" => "separator",
        "img" | "image" => "image",
        "radio" => "radio",
        "option" => "option",
        "listbox" => "listbox",
        "none" => "none",
        _ => "group",
    }
}

fn text_below(d: &Doc, id: u32, out: &mut String) {
    let Some(n) = d.nodes.get(&id) else { return };
    if let Some(t) = d.text_of(id)
        && n.kind != Kind::Input
    {
        if !out.is_empty() && !t.is_empty() {
            out.push(' ');
        }
        out.push_str(&t);
        return;
    }
    for c in &n.children {
        text_below(d, *c, out);
    }
}

pub fn build(d: &Doc) -> Vec<Sem> {
    d.root.iter().filter_map(|r| node(d, *r)).collect()
}

fn node(d: &Doc, id: u32) -> Option<Sem> {
    let n = d.nodes.get(&id)?;
    if n.exiting || n.st.hidden == Some(true) || n.kind == Kind::Raw {
        return None;
    }
    let p = &n.props;
    let mut r = match n.kind {
        Kind::Input => "text-input",
        Kind::Text => "label",
        Kind::Scroll | Kind::VList => "scroll-view",
        Kind::View | Kind::Raw => "group",
    };
    if let Some(pr) = &p.role {
        r = role(pr);
    }
    let mut name = p.label.clone();
    if name.is_none() && n.kind == Kind::Text {
        name = d.text_of(id);
    }
    if name.is_none() && p.ev & proto::EV_PRESS != 0 {
        let mut s = String::new();
        text_below(d, id, &mut s);
        if !s.is_empty() {
            name = Some(s);
        }
    }
    let value = (n.kind == Kind::Input).then(|| d.text_of(id).unwrap_or_default());
    let mut states = vec![];
    if let Some(c) = p.checked {
        if matches!(r, "tab" | "option" | "radio") {
            states.push(if c { "selected" } else { "unselected" });
        } else {
            states.push(if c { "checked" } else { "unchecked" });
        }
    }
    if p.disabled {
        states.push("disabled");
    }
    if d.focus == Some(id) {
        states.push("focused");
    }
    if r == "status" {
        states.push("live-polite");
    }
    let mut actions = vec![];
    if p.ev & proto::EV_PRESS != 0 || n.kind == Kind::Input {
        actions.push("click");
    }
    if n.focusable() {
        actions.push("focus");
    }
    if n.kind == Kind::Input {
        actions.push("set-value");
    }
    let w = n.win;
    let children = if n.kind == Kind::Text { vec![] } else { n.children.iter().filter_map(|c| node(d, *c)).collect() };
    Some(Sem {
        id,
        key: n.key(id),
        role: r,
        name,
        value,
        placeholder: p.placeholder.clone(),
        states,
        actions,
        bounds: [w.x0, w.y0, w.width(), w.height()],
        children,
        multiline: p.multiline,
        author: p.id.clone(),
    })
}

fn r1(v: f64) -> f64 {
    (v * 10.0).round() / 10.0
}

pub fn to_json(s: &Sem) -> Value {
    let mut o = json!({"key": s.key, "role": s.role, "bounds": s.bounds.map(r1)});
    if let Some(nm) = &s.name {
        o["name"] = json!(nm);
    }
    if let Some(v) = &s.value {
        o["value"] = json!(v);
    }
    if let Some(v) = &s.placeholder {
        o["placeholder"] = json!(v);
    }
    if !s.states.is_empty() {
        o["states"] = json!(s.states);
    }
    if !s.actions.is_empty() {
        o["actions"] = json!(s.actions);
    }
    if !s.children.is_empty() {
        o["children"] = Value::Array(s.children.iter().map(to_json).collect());
    }
    o
}

pub fn inspect_tree(d: &Doc, frame: u64) -> Value {
    let kids: Vec<Value> = build(d).iter().map(to_json).collect();
    let (w, h) = d.size;
    json!({"frame": frame, "idle": !(d.animating || d.looping), "revision": d.rev,
        "tree": {"accessibility": {"key": "root", "role": "window", "bounds": [0.0, 0.0, w, h], "children": kids}}})
}

pub fn find(sems: &[Sem], key: &str) -> Option<u32> {
    for s in sems {
        if s.key == key {
            return Some(s.id);
        }
        if let Some(i) = find(&s.children, key) {
            return Some(i);
        }
    }
    None
}

// ------------------------------------------------------------------ AccessKit

pub const ROOT: NodeId = NodeId(0);

fn ak_role(s: &Sem) -> Role {
    match s.role {
        "button" => Role::Button,
        "checkbox" => Role::CheckBox,
        "switch" => Role::Switch,
        "list" => Role::List,
        "listitem" => Role::ListItem,
        "heading" => Role::Heading,
        "link" => Role::Link,
        "tab" => Role::Tab,
        "tab-list" => Role::TabList,
        "tab-panel" => Role::TabPanel,
        "text-input" => if s.multiline { Role::MultilineTextInput } else { Role::TextInput },
        "status" => Role::Status,
        "dialog" => Role::Dialog,
        "toolbar" => Role::Toolbar,
        "region" => Role::Region,
        "main" => Role::Main,
        "navigation" => Role::Navigation,
        "alert" => Role::Alert,
        "image" => Role::Image,
        "radio" => Role::RadioButton,
        "option" => Role::ListBoxOption,
        "listbox" => Role::ListBox,
        "label" => Role::Label,
        "scroll-view" => Role::ScrollView,
        _ => Role::GenericContainer,
    }
}

fn push(s: &Sem, scale: f64, out: &mut Vec<(NodeId, AkNode)>) -> NodeId {
    let id = NodeId(s.id as u64);
    let mut n = AkNode::new(ak_role(s));
    if let Some(nm) = &s.name {
        n.set_label(nm.clone());
    }
    if let Some(v) = &s.value {
        n.set_value(v.clone());
    }
    if let Some(p) = &s.placeholder {
        n.set_placeholder(p.clone());
    }
    if let Some(a) = &s.author {
        n.set_author_id(a.clone());
    }
    let [x, y, w, h] = s.bounds;
    n.set_bounds(AkRect { x0: x * scale, y0: y * scale, x1: (x + w) * scale, y1: (y + h) * scale });
    for st in &s.states {
        match *st {
            "checked" => n.set_toggled(Toggled::True),
            "unchecked" => n.set_toggled(Toggled::False),
            "selected" => n.set_selected(true),
            "unselected" => n.set_selected(false),
            "disabled" => n.set_disabled(),
            "live-polite" => n.set_live(Live::Polite),
            _ => {}
        }
    }
    for a in &s.actions {
        match *a {
            "click" => n.add_action(Action::Click),
            "focus" => n.add_action(Action::Focus),
            "set-value" => n.add_action(Action::SetValue),
            _ => {}
        }
    }
    let kids: Vec<NodeId> = s.children.iter().map(|c| push(c, scale, out)).collect();
    n.set_children(kids);
    out.push((id, n));
    id
}

pub fn tree_update(d: &Doc, scale: f64, title: &str) -> TreeUpdate {
    let sems = build(d);
    let mut nodes = vec![];
    let kids: Vec<NodeId> = sems.iter().map(|s| push(s, scale, &mut nodes)).collect();
    let mut root = AkNode::new(Role::Window);
    root.set_label(title.to_string());
    root.set_children(kids);
    nodes.push((ROOT, root));
    let focus = d.focus.map(|f| NodeId(f as u64)).filter(|f| nodes.iter().any(|(i, _)| i == f)).unwrap_or(ROOT);
    TreeUpdate { nodes, tree: Some(Tree::new(ROOT)), tree_id: TreeId::ROOT, focus }
}
