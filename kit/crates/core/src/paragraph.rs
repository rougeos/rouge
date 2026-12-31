//! A paragraph: a `text` node whose content is more than one string. Its children are runs of
//! the same sentence (`raw` text, `text` nodes styled differently or pressed, nested to any
//! depth) and inline icons; together they wrap and truncate as one text
//! (`docs/proposals/inline-text.md`).
//!
//! [`Paragraph::build`] flattens the nodes into what a backend draws: the whole sentence as one
//! string, its stretches with the text look each one has, its pressable runs as byte ranges, and
//! its icons at byte offsets. Nothing here names a renderer.
//!
//! A run is a stretch of glyphs, not a box: the properties that make a box are dropped from a
//! run, with a warning naming the property and where the element was written
//! ([`refused`]). Alignment, truncation and the rest of the paragraph's own properties are read
//! from the paragraph only.
//!
//! **Arrangements, for localization.** A run may carry a `slot` name. The core may be given, for
//! a paragraph, an [`Arrangement`]: words and named slots in a language's order, each slot
//! holding its own words ([`crate::tree::Tree::set_arrangement`]). The paragraph is then built
//! from the arrangement: its words, in its order, and for each slot the look, handlers, role and
//! id of the run the interface rendered under that name. The words the interface sent are not
//! used, so a change of language needs no render from the interface.

use std::collections::HashSet;
use std::ops::Range;
use std::sync::{Arc, Mutex};

use serde::Deserialize;

use crate::props::Glyph;
use crate::protocol::{Kind, listen};
use crate::role::Role;
use crate::style::{ColorValue, Inherited, Ring, Style};
use crate::tree::Tree;
use crate::NodeId;

/// A piece of an arrangement: words, or a slot that names a run and holds its own pieces.
#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(untagged)]
pub enum Piece {
    Words(String),
    Slot {
        slot: String,
        #[serde(default)]
        pieces: Vec<Piece>,
    },
}

/// A paragraph's content in a language's order ([`Piece`]s).
pub type Arrangement = Vec<Piece>;

/// A stretch of the sentence and the text look it is drawn with.
#[derive(Clone, Debug, PartialEq)]
pub struct Stretch {
    pub range: Range<usize>,
    /// The innermost run it belongs to; `None` for the paragraph's own text.
    pub run: Option<NodeId>,
    /// Its text look: the paragraph's, with each run around it applied in turn.
    pub look: Inherited,
}

/// A pressable run: a link, by default.
#[derive(Clone, Debug, PartialEq)]
pub struct Press {
    pub range: Range<usize>,
    pub node: NodeId,
    /// Its id for tests, agents and assistive technology (`id`, or `n<id>`).
    pub key: String,
    /// Its role (`link` unless the run says otherwise).
    pub role: Role,
    /// Its accessible name, when not its words.
    pub label: Option<String>,
    /// Its text colour while pressed (`active:text-*`).
    pub pressed: Option<ColorValue>,
    /// Its text colour under the pointer (`hover:text-*`).
    pub hovered: Option<ColorValue>,
    /// The ring drawn around each of its lines while it has focus from the keyboard.
    pub ring: Option<Ring>,
    /// The ring drawn always: keyboard focus forced by a preview or a review tool.
    pub forced_ring: Option<Ring>,
    /// Drawn and read as plain words: neither pressed nor focused.
    pub disabled: bool,
}

/// An icon inside the sentence.
#[derive(Clone, Debug, PartialEq)]
pub struct Icon {
    /// Before this byte of the sentence.
    pub at: usize,
    pub node: NodeId,
    pub key: String,
    pub glyph: Option<Arc<Glyph>>,
    pub stroke: Option<f32>,
    pub filled: bool,
    /// The text look of the run it sits in: its size is one em of it, its colour that run's.
    pub look: Inherited,
    /// Its name, read as part of the sentence; none for a decoration.
    pub label: Option<String>,
}

/// The interface font's cap height, in em (Inter: 0.727; kit/design/tokens.md).
pub const CAP_HEIGHT: f32 = 0.727;

impl Icon {
    /// Its box's side in points: one em of the run it sits in.
    pub fn size(&self) -> f32 {
        self.look.text_style().size
    }

    /// How far below its box's top the line's baseline runs, in points, so that the box is
    /// centred on the capitals of its run (as an icon beside a label is in our controls).
    pub fn baseline(&self) -> f32 {
        let s = self.size();
        s / 2.0 + CAP_HEIGHT * s / 2.0
    }
}

/// A paragraph flattened for drawing.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Paragraph {
    /// The whole sentence.
    pub text: String,
    /// Consecutive stretches covering the sentence, in order.
    pub stretches: Vec<Stretch>,
    pub presses: Vec<Press>,
    pub icons: Vec<Icon>,
}

/// The style a node is drawn with now (resolved for the environment and its states), and the
/// focus ring a preview forces on it: what a backend's own style resolution gives.
pub type ResolveFn<'a> = &'a dyn Fn(NodeId) -> (Style, Option<Ring>);

impl Paragraph {
    /// Whether node `id` is a paragraph: a `text` whose children are not one string alone.
    pub fn is_paragraph(tree: &Tree, id: NodeId) -> bool {
        tree.nodes.get(&id).is_some_and(|n| n.kind == Kind::Text && !n.children.is_empty())
    }

    /// Flattens paragraph `id`, whose own text look is `look` (what it inherits, with its own
    /// style applied). `resolve` gives each run's style. Warnings for refused properties are
    /// printed once per element and property.
    pub fn build(tree: &Tree, id: NodeId, look: &Inherited, resolve: ResolveFn) -> Paragraph {
        let mut b = Builder { tree, resolve, p: Paragraph::default(), press: None };
        match tree.arrangements.get(&id) {
            Some(a) => b.pieces(id, a, look, None),
            None => b.children(id, look),
        }
        b.p
    }

    /// The sentence as assistive technology reads it: the words, with each labelled icon's name
    /// in its place.
    pub fn spoken(&self) -> String {
        let mut out = String::new();
        let mut at = 0;
        for i in &self.icons {
            out.push_str(&self.text[at..i.at]);
            at = i.at;
            if let Some(l) = &i.label {
                out.push_str(l)
            }
        }
        out.push_str(&self.text[at..]);
        out
    }
}

struct Builder<'a> {
    tree: &'a Tree,
    resolve: ResolveFn<'a>,
    p: Paragraph,
    /// The pressable run being built, if any (a run inside it is part of it).
    press: Option<usize>,
}

impl Builder<'_> {
    fn words(&mut self, s: &str, look: &Inherited, run: Option<NodeId>) {
        if s.is_empty() {
            return;
        }
        let start = self.p.text.len();
        self.p.text.push_str(s);
        let end = self.p.text.len();
        match self.p.stretches.last_mut() {
            Some(last) if last.run == run && last.look == *look && last.range.end == start => last.range.end = end,
            _ => self.p.stretches.push(Stretch { range: start..end, run, look: look.clone() }),
        }
    }

    fn children(&mut self, id: NodeId, look: &Inherited) {
        let Some(n) = self.tree.nodes.get(&id) else { return };
        for &c in &n.children {
            self.node(c, look, None)
        }
    }

    /// Node `c` inside the sentence. `content`: the pieces that replace its words (an
    /// arrangement's slot).
    fn node(&mut self, c: NodeId, look: &Inherited, content: Option<&[Piece]>) {
        let Some(n) = self.tree.nodes.get(&c) else { return };
        match n.kind {
            // The paragraph's own words (a run's are taken in `node_in`).
            Kind::Raw => {
                if content.is_none()
                    && let Some(t) = &n.props.text
                {
                    self.words(t, look, None)
                }
            }
            Kind::Text => {
                let (st, forced) = (self.resolve)(c);
                warn_refused(self.tree, c, &st);
                let inner = look.with(&run_style(&st));
                let start = self.p.text.len();
                let opens = self.press.is_none() && n.props.listens(listen::PRESS);
                if opens {
                    self.press = Some(self.p.presses.len());
                    self.p.presses.push(Press {
                        range: start..start,
                        node: c,
                        key: n.key.clone(),
                        role: n.props.role.unwrap_or(Role::Link),
                        label: n.props.label.clone(),
                        pressed: st.press.as_ref().and_then(|s| s.color),
                        hovered: st.hover.as_ref().and_then(|s| s.color),
                        ring: st.focus_visible.as_ref().and_then(|f| f.ring).or_else(|| st.focus.as_ref().and_then(|f| f.ring)),
                        forced_ring: forced,
                        disabled: n.props.disabled,
                    });
                }
                match content {
                    Some(pieces) => self.pieces(c, pieces, &inner, Some(c)),
                    None => {
                        if n.children.is_empty() {
                            if let Some(t) = &n.props.text {
                                self.words(t, &inner, Some(c))
                            }
                        } else {
                            for &cc in &n.children {
                                self.node_in(cc, &inner, c)
                            }
                        }
                    }
                }
                if opens {
                    let i = self.press.take().expect("opened above");
                    self.p.presses[i].range.end = self.p.text.len();
                }
            }
            Kind::Icon => {
                let at = self.p.text.len();
                self.p.icons.push(Icon {
                    at,
                    node: c,
                    key: n.key.clone(),
                    glyph: n.props.glyph.clone(),
                    stroke: n.props.stroke,
                    filled: n.props.filled,
                    look: look.clone(),
                    label: n.props.label.clone().filter(|_| n.props.role != Some(Role::None)),
                });
            }
            other => warn_once(c, "kind", || {
                format!("kit: a {} cannot sit inside a text and is not drawn{}", other.name(), source(self.tree, c))
            }),
        }
    }

    /// A child of run `run`.
    fn node_in(&mut self, c: NodeId, look: &Inherited, run: NodeId) {
        if self.tree.nodes.get(&c).is_some_and(|n| n.kind == Kind::Raw) {
            if let Some(t) = self.tree.nodes.get(&c).and_then(|n| n.props.text.clone()) {
                self.words(&t, look, Some(run))
            }
        } else {
            self.node(c, look, None)
        }
    }

    /// An arrangement's pieces inside `scope` (the paragraph, or the run a slot names), drawn
    /// with `look` as part of `run`.
    fn pieces(&mut self, scope: NodeId, pieces: &[Piece], look: &Inherited, run: Option<NodeId>) {
        for piece in pieces {
            match piece {
                Piece::Words(w) => self.words(w, look, run),
                Piece::Slot { slot, pieces } => match find_slot(self.tree, scope, slot) {
                    Some(c) => self.node(c, look, Some(pieces)),
                    // A slot the interface did not render: its words are drawn plainly, in the
                    // look around them, and the slot is reported once.
                    None => {
                        warn_once(scope, slot, || format!("kit: an arrangement names a slot {slot:?} that the text has no run for; its words are drawn plainly{}", source(self.tree, scope)));
                        self.pieces(scope, pieces, look, run)
                    }
                },
            }
        }
    }
}

/// The run named `slot` among the descendants of `scope`, inside runs but not inside another
/// named run (a slot's own slots are found from it).
fn find_slot(tree: &Tree, scope: NodeId, slot: &str) -> Option<NodeId> {
    let n = tree.nodes.get(&scope)?;
    for &c in &n.children {
        let Some(cn) = tree.nodes.get(&c) else { continue };
        if cn.props.slot.as_deref() == Some(slot) {
            return Some(c);
        }
        if cn.kind == Kind::Text
            && cn.props.slot.is_none()
            && let Some(f) = find_slot(tree, c, slot)
        {
            return Some(f);
        }
    }
    None
}

/// The text part of a run's style: what a run may carry.
fn run_style(st: &Style) -> Style {
    Style {
        size: st.size,
        weight: st.weight,
        tracking: st.tracking,
        color: st.color,
        italic: st.italic,
        mono: st.mono,
        face: st.face.clone(),
        liga: st.liga,
        tabular: st.tabular,
        ul: st.ul,
        ..Style::default()
    }
}

/// The properties set on `st` that a run cannot carry, by their class family's name: those of a
/// box, and those of the paragraph as a whole.
pub fn refused(st: &Style) -> Vec<&'static str> {
    let mut out = Vec::new();
    let mut f = |on: bool, name: &'static str| {
        if on {
            out.push(name)
        }
    };
    f(st.w.is_some() || st.h.is_some() || st.min_w.is_some() || st.max_w.is_some() || st.min_h.is_some() || st.max_h.is_some() || st.aspect.is_some(), "a size");
    f(st.grow.is_some() || st.shrink.is_some() || st.basis_auto.is_some() || st.self_.is_some() || st.dir.is_some() || st.items.is_some() || st.justify.is_some() || st.wrap.is_some() || st.gap.is_some(), "flex layout");
    f(st.pt.is_some() || st.pr.is_some() || st.pb.is_some() || st.pl.is_some(), "padding");
    f(st.mt.is_some() || st.mr.is_some() || st.mb.is_some() || st.ml.is_some(), "margins");
    f(st.abs.is_some(), "a position");
    f(st.fill.is_some() || st.grad.is_some(), "a background");
    f(st.bw.is_some() || st.bws.is_some() || st.bc.is_some() || st.radius.is_some() || st.corners.is_some() || st.curve.is_some(), "a border or corners");
    f(st.shadow.is_some() || st.ring.is_some(), "a shadow or a ring at rest");
    f(st.opacity.is_some() || st.blur.is_some() || st.bblur.is_some(), "opacity or blur");
    f(st.rot.is_some() || st.scale.is_some() || st.off.is_some(), "a transform");
    f(st.clip.is_some(), "clipping");
    f(st.motion.is_some() || st.enter.is_some() || st.enter_delay.is_some() || st.exit.is_some() || st.exit_delay.is_some() || st.child_exit.is_some() || st.blur_fade.is_some() || st.blur_trail.is_some() || st.loop_.is_some() || st.presence.is_some(), "motion");
    f(st.lh.is_some() || st.lhr.is_some(), "a line height (the paragraph's)");
    f(st.align.is_some(), "an alignment (the paragraph's)");
    f(st.truncate.is_some() || st.truncate_fade.is_some() || st.lines.is_some() || st.wrap_text.is_some() || st.wrap_style.is_some(), "truncation or wrapping (the paragraph's)");
    f(st.select.is_some(), "selection (the paragraph's)");
    f(st.cursor.is_some(), "a pointer shape (the paragraph's)");
    out
}

fn warn_refused(tree: &Tree, id: NodeId, st: &Style) {
    for what in refused(st) {
        warn_once(id, what, || format!("kit: a run inside a text ignores {what}{}", source(tree, id)));
    }
}

static WARNED: Mutex<Option<HashSet<(NodeId, String)>>> = Mutex::new(None);

/// Prints a warning once per element and subject, on the app's standard error (where the
/// suites' logs and a developer's terminal show it).
fn warn_once(id: NodeId, what: &str, message: impl FnOnce() -> String) {
    let mut w = WARNED.lock().unwrap_or_else(|e| e.into_inner());
    if w.get_or_insert_with(HashSet::new).insert((id, what.to_string())) {
        eprintln!("{}", message());
    }
}

/// ` (file:line)` where the element was written, in development builds; empty otherwise.
fn source(tree: &Tree, id: NodeId) -> String {
    let Some(n) = tree.nodes.get(&id) else { return String::new() };
    let at = n.raw.get("src").and_then(|s| s.get("use").filter(|u| !u.is_null()).or_else(|| s.get("at")));
    match at.and_then(|a| a.as_array()) {
        Some(a) => {
            let file = a.first().and_then(|f| f.as_str()).unwrap_or("?");
            let file = file.rsplit('/').next().unwrap_or(file);
            let line = a.get(1).and_then(|l| l.as_u64()).unwrap_or(0);
            format!(" ({file}:{line}, {})", n.key)
        }
        None => format!(" ({})", n.key),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::protocol::Op;
    use serde_json::{Map, Value, json};

    fn props(v: Value) -> Map<String, Value> {
        v.as_object().cloned().unwrap_or_default()
    }

    struct T(Tree);

    impl T {
        fn new() -> T {
            T(Tree::default())
        }
        fn c(&mut self, id: NodeId, kind: Kind, v: Value) -> &mut Self {
            self.0.apply(Op::Create { id, kind, props: props(v), classes: None }).unwrap();
            self
        }
        fn a(&mut self, parent: NodeId, child: NodeId) -> &mut Self {
            self.0.apply(Op::Insert { parent, child, before: 0 }).unwrap();
            self
        }
        fn build(&self, id: NodeId) -> Paragraph {
            let resolve = |n: NodeId| {
                let st = self.0.nodes[&n].props.tw.as_deref().cloned().unwrap_or_default();
                (st, None)
            };
            let look = Inherited::default().with(&self.0.nodes[&id].props.tw.clone().unwrap_or_default());
            Paragraph::build(&self.0, id, &look, &resolve)
        }
    }

    /// `<Hint>Press <Key>Return</Key> to save, or <Link onPress>read the help</Link>.</Hint>`
    fn sentence() -> T {
        let mut t = T::new();
        t.c(1, Kind::Text, json!({"tw": {"size": 12.0}}))
            .c(2, Kind::Raw, json!({"text": "Press "}))
            .c(3, Kind::Text, json!({"tw": {"weight": 600.0}, "text": "Return", "slot": "key"}))
            .c(4, Kind::Raw, json!({"text": " to save, or "}))
            .c(5, Kind::Text, json!({"tw": {"ul": true, "press": {"color": "#808080"}}, "ev": 1, "id": "help", "slot": "link"}))
            .c(6, Kind::Raw, json!({"text": "read the help"}))
            .c(7, Kind::Raw, json!({"text": "."}));
        t.a(5, 6);
        for c in [2, 3, 4, 5, 7] {
            t.a(1, c);
        }
        t.a(0, 1);
        t
    }

    fn look_of<'a>(p: &'a Paragraph, s: &str) -> &'a Inherited {
        let at = p.text.find(s).unwrap();
        &p.stretches.iter().find(|x| x.range.contains(&at)).unwrap().look
    }

    #[test]
    fn a_sentence_with_runs_is_one_text_with_stretches() {
        let p = sentence().build(1);
        assert_eq!(p.text, "Press Return to save, or read the help.");
        assert_eq!(look_of(&p, "Press").weight, None);
        assert_eq!(look_of(&p, "Return").weight, Some(600.0));
        // Inherited from the paragraph.
        assert_eq!(look_of(&p, "Return").size, Some(12.0));
        assert_eq!(look_of(&p, "read").ul, Some(true));
        assert_eq!(look_of(&p, ".").ul, None);
        // Stretches are consecutive and cover the sentence.
        let mut at = 0;
        for s in &p.stretches {
            assert_eq!(s.range.start, at);
            at = s.range.end;
        }
        assert_eq!(at, p.text.len());
    }

    #[test]
    fn a_run_with_a_press_handler_is_a_link_over_its_words() {
        let p = sentence().build(1);
        assert_eq!(p.presses.len(), 1);
        let l = &p.presses[0];
        assert_eq!(&p.text[l.range.clone()], "read the help");
        assert_eq!((l.key.as_str(), l.role), ("help", Role::Link));
        assert!(l.pressed.is_some());
    }

    #[test]
    fn nested_runs_take_the_innermost_look_and_one_link() {
        let mut t = T::new();
        t.c(1, Kind::Text, json!({}))
            .c(2, Kind::Text, json!({"tw": {"italic": true}, "ev": 1}))
            .c(3, Kind::Raw, json!({"text": "a "}))
            .c(4, Kind::Text, json!({"tw": {"weight": 700.0}, "text": "b", "ev": 1}));
        t.a(2, 3).a(2, 4).a(1, 2).a(0, 1);
        let p = t.build(1);
        assert_eq!(p.text, "a b");
        assert_eq!(look_of(&p, "b").italic, Some(true));
        assert_eq!(look_of(&p, "b").weight, Some(700.0));
        assert_eq!(p.presses.len(), 1, "the outer run is the link, the inner one part of it");
        assert_eq!(p.presses[0].range, 0..3);
    }

    #[test]
    fn an_icon_sits_at_its_place_in_the_run_around_it() {
        let mut t = T::new();
        t.c(1, Kind::Text, json!({}))
            .c(2, Kind::Raw, json!({"text": "Tap "}))
            .c(3, Kind::Text, json!({"tw": {"color": "#ff0000"}}))
            .c(4, Kind::Icon, json!({"glyph": {"o": "M0 0"}, "label": "Share", "role": "image"}))
            .c(5, Kind::Raw, json!({"text": " to share."}));
        t.a(3, 4).a(1, 2).a(1, 3).a(1, 5).a(0, 1);
        let p = t.build(1);
        assert_eq!(p.text, "Tap  to share.");
        assert_eq!(p.icons.len(), 1);
        assert_eq!(p.icons[0].at, 4);
        assert!(p.icons[0].look.color.is_some(), "its colour is its run's");
        assert_eq!(p.spoken(), "Tap Share to share.");
    }

    #[test]
    fn a_decorative_icon_is_not_read() {
        let mut t = T::new();
        t.c(1, Kind::Text, json!({})).c(2, Kind::Raw, json!({"text": "a"})).c(3, Kind::Icon, json!({"role": "none"}));
        t.a(1, 2).a(1, 3).a(0, 1);
        assert_eq!(t.build(1).spoken(), "a");
    }

    #[test]
    fn a_runs_box_properties_are_dropped() {
        let st: Style = serde_json::from_value(json!({"pl": 4.0, "fill": "#000000", "weight": 600.0, "truncate": true})).unwrap();
        assert_eq!(refused(&st), vec!["padding", "a background", "truncation or wrapping (the paragraph's)"]);
        assert_eq!(run_style(&st).weight, Some(600.0));
        assert_eq!(run_style(&st).pl, None);
        let mut t = T::new();
        t.c(1, Kind::Text, json!({})).c(2, Kind::Text, json!({"tw": {"pl": 4.0, "fill": "#000000", "weight": 600.0}, "text": "x"}));
        t.a(1, 2).a(0, 1);
        let p = t.build(1);
        assert_eq!(p.stretches[0].look.weight, Some(600.0));
    }

    #[test]
    fn a_view_inside_a_text_is_not_drawn() {
        let mut t = T::new();
        t.c(1, Kind::Text, json!({})).c(2, Kind::Raw, json!({"text": "a"})).c(3, Kind::View, json!({}));
        t.a(1, 2).a(1, 3).a(0, 1);
        assert_eq!(t.build(1).text, "a");
    }

    fn arrange(t: &mut T, a: Value) {
        let a: Arrangement = serde_json::from_value(a).unwrap();
        t.0.set_arrangement(1, Some(a));
    }

    #[test]
    fn an_arrangement_gives_the_words_and_keeps_each_slots_look_and_handlers() {
        let mut t = sentence();
        let before = t.0.nodes[&1].ver;
        arrange(&mut t, json!(["Appuyez sur ", {"slot": "key", "pieces": ["Entrée"]}, " pour enregistrer, ou ", {"slot": "link", "pieces": ["lisez l'aide"]}, "."]));
        assert!(t.0.nodes[&1].ver > before, "the paragraph is marked changed");
        let p = t.build(1);
        assert_eq!(p.text, "Appuyez sur Entrée pour enregistrer, ou lisez l'aide.");
        assert_eq!(look_of(&p, "Entrée").weight, Some(600.0));
        assert_eq!(&p.text[p.presses[0].range.clone()], "lisez l'aide");
        assert_eq!(p.presses[0].key, "help");
    }

    #[test]
    fn an_arrangement_may_reorder_two_slots() {
        let mut t = sentence();
        arrange(&mut t, json!([{"slot": "link", "pieces": ["Help"]}, ": ", {"slot": "key", "pieces": ["Enter"]}]));
        let p = t.build(1);
        assert_eq!(p.text, "Help: Enter");
        assert_eq!(&p.text[p.presses[0].range.clone()], "Help");
        assert_eq!(look_of(&p, "Enter").weight, Some(600.0));
        assert_eq!(look_of(&p, "Help").weight, None);
        assert_eq!(look_of(&p, "Help").ul, Some(true));
    }

    #[test]
    fn an_arrangement_may_leave_a_slot_out() {
        let mut t = sentence();
        arrange(&mut t, json!(["Enregistrez, ou ", {"slot": "link", "pieces": ["lisez l'aide"]}, "."]));
        let p = t.build(1);
        assert_eq!(p.text, "Enregistrez, ou lisez l'aide.");
        assert!(p.stretches.iter().all(|s| s.run != Some(3)), "the key run is not drawn");
        assert_eq!(p.presses.len(), 1);
    }

    #[test]
    fn a_slot_with_no_run_draws_its_words_plainly() {
        let mut t = sentence();
        arrange(&mut t, json!(["See ", {"slot": "missing", "pieces": ["this"]}, " and ", {"slot": "link", "pieces": ["help"]}]));
        let p = t.build(1);
        assert_eq!(p.text, "See this and help");
        assert_eq!(look_of(&p, "this").weight, None);
        assert_eq!(p.presses.len(), 1);
    }

    #[test]
    fn removing_the_arrangement_brings_back_the_interfaces_words() {
        let mut t = sentence();
        arrange(&mut t, json!(["x"]));
        t.0.set_arrangement(1, None);
        assert_eq!(t.build(1).text, "Press Return to save, or read the help.");
    }
}
