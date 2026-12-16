//! The retained tree the protocol drives, with everything a toolkit does to it: style
//! resolution, layout (one Taffy tree for the whole window), animation, painting, hit testing,
//! focus and interaction states. The UI thread owns it; JavaScript only sends patches.

use std::collections::{HashMap, HashSet};

use parley::{Layout, PlainEditor};
use serde_json::{Map, Value, json};
use taffy::{AvailableSpace, NodeId, TaffyTree};
use vello_cpu::kurbo::{Affine, BezPath, Point, Rect, RoundedRect, RoundedRectRadii, Shape};

use crate::anim::{Anim, Spring, SpringSpec};
use crate::paint::{Brush as PBrush, Painter};
use crate::proto::{self, Kind, Op, Props};
use crate::style::{self, Box_, Env, Inh, Rgba, Slot, Style};
use crate::text::{self, Brush, Fonts};

pub struct Input {
    pub editor: PlainEditor<Brush>,
    pub seq: u64,
    pub built_for: Option<Inh>,
}

pub struct Node {
    pub kind: Kind,
    pub raw: Map<String, Value>,
    pub props: Props,
    pub base: Style,
    pub st: Style,
    pub inh: Inh,
    pub parent: u32,
    pub children: Vec<u32>,
    pub tn: NodeId,
    /// Layout result relative to the parent's border box (before the parent's scroll offset).
    pub local: [f32; 4],
    /// Last painted bounds in window coordinates (logical), for hit testing and the trees.
    pub win: Rect,
    pub visible: bool,
    pub content: [f32; 2],
    pub scroll: [f32; 2],
    pub anim: Anim,
    pub laid_out: bool,
    pub text: Option<Layout<Brush>>,
    pub text_for: Option<(String, Inh)>,
    pub text_full_w: f32,
    pub text_w: Option<f32>,
    pub input: Option<Input>,
    pub exiting: bool,
    pub enter: bool,
    pub sdirty: bool,
    pub sub_dirty: bool,
    pub kids_dirty: bool,
}

impl Node {
    pub fn key(&self, id: u32) -> String {
        self.props.id.clone().unwrap_or_else(|| format!("n{id}"))
    }
    pub fn focusable(&self) -> bool {
        if self.props.disabled {
            return false;
        }
        self.props.focusable.unwrap_or(self.kind == Kind::Input || self.props.ev & proto::EV_PRESS != 0)
    }
    fn motion(&self) -> Option<SpringSpec> {
        if let Some([d, b]) = self.props.spring {
            return Some(SpringSpec::new(d, b));
        }
        if let Some(m) = &self.st.motion {
            return Some(SpringSpec::new(m.d, m.b));
        }
        self.props.layout.then(|| SpringSpec::new(0.45, 0.2))
    }
}

#[derive(Default)]
pub struct Drag {
    pub id: u32,
    pub start: (f32, f32),
}

#[derive(Default, Clone, Copy)]
pub struct Times {
    pub style_us: f64,
    pub layout_us: f64,
    pub paint_us: f64,
}

pub struct Doc {
    pub nodes: HashMap<u32, Node>,
    pub root: Vec<u32>,
    pub taffy: TaffyTree<u32>,
    pub troot: NodeId,
    pub fonts: Fonts,
    pub ellipsis: HashMap<(u32, u32), Layout<Brush>>,
    pub env: Env,
    pub size: (f32, f32),
    pub layout_dirty: bool,
    pub root_kids_dirty: bool,
    pub force_style: bool,
    pub rev: u64,
    pub hover: Vec<u32>,
    pub pressed: Vec<u32>,
    pub focus: Option<u32>,
    pub focus_visible: bool,
    pub paint_order: Vec<u32>,
    pub out: Vec<Value>,
    pub ranges: HashMap<u32, (usize, usize)>,
    pub shared: HashMap<String, f32>,
    pub drag: Option<Drag>,
    pub animating: bool,
    pub looping: bool,
    pub damage: Option<Rect>,
    pub matched_from: HashMap<String, Rect>,
    pub times: Times,
    pub ime_area: Option<Rect>,
    pub caret_rect: Option<Rect>,
}

const SCROLL: f32 = 0.0;

fn now_s() -> f64 {
    use std::sync::OnceLock;
    use std::time::Instant;
    static T0: OnceLock<Instant> = OnceLock::new();
    T0.get_or_init(Instant::now).elapsed().as_secs_f64()
}

fn rrect(w: f64, h: f64, r: [f32; 4]) -> BezPath {
    let max = (w.min(h) / 2.0).max(0.0);
    let c = |v: f32| (v as f64).min(max);
    RoundedRect::from_rect(Rect::new(0.0, 0.0, w, h), RoundedRectRadii::new(c(r[0]), c(r[1]), c(r[2]), c(r[3]))).to_path(0.1)
}

fn grad_points(a: f32, w: f64, h: f64) -> (Point, Point) {
    // CSS: 0deg points up, 90deg to the right; the line spans the box's corners.
    let rad = (a as f64).to_radians();
    let (dx, dy) = (rad.sin(), -rad.cos());
    let half = (w * dx.abs() + h * dy.abs()) / 2.0;
    let c = Point::new(w / 2.0, h / 2.0);
    (Point::new(c.x - dx * half, c.y - dy * half), Point::new(c.x + dx * half, c.y + dy * half))
}

impl Doc {
    pub fn new(w: f32, h: f32) -> Doc {
        let mut taffy = TaffyTree::new();
        let troot = taffy
            .new_leaf(taffy::Style {
                size: taffy::Size { width: taffy::Dimension::length(w), height: taffy::Dimension::length(h) },
                flex_direction: taffy::FlexDirection::Column,
                ..Default::default()
            })
            .unwrap();
        Doc {
            nodes: HashMap::new(),
            root: vec![],
            taffy,
            troot,
            fonts: Fonts::new(),
            ellipsis: HashMap::new(),
            env: Env { dark: false, width: w },
            size: (w, h),
            layout_dirty: true,
            root_kids_dirty: true,
            force_style: true,
            rev: 1,
            hover: vec![],
            pressed: vec![],
            focus: None,
            focus_visible: false,
            paint_order: vec![],
            out: vec![],
            ranges: HashMap::new(),
            shared: HashMap::new(),
            drag: None,
            animating: false,
            looping: false,
            damage: None,
            matched_from: HashMap::new(),
            times: Times::default(),
            ime_area: None,
            caret_rect: None,
        }
    }

    pub fn emit(&mut self, v: Value) {
        self.out.push(v);
    }

    pub fn resize(&mut self, w: f32, h: f32) {
        if (w, h) != self.size {
            self.size = (w, h);
            let crossed = bucket(self.env.width) != bucket(w);
            self.env.width = w;
            if crossed {
                self.force_style = true;
            }
            let st = taffy::Style {
                size: taffy::Size { width: taffy::Dimension::length(w), height: taffy::Dimension::length(h) },
                flex_direction: taffy::FlexDirection::Column,
                ..Default::default()
            };
            self.taffy.set_style(self.troot, st).ok();
            self.layout_dirty = true;
            self.damage_all();
        }
    }

    pub fn set_dark(&mut self, dark: bool) {
        if self.env.dark != dark {
            self.env.dark = dark;
            self.force_style = true;
            self.layout_dirty = true;
            self.damage_all();
        }
    }

    pub fn damage_all(&mut self) {
        self.damage = Some(Rect::new(0.0, 0.0, self.size.0 as f64, self.size.1 as f64));
    }

    pub fn damage(&mut self, r: Rect) {
        if r.width() <= 0.0 || r.height() <= 0.0 {
            return;
        }
        let r = r.inflate(2.0, 2.0);
        self.damage = Some(match self.damage {
            Some(d) => d.union(r),
            None => r,
        });
    }

    fn damage_node(&mut self, id: u32) {
        if let Some(n) = self.nodes.get(&id) {
            let r = n.win;
            let sh = n.st.shadow.as_ref().map(|s| (s.0.abs() + s.1 * 1.5) as f64).unwrap_or(0.0) + n.st.ring.as_ref().map(|r| (r.0 + r.1) as f64 + 2.0).unwrap_or(0.0);
            self.damage(r.inflate(sh, sh));
        }
    }

    fn mark(&mut self, id: u32) {
        if let Some(n) = self.nodes.get_mut(&id) {
            n.sdirty = true;
        }
        let mut p = self.nodes.get(&id).map(|n| n.parent).unwrap_or(0);
        while p != 0 {
            let Some(n) = self.nodes.get_mut(&p) else { break };
            if n.sub_dirty {
                break;
            }
            n.sub_dirty = true;
            p = n.parent;
        }
        self.layout_dirty = true;
    }

    // ------------------------------------------------------------------ ops

    pub fn apply(&mut self, op: Op) -> Result<(), String> {
        match op {
            Op::Create(id, kind, raw) => {
                let props = proto::decode(&raw);
                let mut base = Style::default();
                if let Some(t) = &props.tw {
                    base.merge(t)
                }
                if let Some(s) = &props.style {
                    base.merge(s)
                }
                let tn = self.taffy.new_leaf_with_context(taffy::Style::default(), id).map_err(|e| e.to_string())?;
                let input = (kind == Kind::Input).then(|| Input { editor: PlainEditor::new(14.0), seq: 0, built_for: None });
                let enter = base.enter.is_some();
                self.nodes.insert(
                    id,
                    Node {
                        kind,
                        raw,
                        props,
                        base,
                        st: Style::default(),
                        inh: Inh::default(),
                        parent: 0,
                        children: vec![],
                        tn,
                        local: [0.0; 4],
                        win: Rect::ZERO,
                        visible: false,
                        content: [0.0; 2],
                        scroll: [0.0; 2],
                        anim: Anim::new(),
                        laid_out: false,
                        text: None,
                        text_for: None,
                        text_full_w: 0.0,
                        text_w: None,
                        input,
                        exiting: false,
                        enter,
                        sdirty: true,
                        sub_dirty: true,
                        kids_dirty: false,
                    },
                );
                if let Some(n) = self.nodes.get_mut(&id)
                    && let Some(i) = &mut n.input
                {
                    let v = n.props.value.clone().unwrap_or_default();
                    i.editor.set_text(&v);
                }
                Ok(())
            }
            Op::Patch(id, patch) => {
                self.damage_node(id);
                let n = self.nodes.get_mut(&id).ok_or_else(|| format!("patch: unknown node {id}"))?;
                for (k, v) in patch {
                    if v.is_null() {
                        n.raw.remove(&k);
                    } else {
                        n.raw.insert(k, v);
                    }
                }
                n.props = proto::decode(&n.raw);
                let mut base = Style::default();
                if let Some(t) = &n.props.tw {
                    base.merge(t)
                }
                if let Some(s) = &n.props.style {
                    base.merge(s)
                }
                n.base = base;
                self.mark(id);
                Ok(())
            }
            Op::Text(id, text) => {
                self.damage_node(id);
                let n = self.nodes.get_mut(&id).ok_or_else(|| format!("text: unknown node {id}"))?;
                n.props.text = Some(text.clone());
                n.raw.insert("text".into(), Value::String(text));
                let parent = n.parent;
                self.mark(id);
                // A raw text node's text is drawn by its parent <text>.
                if parent != 0 && self.nodes.get(&parent).is_some_and(|p| p.kind == Kind::Text) {
                    self.mark(parent);
                }
                Ok(())
            }
            Op::Value(id, value, ack) => {
                let n = self.nodes.get_mut(&id).ok_or_else(|| format!("value: unknown node {id}"))?;
                let Some(i) = &mut n.input else { return Err(format!("value: not an input {id}")) };
                if ack < i.seq || i.editor.raw_text() == value {
                    return Ok(());
                }
                i.editor.set_text(&value);
                let mut d = i.editor.driver(&mut self.fonts.fcx, &mut self.fonts.lcx);
                d.move_to_text_end();
                self.damage_node(id);
                self.mark(id);
                Ok(())
            }
            Op::Insert(parent, child, before) => {
                if !self.nodes.contains_key(&child) {
                    return Err(format!("insert: unknown child {child}"));
                }
                let old = self.nodes[&child].parent;
                let attached = old != 0 || self.root.contains(&child);
                if attached {
                    self.detach(child);
                }
                let list = if parent == 0 {
                    self.root_kids_dirty = true;
                    &mut self.root
                } else {
                    let p = self.nodes.get_mut(&parent).ok_or_else(|| format!("insert: unknown parent {parent}"))?;
                    p.kids_dirty = true;
                    &mut p.children
                };
                let at = if before == 0 { list.len() } else { list.iter().position(|c| *c == before).unwrap_or(list.len()) };
                list.insert(at, child);
                self.nodes.get_mut(&child).unwrap().parent = parent;
                self.mark(child);
                if parent != 0 {
                    self.mark(parent);
                }
                Ok(())
            }
            Op::Remove(_parent, child) => {
                let has_exit = self.nodes.get(&child).is_some_and(|n| n.st.exit.is_some() && n.laid_out && n.visible);
                if let Some(m) = self.nodes.get(&child).and_then(|n| n.props.matched.clone()) {
                    let r = self.nodes[&child].win;
                    self.matched_from.insert(m, r);
                }
                if has_exit {
                    self.start_exit(child);
                } else {
                    self.damage_node(child);
                    self.detach(child);
                    self.delete(child);
                }
                Ok(())
            }
            Op::Focus(id) => {
                self.set_focus(Some(id), false);
                Ok(())
            }
            Op::Blur => {
                self.set_focus(None, false);
                Ok(())
            }
            Op::Scroll(id, x, y) => {
                if let Some(n) = self.nodes.get_mut(&id) {
                    n.scroll = [x, y];
                }
                self.layout_dirty = true;
                self.damage_node(id);
                Ok(())
            }
        }
    }

    fn detach(&mut self, child: u32) {
        let Some(n) = self.nodes.get(&child) else { return };
        let parent = n.parent;
        if parent == 0 {
            self.root.retain(|c| *c != child);
            self.root_kids_dirty = true;
        } else if let Some(p) = self.nodes.get_mut(&parent) {
            p.children.retain(|c| *c != child);
            p.kids_dirty = true;
            self.mark(parent);
        }
        if let Some(n) = self.nodes.get_mut(&child) {
            n.parent = 0;
        }
        self.layout_dirty = true;
    }

    fn delete(&mut self, id: u32) {
        if let Some(n) = self.nodes.remove(&id) {
            self.taffy.remove(n.tn).ok();
            self.ranges.remove(&id);
            if self.focus == Some(id) {
                self.focus = None;
            }
            self.hover.retain(|h| *h != id);
            self.pressed.retain(|h| *h != id);
            for c in n.children {
                self.delete(c)
            }
        }
    }

    fn start_exit(&mut self, id: u32) {
        let n = self.nodes.get_mut(&id).unwrap();
        n.exiting = true;
        let [x, y, w, h] = n.local;
        // Out of the flow at its last place, so siblings reflow (and animate if they have `layout`).
        let mut st = self.taffy.style(n.tn).cloned().unwrap_or_default();
        st.position = taffy::Position::Absolute;
        st.inset = taffy::Rect {
            left: taffy::LengthPercentageAuto::length(x),
            top: taffy::LengthPercentageAuto::length(y),
            right: taffy::LengthPercentageAuto::auto(),
            bottom: taffy::LengthPercentageAuto::auto(),
        };
        st.size = taffy::Size { width: taffy::Dimension::length(w), height: taffy::Dimension::length(h) };
        st.margin = taffy::Rect::zero();
        self.taffy.set_style(n.tn, st).ok();
        let tr = n.st.exit.clone().unwrap_or_default();
        n.anim.on = true;
        if n.anim.spec.is_none() {
            n.anim.spec = Some(SpringSpec::new(0.35, 0.0));
        }
        transition_target(&mut n.anim, &tr, w, h, false);
        self.layout_dirty = true;
        self.animating = true;
    }

    // ------------------------------------------------------------------ style and layout

    /// Resolves styles where something changed and pushes them into Taffy.
    pub fn resolve_styles(&mut self) {
        let force = std::mem::take(&mut self.force_style);
        if self.root_kids_dirty {
            let tns: Vec<NodeId> = self.root.iter().filter_map(|c| self.nodes.get(c).map(|n| n.tn)).collect();
            self.taffy.set_children(self.troot, &tns).ok();
            self.root_kids_dirty = false;
        }
        let roots = self.root.clone();
        let inh = Inh::default();
        for id in roots {
            self.resolve_node(id, &inh, Slot::Normal, force);
        }
    }

    fn resolve_node(&mut self, id: u32, parent_inh: &Inh, slot: Slot, force: bool) {
        let Some(n) = self.nodes.get_mut(&id) else { return };
        if !(force || n.sdirty || n.sub_dirty) {
            return;
        }
        let this = force || n.sdirty;
        n.sdirty = false;
        n.sub_dirty = false;
        let mut inh_changed = false;
        if this {
            let st = n.base.resolve(&self.env, n.props.disabled);
            let inh = parent_inh.with(&st);
            inh_changed = inh != n.inh;
            n.inh = inh;
            n.st = st;
            let kind = match n.kind {
                Kind::Text | Kind::Raw | Kind::Input => Box_::Leaf,
                Kind::Scroll => Box_::Scroll { horizontal: n.props.horizontal },
                Kind::VList => Box_::Scroll { horizontal: false },
                Kind::View => Box_::Flex,
            };
            let mut ts = style::to_taffy(&n.st, kind, slot, 0.0);
            if n.exiting {
                ts = self.taffy.style(n.tn).cloned().unwrap_or(ts);
            }
            if n.kind == Kind::VList {
                // The list's rows are placed absolutely; its own size comes from its parent.
                ts.overflow.y = taffy::Overflow::Scroll;
                ts.min_size.height = taffy::LengthPercentageAuto::length(0.0);
            }
            if self.taffy.style(n.tn).ok() != Some(&ts) {
                self.taffy.set_style(n.tn, ts).ok();
            }
            let spec = n.motion();
            n.anim.spec = spec.or(n.anim.spec.filter(|_| n.exiting));
            // Text content and its layout.
            match n.kind {
                Kind::Text | Kind::Raw => {
                    let mut s = n.props.text.clone().unwrap_or_default();
                    if s.is_empty() && n.kind == Kind::Text {
                        let kids = n.children.clone();
                        for c in kids {
                            if let Some(t) = self.nodes.get(&c).and_then(|c| c.props.text.clone()) {
                                s.push_str(&t);
                            }
                        }
                    }
                    let n = self.nodes.get_mut(&id).unwrap();
                    let key = (s, n.inh.clone());
                    if n.text_for.as_ref() != Some(&key) {
                        let mut l = self.fonts.build(&key.0, &n.inh);
                        l.break_all_lines(None);
                        n.text_full_w = l.full_width();
                        n.text = Some(l);
                        n.text_w = None;
                        n.text_for = Some(key);
                        self.taffy.mark_dirty(n.tn).ok();
                    }
                }
                Kind::Input => {
                    let inh = n.inh.clone();
                    let multiline = n.props.multiline;
                    let i = n.input.as_mut().unwrap();
                    if i.built_for.as_ref() != Some(&inh) {
                        let text = i.editor.raw_text().to_string();
                        let mut e = self.fonts.editor(&inh, multiline);
                        e.set_text(&text);
                        i.editor = e;
                        i.built_for = Some(inh);
                        self.taffy.mark_dirty(n.tn).ok();
                    }
                }
                _ => {}
            }
        }
        let n = self.nodes.get_mut(&id).unwrap();
        if n.kids_dirty {
            n.kids_dirty = false;
            let kids = n.children.clone();
            let tn = n.tn;
            let tns: Vec<NodeId> = kids.iter().filter_map(|c| self.nodes.get(c).map(|k| k.tn)).collect();
            if !matches!(self.nodes[&id].kind, Kind::Text | Kind::Raw | Kind::Input) {
                self.taffy.set_children(tn, &tns).ok();
            }
        }
        let n = &self.nodes[&id];
        if matches!(n.kind, Kind::Text | Kind::Raw | Kind::Input) {
            return;
        }
        let inh = n.inh.clone();
        let kids = n.children.clone();
        let (kind, est) = (n.kind, n.props.estimate.unwrap_or(28.0));
        let child_force = force || (this && inh_changed);
        for c in kids {
            let slot = match kind {
                Kind::Scroll => Slot::InScroll,
                Kind::VList => Slot::VRow(self.nodes.get(&c).and_then(|k| k.props.index).unwrap_or(0), est as u32),
                _ => Slot::Normal,
            };
            self.resolve_node(c, &inh, slot, child_force);
        }
    }

    pub fn layout(&mut self) {
        let t0 = std::time::Instant::now();
        self.resolve_styles();
        let t1 = std::time::Instant::now();
        let Doc { taffy, nodes, fonts, troot, .. } = self;
        let avail = taffy::Size { width: AvailableSpace::Definite(self.size.0), height: AvailableSpace::Definite(self.size.1) };
        taffy
            .compute_layout_with_measure(*troot, avail, |inputs, _tn, ctx, style| {
                let Some(id) = ctx.copied() else {
                    return taffy::compute_leaf_layout(inputs, style, |_, _| 0.0, |_, _| taffy::Size::ZERO);
                };
                let Some(n) = nodes.get_mut(&id) else {
                    return taffy::compute_leaf_layout(inputs, style, |_, _| 0.0, |_, _| taffy::Size::ZERO);
                };
                taffy::compute_leaf_layout(inputs, style, |_, _| 0.0, |known, avail| measure(n, fonts, known, avail))
            })
            .ok();
        // Read back, recursively: local rects, scroll extents, layout animation.
        let roots = self.root.clone();
        for id in roots {
            self.read_layout(id);
        }
        self.layout_dirty = false;
        self.rev += 1;
        let t2 = std::time::Instant::now();
        self.times.style_us += (t1 - t0).as_secs_f64() * 1e6;
        self.times.layout_us += (t2 - t1).as_secs_f64() * 1e6;
    }

    fn read_layout(&mut self, id: u32) {
        let Some(n) = self.nodes.get(&id) else { return };
        let Ok(l) = self.taffy.layout(n.tn) else { return };
        let new = [l.location.x, l.location.y, l.size.width, l.size.height];
        let pad = [l.padding.right + l.border.right, l.padding.bottom + l.border.bottom];
        let kids = n.children.clone();
        let kind = n.kind;
        let mut content = [0.0f32, 0.0f32];
        for c in &kids {
            if let Some(k) = self.nodes.get(c)
                && let Ok(kl) = self.taffy.layout(k.tn)
            {
                content[0] = content[0].max(kl.location.x + kl.size.width + kl.margin.right);
                content[1] = content[1].max(kl.location.y + kl.size.height + kl.margin.bottom);
            }
        }
        let n = self.nodes.get_mut(&id).unwrap();
        content[0] += pad[0];
        content[1] += pad[1];
        if kind == Kind::VList {
            content[1] = n.props.count.unwrap_or(0) as f32 * n.props.estimate.unwrap_or(28.0);
        }
        n.content = content;
        if matches!(kind, Kind::Scroll | Kind::VList) {
            n.scroll[0] = n.scroll[0].clamp(0.0, (content[0] - new[2]).max(0.0));
            n.scroll[1] = n.scroll[1].clamp(0.0, (content[1] - new[3]).max(0.0));
        }
        let changed = n.local != new;
        let first = !n.laid_out;
        if changed || first {
            let spec = n.anim.spec;
            let animate_layout = spec.is_some() && !first && !n.exiting;
            if animate_layout {
                if !n.anim.on {
                    n.anim.x.snap(n.local[0]);
                    n.anim.y.snap(n.local[1]);
                    n.anim.w.snap(n.local[2]);
                    n.anim.h.snap(n.local[3]);
                }
                n.anim.on = true;
                n.anim.x.target = new[0];
                n.anim.y.target = new[1];
                n.anim.w.target = new[2];
                n.anim.h.target = new[3];
                self.animating = true;
            } else {
                n.anim.x.snap(new[0]);
                n.anim.y.snap(new[1]);
                n.anim.w.snap(new[2]);
                n.anim.h.snap(new[3]);
            }
            n.local = new;
        }
        if first {
            n.laid_out = true;
            if n.enter
                && let Some(tr) = n.st.enter.clone()
            {
                n.anim.on = true;
                if n.anim.spec.is_none() {
                    n.anim.spec = Some(SpringSpec::new(0.35, 0.0));
                }
                transition_target(&mut n.anim, &tr, new[2], new[3], true);
                self.animating = true;
            }
            if let Some(m) = n.props.matched.clone()
                && let Some(from) = self.matched_from.remove(&m)
            {
                // Shared element: start from where the other element with this id was drawn,
                // as an offset and size relative to this one's place (resolved when painted).
                n.anim.on = true;
                if n.anim.spec.is_none() {
                    n.anim.spec = Some(SpringSpec::new(0.5, 0.15));
                }
                n.anim.w.v = from.width() as f32;
                n.anim.h.v = from.height() as f32;
                n.anim.dx.v = f32::NAN; // resolved against the window position at the first paint
                n.anim.dy.v = from.x0 as f32;
                n.anim.blur.v = from.y0 as f32;
                self.animating = true;
            }
        }
        for c in kids {
            self.read_layout(c);
        }
    }

    pub fn step(&mut self, dt: f32) {
        let mut busy = false;
        let mut done = vec![];
        let mut dmg = vec![];
        for (id, n) in self.nodes.iter_mut() {
            if !n.anim.on {
                continue;
            }
            let b = n.anim.step(dt);
            if b {
                dmg.push(*id);
            }
            busy |= b;
            if !b {
                if n.exiting {
                    done.push(*id);
                } else if n.anim.fill.is_none() && n.anim.spec.is_none() {
                    n.anim.on = false;
                }
            }
        }
        for id in dmg {
            self.damage_node(id);
        }
        for id in done {
            self.damage_node(id);
            self.detach(id);
            self.delete(id);
        }
        if !self.matched_from.is_empty() && !busy {
            self.matched_from.clear();
        }
        self.animating = busy;
    }

    // ------------------------------------------------------------------ paint

    pub fn paint(&mut self, p: &mut dyn Painter, scale: f64) {
        self.paint_with_base(p, scale, Affine::IDENTITY, None);
    }

    pub fn full_damage_hint(&mut self) {
        self.damage_all();
    }

    /// Paints the window, or only what intersects `damage` (logical), under `pre * scale`.
    pub fn paint_with_base(&mut self, p: &mut dyn Painter, scale: f64, pre: Affine, damage: Option<Rect>) {
        let t0 = std::time::Instant::now();
        let time = now_s();
        let partial = damage.is_some();
        let saved_order = partial.then(|| std::mem::take(&mut self.paint_order));
        self.paint_order.clear();
        if !partial {
            self.looping = false;
        }
        let bg = if self.env.dark { Rgba::hex(0x16171b) } else { Rgba::hex(0xf4f5f8) };
        let base = pre * Affine::scale(scale);
        p.set_transform(base);
        let full = Rect::new(0.0, 0.0, self.size.0 as f64, self.size.1 as f64);
        let clip = damage.map(|d| d.intersect(full)).unwrap_or(full);
        p.fill(&clip.to_path(0.1), &PBrush::Solid(bg));
        let roots = self.root.clone();
        for id in roots {
            self.paint_node(id, p, Affine::IDENTITY, base, clip, time);
        }
        if let Some(o) = saved_order {
            self.paint_order = o;
        }
        self.times.paint_us += t0.elapsed().as_secs_f64() * 1e6;
    }

    fn paint_node(&mut self, id: u32, p: &mut dyn Painter, parent_t: Affine, base: Affine, clip: Rect, time: f64) {
        let Some(n) = self.nodes.get(&id) else { return };
        if n.st.hidden == Some(true) {
            return;
        }
        let dark = self.env.dark;
        let (x, y, mut w, mut h) = if n.anim.on { (n.anim.x.v, n.anim.y.v, n.anim.w.v, n.anim.h.v) } else { (n.local[0], n.local[1], n.local[2], n.local[3]) };
        let hov = self.hover.contains(&id);
        let prs = self.pressed.contains(&id);
        let foc = self.focus == Some(id);
        let st = &n.st;
        // Interaction states, resolved here at paint time (no render).
        let mut fill = st.fill.as_ref().map(|c| c.resolve(dark));
        let mut bc = st.bc.as_ref().map(|c| c.resolve(dark));
        let mut k = st.scale.unwrap_or(1.0) as f64;
        let mut off = st.off.unwrap_or([0.0, 0.0]);
        let mut color = n.inh.color(dark);
        let mut ring = None;
        if hov && let Some(hs) = &st.hover {
            if let Some(c) = &hs.fill {
                fill = Some(c.resolve(dark))
            }
            if let Some(c) = &hs.bc {
                bc = Some(c.resolve(dark))
            }
            if let Some(s) = hs.scale {
                k *= s as f64
            }
        }
        if prs && let Some(ps) = &st.press {
            if let Some(c) = &ps.fill {
                fill = Some(c.resolve(dark))
            }
            if let Some(c) = &ps.bc {
                bc = Some(c.resolve(dark))
            }
            if let Some(s) = ps.scale {
                k *= s as f64
            }
            if let Some(c) = &ps.color {
                color = c.resolve(dark)
            }
            if let Some(o) = ps.off {
                off = [off[0] + o[0], off[1] + o[1]]
            }
        }
        if foc && let Some(fs) = &st.focus {
            if let Some(c) = &fs.fill {
                fill = Some(c.resolve(dark))
            }
            if let Some(c) = &fs.bc {
                bc = Some(c.resolve(dark))
            }
            if self.focus_visible || n.kind == Kind::Input {
                ring = fs.ring.as_ref().map(|(w, o, c)| (*w, *o, c.resolve(dark)));
            }
        }
        let mut opacity = st.opacity.unwrap_or(1.0);
        let mut rot = st.rot.unwrap_or(0.0).to_radians() as f64;
        let mut blur = st.blur.unwrap_or(0.0);
        // Loops: a function of time, no state.
        let mut looping = false;
        if let Some(l) = &st.loop_ {
            looping = true;
            let ph = (time / l.p.max(0.05)).fract();
            let wave = 0.5 - 0.5 * (ph * std::f64::consts::TAU).cos();
            match l.k.as_str() {
                "spin" => rot += ph * std::f64::consts::TAU,
                "pulse" => opacity *= 1.0 - 0.5 * wave as f32,
                "ping" => k *= 1.0 + 0.25 * wave,
                "bounce" => off[1] -= 0.25 * h * wave as f32,
                _ => {
                    let to = l.to.unwrap_or([0.5, 0.0]);
                    off[0] += to[0] * w * wave as f32;
                    off[1] += to[1] * h * wave as f32;
                }
            }
        }
        // Animated channels.
        let a = &n.anim;
        let mut matched_pending = false;
        if a.on {
            opacity *= a.opacity.v.clamp(0.0, 1.0);
            k *= a.scale.v as f64;
            if a.dx.v.is_nan() {
                matched_pending = true;
            } else {
                off = [off[0] + a.dx.v, off[1] + a.dy.v];
                blur += a.blur.v.max(0.0) * (n.st.enter.as_deref() == Some("blur") || n.st.exit.as_deref() == Some("blur")) as i32 as f32;
            }
            if let Some(f) = &a.fill {
                fill = Some(Rgba([f[0].v, f[1].v, f[2].v, f[3].v]));
            }
        }
        // UI-thread bindings: evaluated from shared values each frame.
        if let Some(binds) = &n.props.bind {
            for b in binds {
                let v = self.shared.get(&b.src).copied().unwrap_or(0.0);
                let o = interp(b, v);
                match b.p.as_str() {
                    "opacity" => opacity *= o,
                    "scale" => k *= o as f64,
                    "rotate" => rot += (o as f64).to_radians(),
                    "blur" => blur += o,
                    "x" => off[0] += o,
                    "y" => off[1] += o,
                    _ => {}
                }
            }
        }
        if let Some(d) = &self.drag
            && d.id == id
        {
            // drag offset lives in anim.dx/dy (snapped while dragging)
        }
        let n_kind = n.kind;
        let local_t = Affine::translate((x as f64 + off[0] as f64, y as f64 + off[1] as f64));
        let mut t = parent_t * local_t;
        if matched_pending {
            // First frame of a shared-element transition: express the old window rect as an offset.
            let here = t.transform_rect_bbox(Rect::new(0.0, 0.0, 1.0, 1.0)).origin();
            let n = self.nodes.get_mut(&id).unwrap();
            let fx = n.anim.dy.v;
            let fy = n.anim.blur.v;
            n.anim.dx = Spring { v: fx - here.x as f32, vel: 0.0, target: 0.0 };
            n.anim.dy = Spring { v: fy - here.y as f32, vel: 0.0, target: 0.0 };
            n.anim.blur = Spring::at(0.0);
            n.anim.w.target = n.local[2];
            n.anim.h.target = n.local[3];
            w = n.anim.w.v;
            h = n.anim.h.v;
            t = t * Affine::translate((n.anim.dx.v as f64, n.anim.dy.v as f64));
            self.animating = true;
        }
        let (wf, hf) = (w as f64, h as f64);
        if k != 1.0 || rot != 0.0 {
            t = t * Affine::translate((wf / 2.0, hf / 2.0)) * Affine::rotate(rot) * Affine::scale(k) * Affine::translate((-wf / 2.0, -hf / 2.0));
        }
        let win = t.transform_rect_bbox(Rect::new(0.0, 0.0, wf, hf));
        let n = self.nodes.get_mut(&id).unwrap();
        n.win = win;
        let shadow_pad = n.st.shadow.as_ref().map(|s| (s.0.abs() + s.1 * 1.5) as f64).unwrap_or(0.0) + if ring.is_some() { 8.0 } else { 0.0 };
        let visible = win.inflate(shadow_pad, shadow_pad).intersect(clip).area() > 0.0 && opacity > 0.001;
        n.visible = visible;
        if looping && visible {
            self.looping = true;
        }
        if !visible {
            return;
        }
        let interactive = n.focusable() || n.props.drag.is_some() || n.props.ev != 0 || n.st.hover.is_some();
        if interactive || n.kind == Kind::Scroll || n.kind == Kind::VList {
            self.paint_order.push(id);
        }
        let n = &self.nodes[&id];
        let st = &n.st;
        p.set_transform(base * t);
        let layered = opacity < 0.999 || (blur > 0.0 && p.can_blur());
        if layered {
            p.push_layer(None, opacity, blur);
        }
        let radii = st.radii();
        let shape = rrect(wf, hf, radii);
        if let Some((dy, b, c)) = &st.shadow {
            let r = radii[0] as f64;
            p.shadow(Rect::new(0.0, *dy as f64, wf, hf + *dy as f64), r.min(wf.min(hf) / 2.0), (*b as f64 / 2.0).max(0.5), c.resolve(dark));
        }
        if let Some(bb) = st.bblur
            && bb > 0.0
        {
            // Backdrop blur: what is behind this element is painted again, blurred, inside its
            // shape (a re-paint, not a read-back: neither painter can read back mid-scene).
            if p.can_blur() {
                self.paint_backdrop(id, p, base, t, &shape, bb, time);
            }
            p.set_transform(base * t);
        }
        let n = &self.nodes[&id];
        let st = &n.st;
        if let Some(g) = &st.grad
            && !g.s.is_empty()
        {
            let (p0, p1) = grad_points(g.a, wf, hf);
            let stops: Vec<(f32, Rgba)> = g.s.iter().map(|(o, c)| (*o, c.resolve(dark))).collect();
            p.fill(&shape, &PBrush::Linear(p0, p1, stops));
        } else if let Some(f) = fill {
            p.fill(&shape, &PBrush::Solid(f));
        }
        let bw = st.bw.unwrap_or(0.0);
        if bw > 0.0 {
            let c = bc.unwrap_or(if dark { Rgba::hex(0x3a3b42) } else { Rgba::hex(0xe5e7eb) });
            let hb = bw as f64 / 2.0;
            let inner = RoundedRect::from_rect(Rect::new(hb, hb, wf - hb, hf - hb), RoundedRectRadii::new((radii[0] as f64 - hb).max(0.0), (radii[1] as f64 - hb).max(0.0), (radii[2] as f64 - hb).max(0.0), (radii[3] as f64 - hb).max(0.0)));
            p.stroke(&inner.to_path(0.1), bw as f64, &PBrush::Solid(c));
        } else if let Some((rw, _, c)) = &st.ring
            && st.focus.is_none()
        {
            let hb = *rw as f64 / 2.0;
            p.stroke(&rrect(wf, hf, radii), *rw as f64 + 0.0 * hb, &PBrush::Solid(c.resolve(dark)));
        }
        // Content
        let pad = [st.pl.unwrap_or(0.0) + bw, st.pt.unwrap_or(0.0) + bw, st.pr.unwrap_or(0.0) + bw, st.pb.unwrap_or(0.0) + bw];
        match n_kind {
            Kind::Text | Kind::Raw => self.paint_text(id, p, color, pad, w),
            Kind::Input => self.paint_input(id, p, base * t, pad, w, h, foc),
            _ => {}
        }
        let n = &self.nodes[&id];
        let clips = n.st.clip == Some(true) || matches!(n.kind, Kind::Scroll | Kind::VList);
        let kids = n.children.clone();
        let scroll = n.scroll;
        let mut child_clip = clip;
        if clips {
            p.push_layer(Some(&shape), 1.0, 0.0);
            child_clip = clip.intersect(win);
        }
        let child_t = t * Affine::translate((-scroll[0] as f64, -scroll[1] as f64));
        for c in kids {
            self.paint_node(c, p, child_t, base, child_clip, time);
        }
        if clips {
            p.pop_layer();
        }
        if let Some((rw, ro, c)) = ring {
            p.set_transform(base * t);
            let o = ro as f64 + rw as f64 / 2.0;
            let r = RoundedRect::from_rect(Rect::new(-o, -o, wf + o, hf + o), radii[0] as f64 + o);
            p.stroke(&r.to_path(0.1), rw as f64, &PBrush::Solid(c));
        }
        if layered {
            p.pop_layer();
        }
    }

    /// Re-paints, blurred and clipped to `shape`, the siblings drawn before `id` under the
    /// nearest clipping ancestor (or the window). Costs a second paint of that content.
    fn paint_backdrop(&mut self, id: u32, p: &mut dyn Painter, base: Affine, t: Affine, shape: &BezPath, radius: f32, time: f64) {
        let parent = self.nodes[&id].parent;
        let Some(pn) = self.nodes.get(&parent) else { return };
        let siblings: Vec<u32> = pn.children.iter().copied().take_while(|c| *c != id).collect();
        let pt = t * Affine::translate((-(self.nodes[&id].local[0] as f64), -(self.nodes[&id].local[1] as f64)));
        p.set_transform(base * t);
        p.push_layer(Some(shape), 1.0, 0.0);
        p.set_transform(base * t);
        p.push_layer(None, 1.0, radius);
        // Parent's own background first, then the earlier siblings.
        if let Some(f) = pn.st.fill.as_ref().map(|c| c.resolve(self.env.dark)) {
            p.set_transform(base * pt);
            p.fill(&Rect::new(0.0, 0.0, pn.local[2] as f64, pn.local[3] as f64).to_path(0.1), &PBrush::Solid(f));
        }
        let order = std::mem::take(&mut self.paint_order);
        let big = Rect::new(-1e5, -1e5, 1e5, 1e5);
        for s in siblings {
            let saved = self.nodes.get(&s).map(|n| n.win);
            self.paint_node(s, p, pt, base, big, time);
            if let (Some(w), Some(n)) = (saved, self.nodes.get_mut(&s)) {
                n.win = w;
            }
        }
        self.paint_order = order;
        p.pop_layer();
        p.pop_layer();
    }

    fn ellipsis(&mut self, inh: &Inh) -> Layout<Brush> {
        let key = (inh.size().to_bits(), inh.weight.unwrap_or(400.0).to_bits());
        if !self.ellipsis.contains_key(&key) {
            let mut l = self.fonts.build("…", inh);
            l.break_all_lines(None);
            self.ellipsis.insert(key, l);
        }
        self.ellipsis[&key].clone()
    }

    fn paint_text(&mut self, id: u32, p: &mut dyn Painter, color: Rgba, pad: [f32; 4], w: f32) {
        let n = self.nodes.get(&id).unwrap();
        let inner_w = (w - pad[0] - pad[2]).max(0.0);
        let wrap = n.st.wrap_text == Some(true) || n.st.lines.is_some();
        let truncate = n.st.truncate == Some(true) && !wrap;
        let aligned = n.inh.align.as_deref().is_some_and(|a| a != "start");
        let inh = n.inh.clone();
        let ell = if truncate && n.text_full_w > inner_w + 0.5 { Some(self.ellipsis(&inh)) } else { None };
        let n = self.nodes.get_mut(&id).unwrap();
        let Some(layout) = n.text.as_mut() else { return };
        if (wrap || aligned) && n.text_w != Some(inner_w) {
            text::align(layout, Some(inner_w), &inh);
            n.text_w = Some(inner_w);
        }
        text::draw(p, layout, pad[0] as f64, pad[1] as f64, color, truncate.then_some(inner_w), ell.as_ref());
    }

    fn paint_input(&mut self, id: u32, p: &mut dyn Painter, t: Affine, pad: [f32; 4], w: f32, h: f32, focused: bool) {
        let dark = self.env.dark;
        let Doc { nodes, fonts, .. } = self;
        let n = nodes.get_mut(&id).unwrap();
        let color = n.inh.color(dark);
        let lh = n.inh.line_height();
        let multiline = n.props.multiline;
        let inner_w = (w - pad[0] - pad[2]).max(1.0);
        let inner_h = (h - pad[1] - pad[3]).max(0.0);
        let placeholder = n.props.placeholder.clone();
        let inh = n.inh.clone();
        let accent = Rgba::hex(0x6b5cf2);
        let i = n.input.as_mut().unwrap();
        i.editor.set_width(if multiline { Some(inner_w) } else { None });
        let layout = i.editor.layout(&mut fonts.fcx, &mut fonts.lcx).clone();
        let text_w = layout.full_width();
        let y0 = if multiline { pad[1] } else { pad[1] + ((inner_h - lh) / 2.0).max(0.0) };
        // Keep the caret in view in a one-line field.
        let caret = i.editor.cursor_geometry(1.5);
        let mut sx = 0.0f32;
        if !multiline && let Some(c) = caret {
            let cx = c.x0 as f32;
            if cx > inner_w - 2.0 {
                sx = cx - inner_w + 2.0;
            }
        }
        let _ = text_w;
        let clip = Rect::new(pad[0] as f64 - 1.0, 0.0, (w - pad[2]) as f64 + 1.0, h as f64).to_path(0.1);
        p.push_layer(Some(&clip), 1.0, 0.0);
        let ox = (pad[0] - sx) as f64;
        let oy = y0 as f64;
        if focused {
            for (r, _) in i.editor.selection_geometry() {
                let rr = Rect::new(r.x0 + ox, r.y0 + oy, r.x1 + ox, r.y1 + oy);
                p.fill(&rr.to_path(0.1), &PBrush::Solid(accent.alpha(0.3)));
            }
        }
        if i.editor.raw_text().is_empty() && !i.editor.is_composing() {
            if let Some(ph) = placeholder {
                let mut l = fonts.build(&ph, &inh);
                l.break_all_lines(None);
                text::draw(p, &l, ox, oy, color.alpha(0.45), None, None);
            }
        } else {
            text::draw(p, &layout, ox, oy, color, None, None);
            if let Some(r) = i.editor.raw_compose().clone() {
                // Preedit: underlined.
                for (b, _) in parley::Selection::new(parley::Cursor::from_byte_index(&layout, r.start, parley::Affinity::Downstream), parley::Cursor::from_byte_index(&layout, r.end, parley::Affinity::Upstream)).geometry(&layout) {
                    let u = Rect::new(b.x0 + ox, b.y1 + oy - 1.5, b.x1 + ox, b.y1 + oy - 0.5);
                    p.fill(&u.to_path(0.1), &PBrush::Solid(color));
                }
            }
        }
        if focused && let Some(c) = caret {
            let cr = Rect::new(c.x0 + ox, c.y0 + oy, c.x0 + ox + 1.5, c.y1 + oy);
            p.fill(&cr.to_path(0.1), &PBrush::Solid(accent));
            let scale = t.as_coeffs()[0].abs().max(1e-6);
            let wr = t.transform_rect_bbox(cr);
            self.caret_rect = Some(Rect::new(wr.x0 / scale, wr.y0 / scale, wr.x1 / scale, wr.y1 / scale));
        }
        p.pop_layer();
        // Text origin in window coordinates (logical), for pointer hit tests inside the field.
        let _ = (ox, oy);
    }

    // ------------------------------------------------------------------ hit testing and input

    /// The topmost interactive node under a point, and its ancestors.
    pub fn hit(&self, x: f64, y: f64) -> Vec<u32> {
        let pt = Point::new(x, y);
        for &id in self.paint_order.iter().rev() {
            let Some(n) = self.nodes.get(&id) else { continue };
            if !n.win.contains(pt) || !self.visible_at(id, pt) {
                continue;
            }
            if matches!(n.kind, Kind::Scroll | Kind::VList) && !n.focusable() && n.props.ev & (proto::EV_PRESS | proto::EV_HOVER) == 0 {
                continue;
            }
            return self.chain(id);
        }
        vec![]
    }

    fn visible_at(&self, id: u32, pt: Point) -> bool {
        let mut p = self.nodes.get(&id).map(|n| n.parent).unwrap_or(0);
        while p != 0 {
            let Some(n) = self.nodes.get(&p) else { break };
            let clips = n.st.clip == Some(true) || matches!(n.kind, Kind::Scroll | Kind::VList);
            if clips && !n.win.contains(pt) {
                return false;
            }
            p = n.parent;
        }
        true
    }

    pub fn chain(&self, mut id: u32) -> Vec<u32> {
        let mut v = vec![];
        while id != 0 {
            v.push(id);
            id = self.nodes.get(&id).map(|n| n.parent).unwrap_or(0);
        }
        v
    }

    /// Innermost scroll view under a point that can move in the wheel's direction.
    pub fn scroll_target(&self, x: f64, y: f64, dx: f32, dy: f32) -> Option<u32> {
        let pt = Point::new(x, y);
        let mut best = None;
        for &id in self.paint_order.iter() {
            let Some(n) = self.nodes.get(&id) else { continue };
            if !matches!(n.kind, Kind::Scroll | Kind::VList) || !n.win.contains(pt) || !self.visible_at(id, pt) {
                continue;
            }
            let max = [(n.content[0] - n.local[2]).max(0.0), (n.content[1] - n.local[3]).max(0.0)];
            let can = (dy > 0.0 && n.scroll[1] < max[1]) || (dy < 0.0 && n.scroll[1] > 0.0) || (dx > 0.0 && n.scroll[0] < max[0]) || (dx < 0.0 && n.scroll[0] > 0.0);
            if can {
                best = Some(id);
            }
        }
        best
    }

    pub fn scroll_by(&mut self, id: u32, dx: f32, dy: f32) {
        let Some(n) = self.nodes.get_mut(&id) else { return };
        let max = [(n.content[0] - n.local[2]).max(0.0), (n.content[1] - n.local[3]).max(0.0)];
        let before = n.scroll;
        n.scroll[0] = (n.scroll[0] + dx).clamp(0.0, max[0]);
        n.scroll[1] = (n.scroll[1] + dy).clamp(0.0, max[1]);
        if n.scroll != before {
            let (sv, ev, s) = (n.props.scroll_value.clone(), n.props.ev & proto::EV_SCROLL != 0, n.scroll);
            if let Some(name) = sv {
                self.shared.insert(name, s[1]);
            }
            if ev {
                self.emit(json!({"t": "scroll", "id": id, "x": s[0], "y": s[1]}));
            }
            self.damage_node(id);
            self.check_ranges();
            let _ = SCROLL;
        }
    }

    /// Virtual lists: report the visible row range when it changes.
    pub fn check_ranges(&mut self) {
        let mut ev = vec![];
        for (id, n) in &self.nodes {
            if n.kind != Kind::VList || !n.laid_out {
                continue;
            }
            let est = n.props.estimate.unwrap_or(28.0).max(1.0);
            let count = n.props.count.unwrap_or(0);
            let first = (n.scroll[1] / est).floor().max(0.0) as usize;
            let last = (((n.scroll[1] + n.local[3]) / est).ceil() as usize).min(count);
            if self.ranges.get(id) != Some(&(first, last)) {
                ev.push((*id, first, last));
            }
        }
        for (id, first, last) in ev {
            self.ranges.insert(id, (first, last));
            self.emit(json!({"t": "range", "id": id, "first": first, "last": last}));
        }
    }

    pub fn set_focus(&mut self, id: Option<u32>, visible: bool) {
        if self.focus == id {
            self.focus_visible = visible;
            return;
        }
        if let Some(old) = self.focus.take() {
            self.damage_node(old);
            if let Some(n) = self.nodes.get_mut(&old) {
                if let Some(i) = &mut n.input {
                    i.editor.driver(&mut self.fonts.fcx, &mut self.fonts.lcx).collapse_selection();
                }
                if n.props.ev & proto::EV_FOCUS != 0 {
                    self.out.push(json!({"t": "focus", "id": old, "on": false}));
                }
            }
        }
        self.focus = id;
        self.focus_visible = visible;
        self.caret_rect = None;
        if let Some(id) = id {
            self.damage_node(id);
            if let Some(n) = self.nodes.get(&id)
                && n.props.ev & proto::EV_FOCUS != 0
            {
                self.out.push(json!({"t": "focus", "id": id, "on": true}));
            }
        }
    }

    /// Focus order: document order of focusable nodes.
    pub fn tab(&mut self, back: bool) {
        let mut order = vec![];
        fn walk(d: &Doc, id: u32, out: &mut Vec<u32>) {
            let Some(n) = d.nodes.get(&id) else { return };
            if n.st.hidden == Some(true) || n.exiting {
                return;
            }
            if n.focusable() {
                out.push(id);
            }
            for c in &n.children {
                walk(d, *c, out);
            }
        }
        for r in &self.root {
            walk(self, *r, &mut order);
        }
        if order.is_empty() {
            return;
        }
        let at = self.focus.and_then(|f| order.iter().position(|o| *o == f));
        let next = match (at, back) {
            (Some(i), false) => order[(i + 1) % order.len()],
            (Some(i), true) => order[(i + order.len() - 1) % order.len()],
            (None, false) => order[0],
            (None, true) => order[order.len() - 1],
        };
        self.set_focus(Some(next), true);
        if let Some(i) = self.nodes.get_mut(&next).and_then(|n| n.input.as_mut()) {
            i.editor.driver(&mut self.fonts.fcx, &mut self.fonts.lcx).select_all();
        }
        self.scroll_into_view(next);
    }

    pub fn scroll_into_view(&mut self, id: u32) {
        let r = self.nodes.get(&id).map(|n| n.win);
        let Some(r) = r else { return };
        let mut p = self.nodes.get(&id).map(|n| n.parent).unwrap_or(0);
        while p != 0 {
            let Some(n) = self.nodes.get(&p) else { break };
            if matches!(n.kind, Kind::Scroll | Kind::VList) {
                let v = n.win;
                let dy = if r.y0 < v.y0 { r.y0 - v.y0 } else if r.y1 > v.y1 { r.y1 - v.y1 } else { 0.0 };
                if dy != 0.0 {
                    self.scroll_by(p, 0.0, dy as f32);
                    self.layout_dirty = true;
                }
                return;
            }
            p = n.parent;
        }
    }

    /// The input's text origin in window coordinates (logical).
    pub fn input_origin(&self, id: u32) -> Option<(f64, f64)> {
        let n = self.nodes.get(&id)?;
        let st = &n.st;
        let bw = st.bw.unwrap_or(0.0);
        let pad = [st.pl.unwrap_or(0.0) + bw, st.pt.unwrap_or(0.0) + bw, st.pb.unwrap_or(0.0) + bw];
        let lh = n.inh.line_height();
        let inner_h = n.win.height() as f32 - pad[1] - pad[2];
        let y0 = if n.props.multiline { pad[1] } else { pad[1] + ((inner_h - lh) / 2.0).max(0.0) };
        Some((n.win.x0 + pad[0] as f64, n.win.y0 + y0 as f64))
    }

    /// Text in a node, for accessibility and the inspect tree: its own text or its children's.
    pub fn text_of(&self, id: u32) -> Option<String> {
        let n = self.nodes.get(&id)?;
        match n.kind {
            Kind::Text | Kind::Raw => n.text_for.as_ref().map(|t| t.0.clone()).or_else(|| n.props.text.clone()),
            Kind::Input => n.input.as_ref().map(|i| i.editor.raw_text().to_string()),
            _ => None,
        }
    }

    pub fn input_changed(&mut self, id: u32) {
        let Some(n) = self.nodes.get_mut(&id) else { return };
        let Some(i) = &mut n.input else { return };
        i.seq += 1;
        let v = i.editor.raw_text().to_string();
        let seq = i.seq;
        self.taffy.mark_dirty(n.tn).ok();
        self.layout_dirty = n.props.multiline || n.st.w.is_none();
        self.damage_node(id);
        self.emit(json!({"t": "input", "id": id, "v": v, "seq": seq}));
    }

    pub fn set_hover(&mut self, chain: Vec<u32>) {
        if chain == self.hover {
            return;
        }
        let old: HashSet<u32> = self.hover.iter().copied().collect();
        let new: HashSet<u32> = chain.iter().copied().collect();
        for id in old.symmetric_difference(&new).copied().collect::<Vec<_>>() {
            let Some(n) = self.nodes.get(&id) else { continue };
            let has_hover = n.st.hover.is_some();
            let ev = n.props.ev & proto::EV_HOVER != 0;
            if has_hover {
                self.start_paint_anim(id, new.contains(&id));
                self.damage_node(id);
            }
            if ev {
                self.out.push(json!({"t": "hover", "id": id, "on": new.contains(&id)}));
            }
        }
        self.hover = chain;
    }

    /// A node with a transition whose fill changes on hover: animate the colour.
    fn start_paint_anim(&mut self, id: u32, hovered: bool) {
        let dark = self.env.dark;
        let Some(n) = self.nodes.get_mut(&id) else { return };
        if n.anim.spec.is_none() {
            return;
        }
        let base = n.st.fill.as_ref().map(|c| c.resolve(dark));
        let hov = n.st.hover.as_ref().and_then(|h| h.fill.as_ref()).map(|c| c.resolve(dark));
        let (from, to) = if hovered { (base, hov) } else { (hov, base) };
        let (Some(_), Some(to)) = (from.or(Some(Rgba([0.0; 4]))), to.or(base.map(|b| b.alpha(0.0)))) else { return };
        let cur = n.anim.fill.as_ref().map(|f| [f[0].v, f[1].v, f[2].v, f[3].v]).or(from.map(|f| f.0)).unwrap_or([to.0[0], to.0[1], to.0[2], 0.0]);
        n.anim.fill = Some([0, 1, 2, 3].map(|i| Spring { v: cur[i], vel: 0.0, target: to.0[i] }));
        n.anim.on = true;
        if n.anim.w.v == 0.0 && n.anim.h.v == 0.0 {
            n.anim.x.snap(n.local[0]);
            n.anim.y.snap(n.local[1]);
            n.anim.w.snap(n.local[2]);
            n.anim.h.snap(n.local[3]);
        }
        self.animating = true;
    }
}

fn bucket(w: f32) -> usize {
    [640.0, 768.0, 1024.0, 1280.0, 1536.0].iter().filter(|&&m| w >= m).count()
}

pub fn interp(b: &proto::Bind, v: f32) -> f32 {
    let [i0, i1] = b.i;
    let [o0, o1] = b.o;
    let mut t = if (i1 - i0).abs() < f32::EPSILON { 0.0 } else { (v - i0) / (i1 - i0) };
    if !b.extend {
        t = t.clamp(0.0, 1.0)
    }
    o0 + (o1 - o0) * t
}

/// Sets the start (enter) or target (exit) of a named transition on the animated channels.
fn transition_target(a: &mut Anim, name: &str, w: f32, _h: f32, enter: bool) {
    let set = |s: &mut Spring, v: f32| {
        if enter {
            s.v = v;
            s.vel = 0.0;
        } else {
            s.target = v;
        }
    };
    match name {
        "fade" => set(&mut a.opacity, 0.0),
        "scale" => {
            set(&mut a.scale, 0.85);
            set(&mut a.opacity, 0.0)
        }
        "slide-up" => {
            set(&mut a.dy, 16.0);
            set(&mut a.opacity, 0.0)
        }
        "slide-down" => {
            set(&mut a.dy, -16.0);
            set(&mut a.opacity, 0.0)
        }
        "slide-left" => {
            set(&mut a.dx, 24.0);
            set(&mut a.opacity, 0.0)
        }
        "slide-right" => {
            set(&mut a.dx, -24.0);
            set(&mut a.opacity, 0.0)
        }
        "push" => {
            // In from the trailing edge, out to the leading edge.
            set(&mut a.dx, if enter { w } else { -w });
        }
        "blur" => {
            set(&mut a.blur, 8.0);
            set(&mut a.opacity, 0.0)
        }
        _ => set(&mut a.opacity, 0.0),
    }
}

fn measure(n: &mut Node, fonts: &mut Fonts, known: taffy::Size<Option<f32>>, avail: taffy::Size<AvailableSpace>) -> taffy::Size<f32> {
    let lh = n.inh.line_height();
    match n.kind {
        Kind::Text | Kind::Raw => {
            let wrap = n.st.wrap_text == Some(true) || n.st.lines.is_some();
            let truncate = n.st.truncate == Some(true);
            let full = n.text_full_w;
            let limit = known.width.or(match avail.width {
                AvailableSpace::Definite(w) => Some(w),
                AvailableSpace::MinContent => Some(0.0),
                AvailableSpace::MaxContent => None,
            });
            let Some(layout) = n.text.as_mut() else { return taffy::Size { width: 0.0, height: lh } };
            if wrap {
                layout.break_all_lines(limit.map(|l| l.max(1.0)));
                n.text_w = None;
                let mut h = layout.height();
                if let Some(max) = n.st.lines {
                    h = h.min(max as f32 * lh);
                }
                let w = known.width.unwrap_or(layout.width().min(limit.unwrap_or(f32::MAX)));
                taffy::Size { width: w.ceil(), height: known.height.unwrap_or(h.max(lh)) }
            } else {
                let w = known.width.unwrap_or(if truncate { full.min(limit.unwrap_or(f32::MAX)) } else { full });
                let h = layout.height().max(if full == 0.0 { lh } else { 0.0 });
                taffy::Size { width: w.ceil(), height: known.height.unwrap_or(h) }
            }
        }
        Kind::Input => {
            let Some(i) = n.input.as_mut() else { return taffy::Size::ZERO };
            if n.props.multiline {
                let w = known.width.or(match avail.width {
                    AvailableSpace::Definite(w) => Some(w),
                    _ => None,
                });
                i.editor.set_width(w);
                let h = i.editor.layout(&mut fonts.fcx, &mut fonts.lcx).height().max(lh);
                taffy::Size { width: known.width.unwrap_or(w.unwrap_or(160.0)), height: known.height.unwrap_or(h) }
            } else {
                i.editor.set_width(None);
                let tw = i.editor.layout(&mut fonts.fcx, &mut fonts.lcx).full_width();
                let w = known.width.unwrap_or(match avail.width {
                    AvailableSpace::MinContent => 0.0,
                    _ => tw + 2.0,
                });
                taffy::Size { width: w, height: known.height.unwrap_or(lh) }
            }
        }
        _ => taffy::Size::ZERO,
    }
}
