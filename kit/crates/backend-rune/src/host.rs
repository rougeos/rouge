//! The Rune app state, and how a batch is applied to it. The program has one tree (the core's), in
//! [`Program`]; each surface or window that draws a root of it has a state of its own ([`Host`]),
//! with what belongs to that root: the text editors, the activation, its last environment.

use std::cell::{Cell, Ref, RefCell, RefMut};
use std::collections::{HashMap, HashSet};
use std::rc::Rc;
use std::time::Instant;

use kit_core::props::ScrollOffset;
use kit_core::protocol::{Batch, Event, Kind, Op};
use kit_core::style::Env;
use kit_core::{NodeId, ROOT};
use kit_core::tree::{Effect, Tree};
use rune::{Spring, TextEdit, Tx};

use crate::live::shared;
use crate::{STATS, emit, now_ms};

/// What the program has once, however many surfaces or windows draw it: the tree, and what a test
/// or a review tool sets for all of it. Every state that reads it is on the drawing thread, so it
/// needs no lock; it is borrowed for as long as it is read, never while the app is told something.
#[derive(Default)]
pub struct Program {
    tree: RefCell<Tree>,
    /// States and styles a review tool forces on elements (kit_core::overrides).
    overrides: RefCell<kit_core::overrides::Overrides>,
    /// Test stand-in for the desktop's colour-scheme signal (request `appearance`).
    pub dark_override: Cell<Option<bool>>,
    /// Test stand-in for the system's reduced-motion setting (inspect `reduced_motion`).
    pub reduced_motion_override: Cell<Option<bool>>,
}

/// What applying a batch's operations came to.
struct Applied {
    /// What is drawn may have changed.
    changed: bool,
    /// The last node of the tree went with it.
    emptied: bool,
    /// What the backend does for it, in order.
    effects: Vec<Effect>,
}

impl Program {
    pub fn tree(&self) -> Ref<'_, Tree> {
        self.tree.borrow()
    }

    /// Applies a batch's operations to the tree, once, whichever roots they touch.
    fn apply(&self, ops: Vec<Op>) -> Applied {
        let mut tree = self.tree.borrow_mut();
        let had_nodes = !tree.nodes.is_empty();
        let mut changed = false;
        let mut problems = Vec::new();
        for op in ops {
            match tree.apply(op) {
                Ok(c) => changed |= c,
                Err(message) => problems.push(message),
            }
        }
        let emptied = had_nodes && tree.nodes.is_empty();
        let (warnings, effects) = (tree.take_warnings(), tree.take_effects());
        drop(tree);
        for message in problems {
            emit(Event::Error { message });
        }
        for message in warnings {
            eprintln!("kit: {message}");
        }
        Applied { changed, emptied, effects }
    }
}

#[derive(Default)]
pub struct Host {
    pub program: Rc<Program>,
    /// The root of the tree this state draws: a shell surface's node, a window's, or [`ROOT`] for
    /// the one window of an app that has no node for it (kit_core's `Tree::drawn_in`).
    pub root: NodeId,
    /// Rune's editor for each text input: the text, caret, selection and composition.
    pub editors: HashMap<NodeId, TextEdit>,
    /// The inputs whose initial selection (`initial_selection`, T639) is not spent: set on the
    /// editor when it is made, and again when the app replaces the text, until the input first
    /// takes the focus (view.rs).
    pub initial_selections: HashSet<NodeId>,
    /// Each input's anchor, focus and edit count when its caret was last looked at (caret.rs).
    pub(crate) carets: RefCell<HashMap<NodeId, (usize, usize, u64)>>,
    /// Texts the app inserts at an input's caret and that are not in it yet (`insert_waiting`).
    pub(crate) waiting_inserts: Vec<(NodeId, String)>,
    pub(crate) built: Cell<u64>,
    /// The window is not the active one, for `inactive:` (activation.rs).
    pub window_inactive: bool,
    /// The display server's own word on whether the window is the active one, once it has given
    /// it (Wayland windows); None where it never does, and the look follows the keyboard.
    pub window_activated: Option<bool>,
    /// The window was active or had the keyboard since it was last left: only then does leaving
    /// it close the open overlays (`overlay::window_left`), never in a window that starts behind.
    pub window_in_use: bool,
    /// The environment of the last view run, for the review requests.
    pub env: Cell<Option<Env>>,
}

impl Host {
    /// The program's tree, to read. Not kept across a call that may change it, or tell the app.
    pub fn tree(&self) -> Ref<'_, Tree> {
        self.program.tree()
    }

    pub fn tree_mut(&self) -> RefMut<'_, Tree> {
        self.program.tree.borrow_mut()
    }

    pub fn overrides(&self) -> Ref<'_, kit_core::overrides::Overrides> {
        self.program.overrides.borrow()
    }

    pub fn overrides_mut(&self) -> RefMut<'_, kit_core::overrides::Overrides> {
        self.program.overrides.borrow_mut()
    }

    /// What this state keeps of its root, moved to a state that draws `root`. This one is left
    /// with nothing of its own; both read the program's one tree.
    pub fn hand_over(&mut self, root: NodeId) -> Host {
        let left = Host { program: self.program.clone(), ..Host::default() };
        Host { root, ..std::mem::replace(self, left) }
    }

    /// The root to draw while a program shows one: its first shell surface, or its first window's
    /// node.
    fn first_root(&self) -> NodeId {
        let tree = self.tree();
        let root = if crate::shell::active() {
            tree.shell_surfaces().first().map(|(id, _)| *id)
        } else {
            tree.roots().find(|(_, n)| n.kind == Kind::Window).map(|(id, _)| id)
        };
        root.unwrap_or(ROOT)
    }

    /// Puts the texts the app inserts at their inputs' carets, in order: each as a paste, one undo
    /// step over the selection, told to the app as typing is (its caret after it, when the view
    /// has run: caret.rs). True when one was put.
    ///
    /// An input where an input method is composing keeps its text waiting: a paste would throw
    /// away what the person is composing, and the input method would go on with its own copy.
    /// Tried again once a frame has drawn the composition's end (`caret::drawn`).
    pub(crate) fn insert_waiting(&mut self) -> bool {
        let mut is_changed = false;
        for (id, text) in std::mem::take(&mut self.waiting_inserts) {
            // It may have become disabled or secure while the text waited.
            if !self.tree().takes_insert(id) {
                continue;
            }
            let is_one_line = self.tree().nodes.get(&id).is_some_and(|n| !n.props.multiline);
            let Some(e) = self.editors.get_mut(&id) else { continue };
            if e.is_composing() {
                self.waiting_inserts.push((id, text));
                continue;
            }
            if is_one_line {
                e.paste(&text.split(['\r', '\n']).filter(|l| !l.is_empty()).collect::<Vec<_>>().join(" "));
            } else {
                e.paste(&text);
            }
            is_changed = true;
            let v = e.text.clone();
            let seq = self.tree_mut().input_edited(id, &v);
            if let Some(seq) = seq {
                emit(Event::Input { id, v, seq })
            }
        }
        is_changed
    }

    /// An input's initial selection set on its editor, while it is not spent (T639): the range
    /// the app gave, as a byte range of the text the editor holds now (kit_core's
    /// `InitialSelection::byte_range`: clamped, whole graphemes).
    fn select_initially(&mut self, id: NodeId) {
        if !self.initial_selections.contains(&id) {
            return;
        }
        let Some(sel) = self.tree().nodes.get(&id).and_then(|n| n.props.initial_selection) else { return };
        if let Some(e) = self.editors.get_mut(&id) {
            let (start, end) = sel.byte_range(&e.text);
            e.set_selection(start, end);
        }
    }

    /// The backend's tables kept by node id let go of the nodes an op deleted: a template list's
    /// scratch tree and row actions, a list's scroll state and range, a scroll view's offset, a
    /// node's bindings. Without it, each window of a kept app left about 1.9 MB behind for its two
    /// template lists (Files: 1,000 entries; T541). Exactly those ids: the work is the deleted
    /// nodes', not the tables' size.
    fn forget_deleted(&self, gone: &[NodeId]) {
        let t0 = Instant::now();
        crate::template::forget_deleted(gone);
        crate::rows::forget_deleted(gone);
        crate::draggable::forget_deleted(gone);
        let mut sh = shared();
        for id in gone {
            sh.scrolls.remove(id);
            sh.at_end.remove(id);
            sh.ranges.remove(id);
            sh.rects.remove(id);
            sh.offsets.remove(id);
            sh.sizes.remove(id);
            if !sh.targets.is_empty() {
                for t in kit_core::props::BindTarget::ALL {
                    sh.targets.remove(&(*id, t));
                }
            }
        }
        drop(sh);
        let us = t0.elapsed().as_secs_f64() * 1e6;
        let mut s = STATS.lock().unwrap();
        s.forgets += 1;
        s.forgot_nodes += gone.len() as u64;
        s.forget_us += us;
        s.max_forget_us = s.max_forget_us.max(us);
    }

    pub fn apply_batch(&mut self, b: Batch, tx: &mut Tx) -> bool {
        let t0 = Instant::now();
        let n = b.ops.len() as u64;
        let Applied { mut changed, emptied, effects } = self.program.apply(b.ops);
        if emptied && !crate::closing::WINDOW_OPEN.load(std::sync::atomic::Ordering::Relaxed) {
            crate::closing::tree_emptied();
        }
        self.root = self.first_root();
        self.carry_out(effects, tx);
        // Rune animates a commit only when input in the window caused it, or when asked; a
        // batch from the interface is neither, so it says. What then moves is each element's
        // own choice (motion.rs). Unmarked batches stay instant, as Rune treats them.
        if b.animate {
            tx.animated();
        }
        let has_content = !self.tree().nodes.is_empty();
        // A cold start's first content, and the frame that shows it (KIT_TRACE_LAUNCH).
        crate::launches::first_content(tx, has_content);
        if let Some(c) = b.controls {
            crate::window::set_controls(c);
            crate::shape::controls_said(c, tx);
        }
        if let Some(size) = b.min_size {
            changed |= crate::min_size::give(size, self.env.get().map(|e| (e.width, e.height)), tx);
        }
        // The window's first present waits for content (first_content.rs, T590).
        let stays_held = crate::first_content::applied(has_content, b.loading, b.first_size, b.content_size, b.tells_late_size);
        if stays_held && (changed || b.first_size.is_some() || b.content_size.is_some()) {
            self.lay_out_held();
        }
        if b.notify {
            let seq = b.seq;
            // A shell app's tree has no window to present it until a surface shows it: then the
            // surface's first frame answers (shell.rs).
            if !crate::shell::defer_presented(seq) {
                tx.after_presented(move |_h: &mut Host, _o, _tx: &mut Tx| emit(Event::Presented { seq, ms: now_ms() }));
            }
        }
        let us = t0.elapsed().as_secs_f64() * 1e6;
        let mut s = STATS.lock().unwrap();
        s.batches += 1;
        s.ops += n;
        s.apply_us += us;
        s.last_apply_us = us;
        s.last_ops = n;
        changed
    }

    /// The window has content and stays held, loading: it is laid out now if the app follows the
    /// size of something in it (view_size.rs).
    pub(crate) fn lay_out_held(&self) {
        if self.tree().nodes.values().any(|n| n.props.follows_size) {
            crate::first_content::lay_out_held();
        }
    }

    /// Does what a batch asked of the backend, in the root that holds the elements: the focus, the
    /// scrolling and the editors are each root's own.
    fn carry_out(&mut self, effects: Vec<Effect>, tx: &mut Tx) {
        // A field that asks for the focus (`autoFocus`) takes it as it appears, as a web page's
        // does, when nothing in the window has the focus and the app moves none in this batch
        // (the first such field the batch creates), unless it is inside an element that ignores
        // focus at start (a preview, `ignoresAutoFocus`). The renderer's own `autofocus` acts
        // only when a modal opens; a window's first field would otherwise wait for a click (T353).
        // A focusable element that asks (a list, the panel a window starts in) follows the same
        // rule (T094).
        let mut asks_focus: Option<NodeId> = None;
        let mut moves_focus = false;
        for fx in effects {
            match &fx {
                Effect::InputCreated(id) | Effect::AutoFocusCreated(id)
                    if asks_focus.is_none() && self.tree().nodes.get(id).is_some_and(|n| n.props.autofocus) && !self.ignores_autofocus(*id) =>
                {
                    asks_focus = Some(*id)
                }
                Effect::Focus(_) | Effect::Blur => moves_focus = true,
                Effect::FocusFirst(id, _) => moves_focus |= self.first_focusable(*id).is_some(),
                _ => {}
            }
            self.effect(fx, tx);
        }
        if !moves_focus && tx.focused().is_none() && let Some(key) = asks_focus.and_then(|id| self.key(id)) {
            // Once the field is shown: a window that is not drawing yet, or a field that comes
            // in with its motion, takes it when it does.
            tx.focus_when_shown(key, false);
        }
    }

    /// A node's key, while it is in the tree.
    fn key(&self, id: NodeId) -> Option<String> {
        self.tree().nodes.get(&id).map(|n| n.key.clone())
    }

    /// Whether a node is inside an element that ignores focus at start (`ignores_autofocus`), or
    /// is one.
    fn ignores_autofocus(&self, id: NodeId) -> bool {
        let tree = self.tree();
        let mut at = id;
        while let Some(n) = tree.nodes.get(&at) {
            if n.props.ignores_autofocus {
                return true;
            }
            if at == ROOT || n.parent == at {
                return false;
            }
            at = n.parent;
        }
        false
    }

    /// The key of what scrolls in a node: a multi-line input's text scrolls in the box it is drawn
    /// in (multiline.rs).
    fn scroller(&self, key: String, id: NodeId) -> String {
        match self.tree().nodes.get(&id) {
            Some(n) if n.kind == Kind::Input && n.props.multiline => crate::multiline::box_key(&key),
            _ => key,
        }
    }

    /// The first element in a node that can take the focus, in the styles of the last view run.
    fn first_focusable(&self, id: NodeId) -> Option<NodeId> {
        let env = self.env.get();
        let (tree, overrides) = (self.tree(), self.overrides());
        tree.first_focusable(id, &|id| env.is_some_and(|env| overrides.effective_style(&tree, id, &env).0.hidden == Some(true)))
    }

    /// How far below its start a scrolling element's own fade can reach (`scroll-fade-*`), in the
    /// styles of the last view run; before the first one, in a neutral environment. 0 for no fade.
    fn start_fade(&self, id: NodeId) -> f32 {
        let env = self.env.get().unwrap_or(Env { dark: false, inactive: false, translucent: false, material_filled: false, width: 0.0, height: 0.0 });
        let style = self.overrides().effective_style(&self.tree(), id, &env).0;
        kit_core::scroll_fade::ScrollFade::of(&style).map_or(0.0, |f| f.start.clearance())
    }

    /// Whether a scroll area scrolls sideways only.
    fn is_sideways(&self, id: NodeId) -> bool {
        self.tree().nodes.get(&id).is_some_and(|n| n.kind == Kind::Scroll && n.props.horizontal && !n.props.vertical)
    }

    fn effect(&mut self, fx: Effect, tx: &mut Tx) {
        match fx {
            // Focus the app moves (a list a click selected in, a field a dialog opens on) shows
            // its ring only when the keyboard was the last input, as focus a key moved does: a
            // dialog opened by a click shows none, one opened by Return or Space does (the
            // owner, 2026-12-16: rings come from the keyboard only).
            Effect::Focus(key) => {
                let ring = tx.focus_visible();
                tx.focus(key, ring)
            }
            Effect::Blur => tx.blur(),
            Effect::InsertText(id, text) => {
                self.waiting_inserts.push((id, text));
                self.insert_waiting();
            }
            // A scroll asked for by the app jumps, as it did before batches could be animated
            // (`tx.scroll_to` glides in an animated commit).
            Effect::ScrollTo(key, id, x, y) => tx.scroll_to_with(self.scroller(key, id), x, y, Spring::NONE),
            // A list that follows its end and was there stays there, at once (no glide).
            Effect::Follow(key, id) => {
                if shared().at_end.get(&id).copied().unwrap_or(true) {
                    tx.scroll_to_bottom_instant(key);
                }
            }
            // A place shown at once, in the frame that draws this batch (a list built already
            // scrolled, or moved with its new rows): a row by its virtual slot's key, centred
            // unless it is already in view.
            Effect::Show(key, id, place) => match place {
                // Its first and last edge along the way it scrolls: up and down, unless it
                // scrolls sideways only (an end past the content is held to it).
                kit_core::props::ScrollPlace::Start if self.is_sideways(id) => tx.scroll_to_x(key, 0.0),
                kit_core::props::ScrollPlace::End if self.is_sideways(id) => tx.scroll_to_x(key, f32::MAX),
                kit_core::props::ScrollPlace::Start => tx.scroll_to_y(self.scroller(key, id), 0.0),
                kit_core::props::ScrollPlace::End => tx.scroll_to_bottom_instant(self.scroller(key, id)),
                kit_core::props::ScrollPlace::Offset(ScrollOffset::Along(x)) if self.is_sideways(id) => tx.scroll_to_x(key, x),
                kit_core::props::ScrollPlace::Offset(ScrollOffset::Along(y)) => tx.scroll_to_y(self.scroller(key, id), y),
                // By the call that leaves out a way the area does not scroll: `scroll_to_x` and
                // `scroll_to_y` move the nearest area around it that does.
                kit_core::props::ScrollPlace::Offset(ScrollOffset::Both { x, y }) => tx.scroll_to_with(self.scroller(key, id), x, y, Spring::NONE),
                kit_core::props::ScrollPlace::Row(k) => tx.scroll_center_unless_visible_in_instant(key, crate::template::row_key(id, &k)),
                // The smallest move, at once (the renderer's reveal is not animated).
                kit_core::props::ScrollPlace::Visible(k) => tx.scroll_into_view_in(key, crate::template::row_key(id, &k)),
                // The row's top at the list's, wherever the list was: from the rows as laid out in
                // this commit, one not built yet included (the renderer builds it and places it again).
                kit_core::props::ScrollPlace::Top { key: k, inset } => {
                    let below = inset.unwrap_or_else(|| self.start_fade(id));
                    tx.scroll_key_to(crate::template::row_key(id, &k), below)
                }
            },
            // Any element, in the nearest scroll areas around it, both ways.
            Effect::Reveal(key) => tx.scroll_into_view(key),
            // The renderer finds the first in the node by the same rule; the core's answer says
            // whether there is one, so that nothing scrolls when there is none. A column that
            // comes in with its motion takes the focus once it shows.
            Effect::FocusFirst(id, ask) => {
                let found = self.first_focusable(id).is_some();
                if found && let Some(key) = self.key(id) {
                    let ring = tx.focus_visible();
                    tx.focus_when_shown(key.clone(), ring);
                    tx.scroll_into_view(key);
                }
                emit(Event::FocusedFirst { ask, found });
            }
            Effect::FocusPlace(id, ask) => tx.read_elements(move |h: &mut Host, elements, _tx| {
                let is_inside = |key: &str| h.tree().find_key(key).is_some_and(|f| h.tree().is_inside(f, id));
                let e = elements.iter().find(|e| e.focused && e.key.as_deref().is_some_and(is_inside));
                emit(Event::FocusPlace { ask, rect: e.map(|e| e.rect), visible: e.map(|e| e.visible) });
            }),
            Effect::InputCreated(id) => {
                if let Some(i) = self.program.tree().inputs.get(&id) {
                    let mut edit = TextEdit::new(&i.value);
                    edit.set_single_line(!i.multiline);
                    edit.set_secure(i.secure);
                    self.editors.insert(id, edit);
                }
                if self.editors.contains_key(&id) {
                    if self.tree().nodes.get(&id).is_some_and(|n| n.props.initial_selection.is_some()) {
                        self.initial_selections.insert(id);
                    }
                    self.select_initially(id);
                }
            }
            Effect::InputReplaced(id) => {
                if let (Some(i), Some(e)) = (self.program.tree().inputs.get(&id), self.editors.get_mut(&id)) {
                    e.replace_text(&i.value);
                    // The edit count is unchanged, and the caret may be at the same byte.
                    self.carets.get_mut().remove(&id);
                }
                self.select_initially(id);
            }
            Effect::InputConfigured(id) => {
                if let (Some(i), Some(e)) = (self.program.tree().inputs.get(&id), self.editors.get_mut(&id)) {
                    e.set_secure(i.secure);
                    e.set_single_line(!i.multiline);
                }
            }
            Effect::InputRemoved(id) => {
                self.initial_selections.remove(&id);
                self.waiting_inserts.retain(|(i, _)| *i != id);
                self.carets.get_mut().remove(&id);
                let mut sh = shared();
                sh.carets.remove(&id);
                sh.caret_rects.remove(&id);
                drop(sh);
                if let Some(e) = self.editors.remove(&id) {
                    crate::autocorrect::set_correcting(e.model_id(), false);
                }
            }
            // Before the view builds what is bound to the value it drives.
            Effect::Draggable(id) => crate::draggable::declared(id, self.tree().nodes.get(&id)),
            Effect::Deleted(gone) => self.forget_deleted(&gone),
            // Taken above, with the batch's other askers.
            Effect::AutoFocusCreated(_) => {}
            // What is bound to the value follows in this frame, laid out again with no view run
            // (a table's column widths during a resize, bound by every row).
            Effect::Value(name, v) => shared().set_value(&name, v, true),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ops(json: &str) -> Vec<Op> {
        kit_core::protocol::decode_batch(&format!(r#"{{"ops": {json}}}"#)).unwrap().ops
    }

    #[test]
    fn a_state_made_for_a_root_reads_the_same_tree_and_takes_its_editors() {
        let mut app = Host::default();
        app.program.apply(ops(r#"[["c",1,"window",{}],["c",2,"input",{}],["a",1,2,0],["a",0,1,0]]"#));
        app.editors.insert(2, TextEdit::new("typed"));
        let root = app.first_root();
        assert_eq!(root, 1);
        let window = app.hand_over(root);
        assert_eq!(window.root, 1);
        assert_eq!(window.editors[&2].text, "typed");
        assert!(app.editors.is_empty() && app.root == ROOT);
        // What is applied once is seen by both, whichever of them it was applied through.
        app.program.apply(ops(r#"[["c",3,"text",{"text":"new"}],["a",1,3,0]]"#));
        assert_eq!(window.tree().nodes[&1].children, vec![2, 3]);
        window.program.apply(ops(r#"[["d",0,1]]"#));
        assert!(app.tree().nodes.is_empty());
        assert_eq!(app.first_root(), ROOT);
    }

    #[test]
    fn what_a_batch_came_to() {
        let host = Host::default();
        let a = host.program.apply(ops(r#"[["c",1,"input",{}],["a",0,1,0]]"#));
        assert!(a.changed && !a.emptied);
        assert_eq!(a.effects, vec![Effect::InputCreated(1)]);
        let a = host.program.apply(ops(r#"[["d",0,1]]"#));
        assert!(a.changed && a.emptied);
        // Nothing was there to go.
        assert!(!host.program.apply(Vec::new()).emptied);
    }
}
