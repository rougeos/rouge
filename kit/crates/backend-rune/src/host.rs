//! The Rune app state: the core's tree plus what only Rune keeps (the text editors, the
//! appearance and activation, the review overrides), and how a batch is applied to it.

use std::cell::{Cell, RefCell};
use std::collections::{HashMap, HashSet};
use std::time::Instant;

use kit_core::NodeId;
use kit_core::protocol::{Batch, Event, Kind, Op};
use kit_core::style::Env;
use kit_core::tree::{Effect, Tree};
use rune::{Spring, TextEdit, Tx};

use crate::live::shared;
use crate::{STATS, emit, now_ms};

#[derive(Default)]
pub struct Host {
    pub tree: Tree,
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
    /// Test stand-in for the desktop's colour-scheme signal (request `appearance`).
    pub dark_override: Option<bool>,
    /// Test stand-in for the system's reduced-motion setting (inspect `reduced_motion`).
    pub reduced_motion_override: Option<bool>,
    /// The window is not the active one, for `inactive:` (activation.rs).
    pub window_inactive: bool,
    /// The display server's own word on whether the window is the active one, once it has given
    /// it (Wayland windows); None where it never does, and the look follows the keyboard.
    pub window_activated: Option<bool>,
    /// The window was active or had the keyboard since it was last left: only then does leaving
    /// it close the open overlays (`overlay::window_left`), never in a window that starts behind.
    pub window_in_use: bool,
    /// The open overlays by when they opened (overlay.rs).
    pub overlays: crate::overlay::Opened,
    /// States and styles a review tool forces on elements (kit_core::overrides).
    pub overrides: kit_core::overrides::Overrides,
    /// The environment of the last view run, for the review requests.
    pub env: Cell<Option<Env>>,
}

impl Host {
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
            if !self.tree.takes_insert(id) {
                continue;
            }
            let is_one_line = self.tree.nodes.get(&id).is_some_and(|n| !n.props.multiline);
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
            if let Some(seq) = self.tree.input_edited(id, &v) {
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
        let Some(sel) = self.tree.nodes.get(&id).and_then(|n| n.props.initial_selection) else { return };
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
        let mut changed = false;
        let had_nodes = !self.tree.nodes.is_empty();
        self.overlays.batch();
        for op in b.ops {
            let created = if let Op::Create { id, .. } = &op { Some(*id) } else { None };
            match self.tree.apply(op) {
                Ok(c) => changed |= c,
                Err(message) => emit(Event::Error { message }),
            }
            if let Some((id, n)) = created.and_then(|id| Some((id, self.tree.nodes.get(&id)?))) {
                self.overlays.created(id, &n.props);
            }
        }
        if had_nodes && self.tree.nodes.is_empty() && !crate::closing::WINDOW_OPEN.load(std::sync::atomic::Ordering::Relaxed) {
            crate::closing::tree_emptied();
        }
        for message in self.tree.take_warnings() {
            eprintln!("kit: {message}");
        }
        // A field that asks for the focus (`autoFocus`) takes it as it appears, as a web page's
        // does, when nothing in the window has the focus and the app moves none in this batch
        // (the first such field the batch creates), unless it is inside an element that ignores
        // focus at start (a preview, `ignoresAutoFocus`). The renderer's own `autofocus` acts
        // only when a modal opens; a window's first field would otherwise wait for a click (T353).
        // A focusable element that asks (a list, the panel a window starts in) follows the same
        // rule (T094).
        let mut asks_focus: Option<NodeId> = None;
        let mut moves_focus = false;
        for fx in self.tree.take_effects() {
            match &fx {
                Effect::InputCreated(id) | Effect::AutoFocusCreated(id)
                    if asks_focus.is_none() && self.tree.nodes.get(id).is_some_and(|n| n.props.autofocus) && !self.ignores_autofocus(*id) =>
                {
                    asks_focus = Some(*id)
                }
                Effect::Focus(_) | Effect::Blur => moves_focus = true,
                Effect::FocusFirst(id, _) => moves_focus |= self.first_focusable(*id).is_some(),
                _ => {}
            }
            self.effect(fx, tx);
        }
        if !moves_focus && tx.focused().is_none() && let Some(n) = asks_focus.and_then(|id| self.tree.nodes.get(&id)) {
            // Once the field is shown: a window that is not drawing yet, or a field that comes
            // in with its motion, takes it when it does.
            tx.focus_when_shown(n.key.clone(), false);
        }
        // Rune animates a commit only when input in the window caused it, or when asked; a
        // batch from the interface is neither, so it says. What then moves is each element's
        // own choice (motion.rs). Unmarked batches stay instant, as Rune treats them.
        if b.animate {
            tx.animated();
        }
        // A cold start's first content, and the frame that shows it (KIT_TRACE_LAUNCH).
        crate::launches::first_content(tx, !self.tree.nodes.is_empty());
        if let Some(c) = b.controls {
            crate::window::set_controls(c);
        }
        // The window's first present waits for content (first_content.rs, T590).
        crate::first_content::applied(!self.tree.nodes.is_empty(), b.loading, b.content_size, b.tells_late_size);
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

    /// Whether a node is inside an element that ignores focus at start (`ignores_autofocus`), or
    /// is one.
    fn ignores_autofocus(&self, id: NodeId) -> bool {
        let mut at = id;
        while let Some(n) = self.tree.nodes.get(&at) {
            if n.props.ignores_autofocus {
                return true;
            }
            if at == kit_core::ROOT || n.parent == at {
                return false;
            }
            at = n.parent;
        }
        false
    }

    /// The key of what scrolls in a node: a multi-line input's text scrolls in the box it is drawn
    /// in (multiline.rs).
    fn scroller(&self, key: String, id: NodeId) -> String {
        match self.tree.nodes.get(&id) {
            Some(n) if n.kind == Kind::Input && n.props.multiline => crate::multiline::box_key(&key),
            _ => key,
        }
    }

    /// The first element in a node that can take the focus, in the styles of the last view run.
    fn first_focusable(&self, id: NodeId) -> Option<NodeId> {
        let env = self.env.get();
        self.tree.first_focusable(id, &|id| {
            env.is_some_and(|env| self.overrides.effective_style(&self.tree, id, &env).0.hidden == Some(true))
        })
    }

    /// How far below its start a scrolling element's own fade can reach (`scroll-fade-*`), in the
    /// styles of the last view run; before the first one, in a neutral environment. 0 for no fade.
    fn start_fade(&self, id: NodeId) -> f32 {
        let env = self.env.get().unwrap_or(Env { dark: false, inactive: false, translucent: false, material_filled: false, width: 0.0, height: 0.0 });
        let style = self.overrides.effective_style(&self.tree, id, &env).0;
        kit_core::scroll_fade::ScrollFade::of(&style).map_or(0.0, |f| f.start.clearance())
    }

    /// Whether a scroll area scrolls sideways only.
    fn is_sideways(&self, id: NodeId) -> bool {
        self.tree.nodes.get(&id).is_some_and(|n| n.kind == Kind::Scroll && n.props.horizontal && !n.props.vertical)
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
                kit_core::props::ScrollPlace::Offset(x) if self.is_sideways(id) => tx.scroll_to_with(key, x, 0.0, Spring::NONE),
                kit_core::props::ScrollPlace::Offset(y) => tx.scroll_to_with(self.scroller(key, id), 0.0, y, Spring::NONE),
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
                if found && let Some(n) = self.tree.nodes.get(&id) {
                    let ring = tx.focus_visible();
                    tx.focus_when_shown(n.key.clone(), ring);
                    tx.scroll_into_view(n.key.clone());
                }
                emit(Event::FocusedFirst { ask, found });
            }
            Effect::InputCreated(id) => {
                if let Some(i) = self.tree.inputs.get(&id) {
                    let mut edit = TextEdit::new(&i.value);
                    edit.set_single_line(!i.multiline);
                    edit.set_secure(i.secure);
                    self.editors.insert(id, edit);
                    if self.tree.nodes.get(&id).is_some_and(|n| n.props.initial_selection.is_some()) {
                        self.initial_selections.insert(id);
                    }
                    self.select_initially(id);
                }
            }
            Effect::InputReplaced(id) => {
                if let (Some(i), Some(e)) = (self.tree.inputs.get(&id), self.editors.get_mut(&id)) {
                    e.replace_text(&i.value);
                    // The edit count is unchanged, and the caret may be at the same byte.
                    self.carets.get_mut().remove(&id);
                }
                self.select_initially(id);
            }
            Effect::InputConfigured(id) => {
                if let (Some(i), Some(e)) = (self.tree.inputs.get(&id), self.editors.get_mut(&id)) {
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
            Effect::Draggable(id) => crate::draggable::declared(id, self.tree.nodes.get(&id)),
            Effect::Deleted(gone) => {
                self.overlays.deleted(&gone);
                self.forget_deleted(&gone)
            }
            // Taken above, with the batch's other askers.
            Effect::AutoFocusCreated(_) => {}
            // What is bound to the value follows in this frame, laid out again with no view run
            // (a table's column widths during a resize, bound by every row).
            Effect::Value(name, v) => shared().set_value(&name, v, true),
        }
    }
}
