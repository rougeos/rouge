//! The Rune app state, and how a batch is applied to it. The program has one tree (the core's), in
//! [`Program`]; each surface or window that draws a root of it has a state of its own ([`Host`]),
//! with what belongs to that root: the text editors, the activation, its last environment.
//!
//! A batch is applied once, by the app's own state, whichever roots it is about. What it asks of a
//! root is left as a [`Share`] to the state that draws that one, which takes it on the same thread,
//! before it draws. A state with no share is not touched.
//!
//! The app's own state draws its window ([`OWN_WINDOW`]), and takes that share in the same update. In
//! an app of shell surfaces it draws nothing, and each surface has a state of its own (shell.rs).

use std::cell::{Cell, Ref, RefCell, RefMut};
use std::collections::{HashMap, HashSet};
use std::rc::Rc;
use std::time::Instant;

use kit_core::props::ScrollOffset;
use kit_core::protocol::{Batch, Event, Kind, Op};
use kit_core::style::Env;
use kit_core::{NodeId, ROOT};
use kit_core::tree::{Effect, Place, Tree};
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
    /// The open overlays by when they opened (overlay.rs).
    pub(crate) overlays: RefCell<crate::overlay::Opened>,
    /// Test stand-in for the desktop's colour-scheme signal (request `appearance`).
    pub dark_override: Cell<Option<bool>>,
    /// Test stand-in for the system's reduced-motion setting (inspect `reduced_motion`).
    pub reduced_motion_override: Cell<Option<bool>>,
    /// What each state that draws a root has to do and has not done yet, by its slot.
    pub(crate) shares: RefCell<HashMap<Slot, Share>>,
    /// Batches whose presentation the app waits for, applied while no surface was there to show
    /// them: the first one shown presents them.
    pub(crate) unshown: RefCell<Vec<Rc<Presenting>>>,
    /// The environment of the last view run of any state, for the review requests.
    pub(crate) last_env: Cell<Option<Env>>,
}

/// Names a state that draws a root: a shell surface's, for as long as its overlay is there
/// (shell.rs), or the app's own window's.
pub(crate) type Slot = u32;

/// The app's own window, drawn by the state that applies the batches. No surface has this one: the
/// own state of an app of shell surfaces draws nothing.
pub(crate) const OWN_WINDOW: Slot = 0;

/// What the batches applied since its last turn leave a state to do for the root it draws.
#[derive(Default)]
pub(crate) struct Share {
    /// It draws another root from here on.
    pub root: Option<NodeId>,
    /// In order.
    pub effects: Vec<Effect>,
    /// What it draws may have changed.
    pub is_changed: bool,
    /// The change moves as each element's motion asks (`Batch::animate`).
    pub is_animated: bool,
    /// Batches that count as applied once every state has taken its share of them.
    pub landing: Vec<Rc<Landing>>,
    /// Batches whose presentation the app waits for (`Batch::notify`).
    pub presenting: Vec<Rc<Presenting>>,
    /// Its element is another surface's from here on, which takes what is typed in it along.
    pub gives_inputs_to: Option<Slot>,
    /// What another surface gave so.
    pub inputs: Vec<Inputs>,
    /// Itself, when another has taken its place: it closes once it has given its inputs.
    pub closes: Option<rune::OverlayHandle<Host>>,
}

impl Share {
    /// A later batch's share, added to this one that was not taken yet.
    pub(crate) fn add(&mut self, later: Share) {
        self.root = later.root.or(self.root);
        self.effects.extend(later.effects);
        self.is_changed |= later.is_changed;
        self.is_animated |= later.is_animated;
        self.landing.extend(later.landing);
        self.presenting.extend(later.presenting);
        self.gives_inputs_to = later.gives_inputs_to.or(self.gives_inputs_to);
        self.inputs.extend(later.inputs);
        self.closes = later.closes.or(self.closes.take());
    }
}

/// A batch on its way: dropped when all that was to be done for it is done, before what it changed
/// is drawn.
pub(crate) struct Landing {
    /// The pointer input it answers, for the drags (drags.rs, draggable.rs).
    pub input: Option<u64>,
}

impl Drop for Landing {
    fn drop(&mut self) {
        crate::busy::batch_applied();
        if let Some(n) = self.input {
            crate::drags::applied(n);
            // What is dragged is drawn from the app's new placement on, in this frame.
            crate::draggable::answered(n);
        }
    }
}

/// A batch whose presentation the app waits for: dropped when every surface it changed has shown
/// it, which is told then.
pub(crate) struct Presenting(pub u64);

impl Drop for Presenting {
    fn drop(&mut self) {
        emit(Event::Presented { seq: self.0, ms: now_ms() });
    }
}

/// What applying a batch's operations came to.
struct Applied {
    /// The last node of the tree went with it.
    emptied: bool,
    /// What the backend does for it, in order, each where it belongs.
    effects: Vec<(Place, Effect)>,
    /// The roots whose content changed.
    touched: Vec<NodeId>,
}

/// What a batch that was applied to the tree leaves to the states that draw it.
pub(crate) struct Left {
    /// In order, those of a root.
    pub effects: Vec<(Place, Effect)>,
    /// The roots whose content changed.
    pub touched: Vec<NodeId>,
    pub is_animated: bool,
    pub landing: Rc<Landing>,
    pub presenting: Option<Rc<Presenting>>,
}

/// Answers what a batch asked of roots that nothing draws.
pub(crate) fn unanswered(effects: Vec<Effect>) {
    for effect in effects {
        match effect {
            Effect::FocusFirst(_, ask) => emit(Event::FocusedFirst { ask, found: false }),
            Effect::FocusPlace(_, ask) => emit(Event::FocusPlace { ask, rect: None, visible: None }),
            _ => {}
        }
    }
}

impl Program {
    pub fn tree(&self) -> Ref<'_, Tree> {
        self.tree.borrow()
    }

    /// Applies a batch's operations to the tree, once, whichever roots they touch.
    fn apply(&self, ops: Vec<Op>) -> Applied {
        let mut tree = self.tree.borrow_mut();
        let had_nodes = !tree.nodes.is_empty();
        let mut problems = Vec::new();
        let mut created = Vec::new();
        for op in ops {
            if let Op::Create { id, .. } = &op {
                created.push(*id);
            }
            if let Err(message) = tree.apply(op) {
                problems.push(message);
            }
        }
        let mut overlays = self.overlays.borrow_mut();
        overlays.batch();
        for (id, n) in created.iter().filter_map(|id| Some((*id, tree.nodes.get(id)?))) {
            if n.props.overlay.is_some() {
                overlays.created(id, tree.root_of(id).unwrap_or(ROOT), &n.props);
            }
        }
        drop(overlays);
        let emptied = had_nodes && tree.nodes.is_empty();
        let warnings = tree.take_warnings();
        let (effects, touched) = (tree.take_effects_by_root(), tree.take_touched());
        drop(tree);
        for message in problems {
            emit(Event::Error { message });
        }
        for message in warnings {
            eprintln!("kit: {message}");
        }
        Applied { emptied, effects, touched }
    }
}

#[derive(Default)]
pub struct Host {
    pub program: Rc<Program>,
    /// The root of the tree this state draws: a shell surface's node, a window's, or [`ROOT`] for
    /// the one window of an app that has no node for it (kit_core's `Tree::drawn_in`).
    pub root: NodeId,
    /// Which of the program's states this is.
    pub(crate) slot: Slot,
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
    /// What the app calls the window, as the renderer was last told. None: by the app's name.
    pub title: Option<String>,
    /// The other program's window that it belongs to, and whether it holds that one, as the
    /// renderer was last told.
    pub belongs: (Option<String>, bool),
    /// The environment of the last view run, for the review requests.
    pub env: Cell<Option<Env>>,
}

/// What a state keeps of its text inputs.
pub(crate) struct Inputs {
    editors: HashMap<NodeId, TextEdit>,
    initial_selections: HashSet<NodeId>,
    carets: HashMap<NodeId, (usize, usize, u64)>,
    waiting_inserts: Vec<(NodeId, String)>,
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

    /// A state of the same program, for the shell surface `slot`, which draws `root`.
    pub(crate) fn of_surface(program: &Rc<Program>, slot: Slot, root: NodeId) -> Host {
        let mut host = Host { program: program.clone(), slot, ..Host::default() };
        host.draw(root);
        host
    }

    /// Whether what is in `root` is drawn by this state: in an app whose window has no node,
    /// everything is.
    pub(crate) fn draws(&self, root: NodeId) -> bool {
        self.root == ROOT || self.root == root
    }

    /// Draws `root` from here on, with an editor for each text input in it: the one this state has
    /// for it, or a new one with its text.
    fn draw(&mut self, root: NodeId) {
        self.root = root;
        let inputs: HashSet<NodeId> = {
            let tree = self.tree();
            tree.inputs.keys().copied().filter(|id| tree.root_of(*id).is_some_and(|r| self.draws(r))).collect()
        };
        let gone: Vec<NodeId> = self.editors.keys().copied().filter(|id| !inputs.contains(id)).collect();
        gone.into_iter().for_each(|id| self.drop_editor(id));
        inputs.into_iter().filter(|id| !self.editors.contains_key(id)).collect::<Vec<_>>().into_iter().for_each(|id| self.make_editor(id));
    }

    /// What this state keeps of its text inputs, for the surface that draws its root in its place.
    /// This one is left with none.
    pub(crate) fn give_inputs(&mut self) -> Inputs {
        Inputs {
            editors: std::mem::take(&mut self.editors),
            initial_selections: std::mem::take(&mut self.initial_selections),
            carets: std::mem::take(self.carets.get_mut()),
            waiting_inserts: std::mem::take(&mut self.waiting_inserts),
        }
    }

    /// Takes what another state kept of the inputs that this one now draws.
    pub(crate) fn take_inputs(&mut self, inputs: Inputs) {
        let is_ours = |h: &Host, id: &NodeId| h.editors.contains_key(id);
        for (id, edit) in inputs.editors {
            // Spent there: not for the field's first focus here.
            if !inputs.initial_selections.contains(&id) {
                self.initial_selections.remove(&id);
            }
            // The app may have given it another text meanwhile, which the new editor has.
            if is_ours(self, &id) && self.tree().inputs.get(&id).is_some_and(|i| i.value == edit.text) {
                self.editors.insert(id, edit);
            }
        }
        for (id, at) in inputs.carets {
            if is_ours(self, &id) {
                self.carets.get_mut().insert(id, at);
            }
        }
        let theirs = inputs.waiting_inserts.into_iter().filter(|(id, _)| self.editors.contains_key(id));
        self.waiting_inserts.splice(0..0, theirs.collect::<Vec<_>>());
    }

    /// Does what the batches left this state to do. Whether its view must run again.
    pub(crate) fn take_share(&mut self, tx: &mut Tx) -> bool {
        let Some(share) = self.program.shares.borrow_mut().remove(&self.slot) else { return false };
        if let Some(to) = share.gives_inputs_to {
            let given = Share { inputs: vec![self.give_inputs()], is_changed: true, ..Share::default() };
            self.program.shares.borrow_mut().entry(to).or_default().add(given);
            if let Some(o) = crate::shell::of_slot(to) {
                o.update_if(|h: &mut Host, tx: &mut Tx| h.take_share(tx));
            }
        }
        if let Some(root) = share.root {
            self.draw(root);
        }
        for inputs in share.inputs {
            self.take_inputs(inputs);
        }
        self.carry_out(share.effects, tx);
        if let Some(o) = share.closes {
            #[cfg(feature = "overlay-surfaces")]
            crate::popups::surface_closing(self);
            o.close();
            return false;
        }
        // Rune animates a commit only when input in the window caused it, or when asked; a batch from
        // the interface is neither, so it says. What then moves is each element's own choice
        // (motion.rs). Unmarked batches stay instant, as Rune treats them.
        if share.is_animated {
            tx.animated();
        }
        for presenting in share.presenting {
            tx.after_presented(move |_h: &mut Host, _o, _tx: &mut Tx| drop(presenting));
        }
        share.is_changed
    }

    /// What a batch leaves to the app's own window, which draws the tree's first `window` node.
    fn own_share(&self, left: Left) -> Share {
        let root = self.tree().roots().find(|(_, n)| n.kind == Kind::Window).map_or(ROOT, |(id, _)| id);
        // What was in the node drawn until now is this window's too: it may have gone in this batch.
        let is_ours = |r: NodeId| root == ROOT || r == root || r == self.root;
        let is_new_root = root != self.root;
        let (mut effects, mut others) = (Vec::with_capacity(left.effects.len()), Vec::new());
        for (place, effect) in left.effects {
            match place {
                Place::Root(r) if !is_ours(r) => others.push(effect),
                _ => effects.push(effect),
            }
        }
        unanswered(others);
        Share {
            root: is_new_root.then_some(root),
            effects,
            is_changed: is_new_root || left.touched.into_iter().any(is_ours),
            is_animated: left.is_animated,
            landing: vec![left.landing],
            // One that changed nothing is presented too, with the window's next frame.
            presenting: left.presenting.into_iter().collect(),
            ..Share::default()
        }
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
        crate::display_scale::forget_deleted(gone);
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

    /// Applies a batch, and leaves what it asks to the states that draw its roots. Whether what this
    /// one draws may have changed.
    pub fn apply_batch(&mut self, b: Batch, landing: &Rc<Landing>, tx: &mut Tx) -> bool {
        let t0 = Instant::now();
        let n = b.ops.len() as u64;
        let is_shell = crate::shell::active();
        let Applied { emptied, effects, touched } = self.program.apply(b.ops);
        if emptied && !crate::closing::WINDOW_OPEN.load(std::sync::atomic::Ordering::Relaxed) {
            crate::closing::tree_emptied();
        }
        let (left, programs): (Vec<_>, Vec<_>) = effects.into_iter().partition(|(place, _)| *place != Place::Program);
        for (_, effect) in programs {
            self.effect(effect, tx);
        }
        let left = Left { effects: left, touched, is_animated: b.animate, landing: landing.clone(), presenting: b.notify.then(|| Rc::new(Presenting(b.seq))) };
        let mut changed = false;
        if is_shell {
            crate::shell::after_batch(&self.program, left);
        } else {
            let share = self.own_share(left);
            self.program.shares.borrow_mut().entry(self.slot).or_default().add(share);
            changed = self.take_share(tx);
            if changed {
                crate::window::call_by_its_name(self, tx);
                crate::window::belong_as_it_says(self);
            }
        }
        let has_content = self.tree().has_content();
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
        let us = t0.elapsed().as_secs_f64() * 1e6;
        let mut s = STATS.lock().unwrap();
        s.batches += 1;
        s.ops += n;
        s.apply_us += us;
        s.last_apply_us = us;
        s.last_ops = n;
        changed && !is_shell
    }

    /// The window has content and stays held, loading: it is laid out now if the app follows the
    /// size of something in it (view_size.rs). An app of shell surfaces has no window to lay out.
    pub(crate) fn lay_out_held(&self) {
        if !crate::shell::active() && self.tree().nodes.values().any(|n| n.props.follows_size) {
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

    /// An editor for a text input, with its text and its initial selection.
    fn make_editor(&mut self, id: NodeId) {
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

    fn drop_editor(&mut self, id: NodeId) {
        self.initial_selections.remove(&id);
        self.waiting_inserts.retain(|(i, _)| *i != id);
        self.carets.get_mut().remove(&id);
        if let Some(e) = self.editors.remove(&id) {
            crate::autocorrect::set_correcting(e.model_id(), false);
        }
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
            // The state it is asked of, when the node is gone, may draw nothing to read.
            Effect::FocusPlace(id, ask) if !self.tree().nodes.contains_key(&id) => emit(Event::FocusPlace { ask, rect: None, visible: None }),
            Effect::FocusPlace(id, ask) => tx.read_elements(move |h: &mut Host, elements, _tx| {
                let is_inside = |key: &str| h.tree().find_key(key).is_some_and(|f| h.tree().is_inside(f, id));
                let e = elements.iter().find(|e| e.focused && e.key.as_deref().is_some_and(is_inside));
                emit(Event::FocusPlace { ask, rect: e.map(|e| e.rect), visible: e.map(|e| e.visible) });
            }),
            Effect::InputCreated(id) => self.make_editor(id),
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
                let mut sh = shared();
                sh.carets.remove(&id);
                sh.caret_rects.remove(&id);
                drop(sh);
                self.drop_editor(id);
            }
            // Before the view builds what is bound to the value it drives.
            Effect::Draggable(id) => crate::draggable::declared(id, self.tree().nodes.get(&id).map(|n| &**n)),
            Effect::Deleted(gone) => {
                self.program.overlays.borrow_mut().deleted(&gone);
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

#[cfg(test)]
mod tests {
    use super::*;

    fn ops(json: &str) -> Vec<Op> {
        kit_core::protocol::decode_batch(&format!(r#"{{"ops": {json}}}"#)).unwrap().ops
    }

    const TWO: &str = r#"[
        ["c",1,"shell_surface",{"shell":{"name":"bar","level":"aboveWindows"}}],["c",2,"input",{}],["a",1,2,0],["a",0,1,0],
        ["c",3,"shell_surface",{"shell":{"name":"search","level":"aboveAll"}}],["c",4,"input",{}],["a",3,4,0],["a",0,3,0]]"#;

    #[test]
    fn a_surface_has_the_editors_of_what_it_draws() {
        let app = Host::default();
        app.program.apply(ops(TWO));
        app.program.apply(ops(r#"[["v",4,"typed",0]]"#));
        let mut bar = Host::of_surface(&app.program, 1, 1);
        let mut search = Host::of_surface(&app.program, 2, 3);
        let has = |h: &Host| h.editors.iter().map(|(id, e)| (*id, e.text.clone())).collect::<Vec<_>>();
        assert_eq!((has(&bar), has(&search)), (vec![(2, "".into())], vec![(4, "typed".into())]));
        // Each reads the one tree.
        app.program.apply(ops(r#"[["c",5,"text",{"text":"new"}],["a",1,5,0]]"#));
        assert_eq!(bar.tree().nodes[&1].children, vec![2, 5]);
        // A surface that draws another root from here on has that one's.
        bar.draw(3);
        assert_eq!(has(&bar), vec![(4, "typed".into())]);
        // One made in another's place takes its editors as they are, the caret and all.
        search.editors.get_mut(&4).unwrap().set_selection(1, 3);
        let mut again = Host::of_surface(&app.program, 3, 3);
        again.take_inputs(search.give_inputs());
        assert_eq!((again.editors[&4].anchor, again.editors[&4].focus), (1, 3));
        assert!(search.editors.is_empty());
    }

    #[test]
    fn what_a_batch_came_to() {
        let host = Host::default();
        let a = host.program.apply(ops(r#"[["c",1,"input",{}],["a",0,1,0]]"#));
        assert!(!a.emptied);
        assert_eq!((a.effects, a.touched), (vec![(Place::Root(ROOT), Effect::InputCreated(1))], vec![ROOT]));
        assert!(host.program.apply(ops(r#"[["d",0,1]]"#)).emptied);
        // Nothing was there to go.
        assert!(!host.program.apply(Vec::new()).emptied);
        let a = host.program.apply(ops(TWO));
        assert_eq!(a.touched, [1, 3]);
        assert_eq!(a.effects, [(Place::Root(1), Effect::InputCreated(2)), (Place::Root(3), Effect::InputCreated(4))]);
    }

    /// What applying `json` leaves to the app's own window: the root it draws from here on, its
    /// effects, and whether it is drawn again.
    fn own(host: &mut Host, json: &str) -> (Option<NodeId>, Vec<Effect>, bool) {
        let Applied { effects, touched, .. } = host.program.apply(ops(json));
        let effects = effects.into_iter().filter(|(place, _)| *place != Place::Program).collect();
        let share = host.own_share(Left { effects, touched, is_animated: false, landing: Rc::new(Landing { input: None }), presenting: None });
        if let Some(root) = share.root {
            host.draw(root);
        }
        (share.root, share.effects, share.is_changed)
    }

    #[test]
    fn the_apps_own_window_draws_the_first_window_of_the_tree() {
        let mut host = Host::default();
        // Nothing says a window: what is at the top is its, whatever it is.
        assert_eq!(own(&mut host, r#"[["c",1,"input",{}],["a",0,1,0]]"#), (None, vec![Effect::InputCreated(1)], true));
        assert_eq!(own(&mut host, r#"[["c",2,"shell_surface",{"shell":{"name":"bar","level":"aboveWindows"}}],["a",0,2,0]]"#), (None, vec![], true));
        // A window's node, from here on, and what comes in it later.
        let mut host = Host::default();
        let (root, effects, _) = own(&mut host, r#"[["c",1,"window",{}],["c",2,"input",{}],["a",1,2,0],["a",0,1,0]]"#);
        assert_eq!((root, effects), (Some(1), vec![Effect::InputCreated(2)]));
        assert!(host.editors.contains_key(&2));
        assert_eq!(own(&mut host, r#"[["u",2,{"label":"Name"}]]"#), (None, vec![], true));
        // Beside it, one that is not drawn.
        assert_eq!(own(&mut host, r#"[["c",3,"window",{}],["c",4,"input",{}],["a",3,4,0],["a",0,3,0]]"#), (None, vec![], false));
        // Another takes its place: what went with the first is this window's to forget.
        let (root, effects, is_changed) = own(&mut host, r#"[["d",0,1]]"#);
        assert_eq!((root, effects, is_changed), (Some(3), vec![Effect::InputRemoved(2)], true));
        assert_eq!(host.editors.keys().copied().collect::<Vec<_>>(), vec![4]);
        // The last one gone.
        assert_eq!(own(&mut host, r#"[["d",0,3]]"#).0, Some(ROOT));
        assert!(host.editors.is_empty());
    }
}
