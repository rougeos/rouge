//! The Rune app state, and how a batch is applied to it. The program has one tree (the core's), in
//! [`Program`]; each surface or window that draws a root of it has a state of its own ([`Host`]),
//! with what belongs to that root: the text editors, the activation, its last environment.
//!
//! A batch is applied once, by the app's own state, whichever roots it is about. What it asks of a
//! root is left as a [`Share`] to the state that draws that one, which takes it on the same thread,
//! before it draws. A state with no share is not touched.
//!
//! The app's own state draws one of its windows ([`OWN_WINDOW`]), and takes that share in the same
//! update; each further window has a state of its own (windows.rs). In an app of shell surfaces it
//! draws nothing, and each surface has one (shell.rs).

use std::cell::{Cell, Ref, RefCell, RefMut};
use std::collections::{HashMap, HashSet};
use std::rc::Rc;
use std::time::Instant;

use kit_core::document::text_offset;
use kit_core::props::{ScrollOffset, WindowProps};
use kit_core::protocol::{Batch, Event, Kind, Op, TextTop};
use kit_core::style::Env;
use kit_core::{NOWHERE, NodeId, ROOT};
use kit_core::tree::{Effect, Gone, Place, Tree};
use rune::{Spring, TextEdit, Tx};

use crate::drawers::{self, Drawer};
use crate::field_edits::FieldEdits;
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
    /// The checks' clock for motion (inspect `motion_scale`): the share of real time at which
    /// the window's animations run.
    #[cfg(feature = "test-hooks")]
    pub(crate) motion_scale: Cell<Option<f32>>,
    /// The elements that move on a spring of their own, as last drawn (motion_reduced.rs).
    pub(crate) moving: RefCell<HashMap<NodeId, crate::motion_reduced::Seen>>,
    /// What each state that draws a root has to do and has not done yet, by its slot.
    pub(crate) shares: RefCell<HashMap<Slot, Share>>,
    /// Batches whose presentation the app waits for, applied while no surface was there to show
    /// them: the first one shown presents them.
    pub(crate) unshown: RefCell<Vec<Rc<Presenting>>>,
    /// The environment of the last view run of any state, for the review requests.
    pub(crate) last_env: Cell<Option<Env>>,
    /// What an interface built before a window's element said it (`WindowProps`) says of the app's
    /// one window, beside the tree (`Batch::loading` and those after it); None from any other.
    pub(crate) said: RefCell<Option<WindowProps>>,
}

/// Names a state that draws a root: a shell surface's, for as long as its overlay is there
/// (shell.rs), a window's (windows.rs), or the app's own.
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
    /// What the batches deleted and made, wherever it was ([`Tree::take_gone`]).
    pub gone: Vec<Rc<Gone>>,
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
    /// Itself, when its root is gone or another surface has taken its place: it closes once it has
    /// given its inputs.
    pub closes: Option<Drawer>,
}

impl Share {
    /// A later batch's share, added to this one that was not taken yet.
    pub(crate) fn add(&mut self, later: Share) {
        self.root = later.root.or(self.root);
        self.effects.extend(later.effects);
        self.gone.extend(later.gone);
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
    /// Its number (busy.rs, `batch_submitted`).
    pub batch: u64,
}

impl Drop for Landing {
    fn drop(&mut self) {
        crate::busy::batch_applied(self.batch);
        if let Some(n) = self.input {
            crate::drags::applied(n);
            // What is dragged is drawn from the app's new placement on, in this frame.
            crate::draggable::answered(n);
            crate::reorder::answered(n);
        }
    }
}

/// A batch whose presentation the app waits for: told when every shell surface it changed has shown it,
/// and in an app as the first of its windows does ([`Presenting::is_shown`]); told once.
pub(crate) struct Presenting {
    seq: u64,
    is_told: Cell<bool>,
}

impl Presenting {
    fn new(seq: u64) -> Self {
        Presenting { seq, is_told: Cell::new(false) }
    }

    /// A window of an app shows it. The others are not waited for: one that is wholly covered is given
    /// no frame until it is seen again.
    fn is_shown(&self) {
        if !self.is_told.replace(true) {
            emit(Event::Presented { seq: self.seq, ms: now_ms() });
        }
    }
}

impl Drop for Presenting {
    fn drop(&mut self) {
        self.is_shown();
    }
}

/// The app waits for one window to show it as this batch made it (`Op::PresentedIn`). Told once: by a
/// frame of that window's own, or that there was none, when the window goes before.
struct ShownIn {
    node: NodeId,
    ask: u64,
    is_shown: Cell<bool>,
}

impl ShownIn {
    fn waits(self, tx: &mut Tx) {
        tx.after_presented(move |h: &mut Host, outcome, tx: &mut Tx| match outcome {
            // The window was hidden, or its surface was lost: the next frame that it shows.
            rune::PresentedOutcome::Discarded if h.tree().nodes.contains_key(&self.node) => self.waits(tx),
            rune::PresentedOutcome::Discarded => {}
            // It may draw another root by now.
            rune::PresentedOutcome::Presented(_) => self.is_shown.set(h.tree().root_of(self.node).is_some_and(|root| h.draws(root))),
        });
    }
}

impl Drop for ShownIn {
    fn drop(&mut self) {
        emit(Event::PresentedIn { ask: self.ask, shown: self.is_shown.get() });
    }
}

/// What a batch that was applied to the tree leaves to the states that draw it.
pub(crate) struct Left {
    /// In order, those of a root.
    pub effects: Vec<(Place, Effect)>,
    /// The roots whose content changed.
    pub touched: Vec<NodeId>,
    pub gone: Rc<Gone>,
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
            Effect::PresentedIn(_, ask) => emit(Event::PresentedIn { ask, shown: false }),
            _ => {}
        }
    }
}

impl Program {
    pub fn tree(&self) -> Ref<'_, Tree> {
        self.tree.borrow()
    }

    /// Applies a batch's operations to the tree, once, whichever roots they touch.
    pub(crate) fn apply(&self, ops: Vec<Op>) {
        let mut tree = self.tree.borrow_mut();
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
        let warnings = tree.take_warnings();
        let lost = crate::own_drag::lost(&tree);
        drop(tree);
        if let Some(event) = lost {
            emit(event);
        }
        for message in problems {
            emit(Event::Error { message });
        }
        for message in warnings {
            eprintln!("kit: {message}");
        }
    }

    /// What the backend does for the operations applied, in order: what is the program's, and what is
    /// of a root.
    pub(crate) fn take_effects(&self) -> (Vec<Effect>, Vec<(Place, Effect)>) {
        let effects = self.tree.borrow_mut().take_effects_by_root();
        let (of_roots, programs): (Vec<_>, Vec<_>) = effects.into_iter().partition(|(place, _)| *place != Place::Program);
        (programs.into_iter().map(|(_, effect)| effect).collect(), of_roots)
    }

    /// Deletes a window that the interface has taken out of the tree ([`Tree::left`]).
    pub(crate) fn let_go(&self, window: NodeId) {
        self.tree.borrow_mut().let_go(window);
    }

    /// Notes what a batch says of the app's one window beside the tree.
    fn hear(&self, b: &Batch) {
        let (loading, controls, content_size, min_size, first_size) = (b.loading, b.controls, b.content_size, b.min_size, b.first_size);
        if loading.is_none() && controls.is_none() && content_size.is_none() && min_size.is_none() && first_size.is_none() {
            return;
        }
        let mut said = self.said.borrow_mut();
        let w = said.get_or_insert_default();
        w.loading = loading.unwrap_or(w.loading);
        if let Some(c) = controls {
            (w.closable, w.minimizable) = (c.closable, c.minimizable);
        }
        if let Some(size) = content_size {
            (w.content_size, w.tells_late_size) = (size, b.tells_late_size);
        }
        w.min_size = min_size.unwrap_or(w.min_size);
        w.first_size = first_size.unwrap_or(w.first_size);
    }
}

#[derive(Default)]
pub struct Host {
    pub program: Rc<Program>,
    /// The root of the tree this state draws: a shell surface's node, a window's, [`ROOT`] for the
    /// one window of an app that has no node for it, or [`NOWHERE`] (kit_core's `Tree::drawn_in`).
    pub root: NodeId,
    /// Which of the program's states this is.
    pub(crate) slot: Slot,
    /// The scroll areas the app has on their way by themselves (`Effect::Fling`), by their keys,
    /// and their speeds.
    pub(crate) flinging: HashMap<String, f32>,
    /// Rune's editor for each text input: the text, caret, selection and composition.
    pub editors: HashMap<NodeId, TextEdit>,
    /// The inputs whose initial selection (`initial_selection`, T639) is not spent: set on the
    /// editor when it is made, and again when the app replaces the text, until the input first
    /// takes the focus (view.rs).
    pub initial_selections: HashSet<NodeId>,
    /// Each input's anchor, focus and edit count when its caret was last looked at (caret.rs).
    pub(crate) carets: RefCell<HashMap<NodeId, (usize, usize, u64)>>,
    /// The place in its text that each new multi-line input is to open at, until it has (place.rs).
    pub(crate) text_places: HashMap<NodeId, (usize, f32)>,
    /// What was last at the top of each input that tells of it (place.rs).
    pub(crate) tops: RefCell<HashMap<NodeId, Option<TextTop>>>,
    /// What each document's lines were when the app was last told its text (document.rs).
    pub(crate) told_blocks: RefCell<HashMap<NodeId, Vec<rune::Block>>>,
    /// Texts the app inserts at an input's caret and that are not in it yet (`insert_waiting`).
    pub(crate) waiting_inserts: Vec<(NodeId, String)>,
    /// The input with the focus, for the edits asked of it from outside it (field_edits.rs).
    pub(crate) field_edits: FieldEdits,
    pub(crate) built: Cell<u64>,
    /// The accent its last view was built in ([`kit_core::accent::key`]).
    pub(crate) accent: Cell<u32>,
    /// What it keeps for Reduce Motion (motion_reduced.rs).
    pub(crate) motion: crate::motion_reduced::State,
    /// What lands in a frame that moves (at_once.rs).
    pub(crate) at_once: crate::at_once::State,
    /// The window is not the active one, for `inactive:` (activation.rs).
    pub window_inactive: bool,
    /// The display server's own word on whether the window is the active one, once it has given
    /// it (Wayland windows); None where it never does, and the look follows the keyboard.
    pub window_activated: Option<bool>,
    /// Whether the window has the keyboard now, as the renderer said it last: at once, ahead of
    /// what it queues for the window's next frame (activation.rs). None before it has said.
    pub has_keyboard: Option<bool>,
    /// The window was active or had the keyboard since it was last left: only then does leaving
    /// it close the open overlays (`overlay::window_left`), never in a window that starts behind.
    pub window_in_use: bool,
    /// What the node in the window was told of it (signals.rs).
    pub(crate) signals: crate::signals::Signals,
    /// What the app calls the window, as the renderer was last told. None: by the app's name.
    pub title: Option<String>,
    /// The other program's window that it belongs to, and whether it holds that one, as the
    /// renderer was last told.
    pub belongs: (Option<String>, bool),
    /// It was given one, and how that went is not read yet.
    pub(crate) awaits_parent: Cell<bool>,
    /// The environment of the last view run, for the review requests.
    pub env: Cell<Option<Env>>,
    /// The pixels a point of the view being built, or built last.
    pub(crate) scale: Cell<f32>,
}

/// What a state keeps of its text inputs.
pub(crate) struct Inputs {
    editors: HashMap<NodeId, TextEdit>,
    initial_selections: HashSet<NodeId>,
    carets: HashMap<NodeId, (usize, usize, u64)>,
    waiting_inserts: Vec<(NodeId, String)>,
}

impl Drop for Inputs {
    /// A password that no state took is wiped with its editor, wherever that was left: nothing is held of it
    /// any more.
    fn drop(&mut self) {
        for (id, _) in self.editors.iter().filter(|(_, e)| !e.text.is_empty()) {
            crate::password::let_go(*id);
        }
    }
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

    /// A state of the same program, for the window `slot`, which draws nothing yet.
    pub(crate) fn of_window(program: &Rc<Program>, slot: Slot) -> Host {
        Host { program: program.clone(), slot, root: NOWHERE, ..Host::default() }
    }

    /// The element at the top of the tree that this state draws, for the events that name it.
    pub(crate) fn node(&self) -> Option<NodeId> {
        (self.root != ROOT && self.root != NOWHERE).then_some(self.root)
    }

    /// Whether what is in `root` is drawn by this state: by one that draws all of the tree,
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

    /// Leaves them to the surface `to`. One that is gone would never take them.
    pub(crate) fn give_inputs_to(&mut self, to: Slot) {
        let given = Share { inputs: vec![self.give_inputs()], is_changed: true, ..Share::default() };
        if let Some(d) = drawers::of_slot(to) {
            self.program.shares.borrow_mut().entry(to).or_default().add(given);
            drawers::take_share(&d);
        }
    }

    /// Takes what another state kept of the inputs that this one now draws.
    pub(crate) fn take_inputs(&mut self, mut inputs: Inputs) {
        // Spent there: not for the field's first focus here.
        self.initial_selections.retain(|id| !inputs.editors.contains_key(id) || inputs.initial_selections.contains(id));
        // The app may have given it another text meanwhile, which the new editor has, or emptied a
        // password, which is not held then.
        let is_as_it_was = |id: &NodeId, edit: &TextEdit| match self.tree().inputs.get(id) {
            Some(i) if i.password.is_some() => crate::password::is_held(*id),
            Some(i) => i.value == edit.text,
            None => false,
        };
        let taken: Vec<_> = inputs.editors.extract_if(|id, edit| self.editors.contains_key(id) && is_as_it_was(id, edit)).collect();
        self.editors.extend(taken);
        let is_ours = |id: &NodeId| self.editors.contains_key(id);
        self.carets.borrow_mut().extend(inputs.carets.drain().filter(|(id, _)| is_ours(id)));
        self.waiting_inserts.splice(0..0, inputs.waiting_inserts.drain(..).filter(|(id, _)| is_ours(id)));
    }

    /// Does what the batches left this state to do. Whether its view must run again.
    pub(crate) fn take_share(&mut self, tx: &mut Tx) -> bool {
        if self.is_share_held() {
            return false;
        }
        let Some(share) = self.program.shares.borrow_mut().remove(&self.slot) else { return false };
        if let Some(to) = share.gives_inputs_to {
            self.give_inputs_to(to);
        }
        if let Some(root) = share.root {
            self.draw(root);
        }
        let draws_others = share.root.is_some() || !share.inputs.is_empty();
        for inputs in share.inputs {
            self.take_inputs(inputs);
        }
        if draws_others {
            crate::password::tell(self, None, false);
        }
        // Drawn even if nothing in it changed: it is waited for.
        let is_awaited = share.effects.iter().any(|e| matches!(e, Effect::PresentedIn(..)));
        let comes_to_rest = share.effects.contains(&Effect::Rest);
        self.carry_out(share.effects, &share.gone, tx);
        match share.closes {
            Some(Drawer::Surface(o)) => {
                #[cfg(feature = "overlay-surfaces")]
                crate::popups::surface_closing(self);
                crate::material::forget(self.slot);
                crate::capture::forget(self.slot);
                #[cfg(target_os = "linux")]
                crate::window_pictures::forget(self.slot);
                o.close();
                return false;
            }
            Some(Drawer::Window(_)) => {
                crate::windows::close(self.slot);
                return false;
            }
            None => {}
        }
        if share.is_changed {
            // Before the frame that draws it: the material may move (material.rs).
            crate::material::layout_may_change(self.slot);
        }
        // Rune animates a commit only when input in the window caused it, or when asked; a batch from
        // the interface is neither, so it says. What then moves is each element's own choice
        // (motion.rs). Unmarked batches stay instant, as Rune treats them; what they changed in a frame
        // that another one marks is told so by itself (at_once.rs).
        // One that comes to rest lands as a whole (`Effect::Rest`), whatever else is in it.
        if share.is_animated && !comes_to_rest {
            tx.animated();
            self.motion.was_asked.set(true);
        }
        for presenting in share.presenting {
            tx.after_presented(move |_h: &mut Host, outcome, _tx: &mut Tx| {
                if !crate::shell::active() && !matches!(outcome, rune::PresentedOutcome::Discarded) {
                    presenting.is_shown();
                }
            });
        }
        // A surface has no more to heed than what judges its inputs (signals.rs).
        if crate::shell::active() && self.tree().has_content(self.root) {
            crate::signals::has_content(self, tx);
        }
        let is_drawn_again = !crate::shell::active() && crate::windows::heed(self, tx);
        share.is_changed || is_drawn_again || is_awaited || comes_to_rest
    }

    /// In the behaviour checks' build only: while the file that KIT_TEST_HOLD_SHARES names is there, no
    /// further window takes its share, and nothing waits for it to: what a batch left for that window is
    /// late, and the other windows go on. The first batch after the file is gone takes it all.
    fn is_share_held(&self) -> bool {
        #[cfg(feature = "test-hooks")]
        if self.slot != OWN_WINDOW && std::env::var_os("KIT_TEST_HOLD_SHARES").is_some_and(|file| std::path::Path::new(&file).exists()) {
            return true;
        }
        false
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
            self.tell_text(id);
        }
        is_changed
    }

    /// Tells the app an input's text, which its editor has just changed.
    pub(crate) fn tell_text(&mut self, id: NodeId) {
        if self.is_password(id) {
            return crate::password::edited(self, id);
        }
        let document = self.tree().inputs.get(&id).filter(|i| i.document).map(|i| i.value.clone());
        let Some(e) = self.editors.get_mut(&id) else { return };
        let v = match document {
            Some(before) => crate::document::read(e, &before),
            None => e.text.clone(),
        };
        if e.has_title_line() {
            self.told_blocks.get_mut().insert(id, e.blocks().to_vec());
        }
        self.tell_input(id, v);
    }

    /// Tells the app that an input has the text `v` now.
    pub(crate) fn tell_input(&self, id: NodeId, v: String) {
        let seq = self.tree_mut().input_edited(id, &v);
        if let Some(seq) = seq {
            emit(Event::Input { id, v, seq })
        }
    }

    /// An input's initial selection set on its editor, while it is not spent (T639): the range
    /// the app gave, as a byte range of the text the editor holds now (kit_core's
    /// `InitialSelection::byte_range`: clamped, whole graphemes).
    fn select_initially(&mut self, id: NodeId) {
        if !self.initial_selections.contains(&id) {
            return;
        }
        let Some(sel) = self.tree().nodes.get(&id).and_then(|n| n.props.initial_selection) else { return };
        if let (Some(i), Some(e)) = (self.program.tree().inputs.get(&id), self.editors.get_mut(&id)) {
            let (start, end) = if i.document {
                let (start, end) = sel.byte_range(&i.value);
                (text_offset(&i.value, start), text_offset(&i.value, end))
            } else {
                sel.byte_range(&e.text)
            };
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
        crate::arc::forget_deleted(gone);
        crate::template::forget_deleted(gone);
        crate::rows::forget_deleted(gone);
        crate::draggable::forget_deleted(gone);
        crate::swipe::forget_deleted(gone);
        crate::reorder::forget_deleted(gone);
        crate::zoom_view::forget_deleted(gone);
        crate::display_scale::forget_deleted(gone);
        crate::terminal::forget_deleted(gone);
        crate::motion_reduced::forget_deleted(&mut self.program.moving.borrow_mut(), gone);
        let mut sh = shared();
        for id in gone {
            sh.scrolls.remove(id);
            sh.windows.remove(id);
            if let Some(name) = sh.strips.remove(id) {
                for value in [format!("{name}.above"), format!("{name}.below"), name] {
                    sh.values.remove(&value);
                }
            }
            sh.erasers.remove(id);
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

    /// Applies a batch, and leaves what it asks to the states that draw its roots. Whether the app's
    /// own window is to be drawn again.
    pub fn apply_batch(&mut self, b: Batch, landing: &Rc<Landing>, tx: &mut Tx) -> bool {
        let t0 = Instant::now();
        let n = b.ops.len() as u64;
        self.program.hear(&b);
        let had_nodes = !self.tree().nodes.is_empty();
        let is_animated = b.is_moving();
        {
            let mut tree = self.program.tree.borrow_mut();
            tree.animate(b.animate);
            // What an area held before the batch says whether bringing into view moves there.
            if b.ops.iter().any(|op| matches!(op, Op::Show { .. } | Op::Reveal { .. })) {
                tree.note_standing();
            }
        }
        // Before the frame that first draws code, which the handler's end sees to.
        if let Some((sans, mono)) = crate::code_font::first_in(&b.ops) {
            tx.set_font_families(sans, mono);
        }
        self.program.apply(b.ops);
        // Which window draws what from here on, before what is asked of each: those that close at once
        // are deleted from the tree by it.
        let moves = (!crate::shell::active()).then(|| crate::windows::place_all(&self.program));
        if had_nodes && self.tree().nodes.is_empty() && !crate::windows::is_any_open() {
            crate::closing::tree_emptied();
        }
        let (programs, effects) = self.program.take_effects();
        let mut handed = Vec::new();
        for effect in programs {
            match effect {
                // Asked of the surfaces once each has its share.
                Effect::Handed(ask) => handed.push(ask),
                effect => self.effect(effect, tx),
            }
        }
        let (touched, gone) = {
            let mut tree = self.program.tree.borrow_mut();
            (tree.take_touched(), Rc::new(tree.take_gone()))
        };
        let left = Left { effects, touched, gone, is_animated, landing: landing.clone(), presenting: b.notify.then(|| Rc::new(Presenting::new(b.seq))) };
        let is_drawn_again = if let Some(moves) = moves {
            crate::windows::after_batch(self, left, moves);
            #[cfg(target_os = "linux")]
            crate::menu_address::after_batch(self);
            self.take_share(tx)
        } else {
            crate::shell::after_batch(&self.program, left);
            false
        };
        handed.into_iter().for_each(crate::shell::tell_once_handed);
        let us = t0.elapsed().as_secs_f64() * 1e6;
        let mut s = STATS.lock().unwrap();
        s.batches += 1;
        s.ops += n;
        s.apply_us += us;
        s.last_apply_us = us;
        s.last_ops = n;
        is_drawn_again
    }

    /// Whether the app follows the size of something this state draws (view_size.rs).
    pub(crate) fn follows_a_size(&self) -> bool {
        let tree = self.tree();
        tree.nodes.iter().any(|(id, n)| n.props.follows_size && tree.root_of(*id).is_some_and(|root| self.draws(root)))
    }

    /// Does what the batches asked of the backend, in the root that holds the elements: the focus, the
    /// scrolling and the editors are each root's own. `gone`: what they deleted and made.
    fn carry_out(&mut self, effects: Vec<Effect>, gone: &[Rc<Gone>], tx: &mut Tx) {
        // A field that asks for the focus (`autoFocus`) takes it as it appears, as a web page's
        // does, when nothing in the window has the focus and the app moves none in these batches
        // (the first such field that is still there), unless it is inside an element that ignores
        // focus at start (a preview, `ignoresAutoFocus`). The renderer's own `autofocus` acts
        // only when a modal opens; a window's first field would otherwise wait for a click (T353).
        // A focusable element that asks (a list, the panel a window starts in) follows the same
        // rule (T094).
        let mut asks_focus: Option<NodeId> = None;
        let mut moves_focus = false;
        // The focus on a control that these batches removed is on nothing.
        let said = tx.focused();
        let focused = said.filter(|key| !self.is_removed(key, gone));
        if let (Some(key), None) = (said, focused) {
            self.lost_keyboard(key);
        }
        // What has the keyboard keeps it when this batch switched it off (field_edits.rs). A move of
        // the focus that the batch asks for comes after, and takes it away as any move does.
        self.keeps_keyboard(focused);
        let is_free = focused.is_none();
        for fx in effects {
            // What is for a node in a popup of its own is done there (popups.rs).
            #[cfg(feature = "overlay-surfaces")]
            let Some(fx) = crate::popups::route(self, fx) else { continue };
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
        if !moves_focus && is_free && let Some(key) = asks_focus.and_then(|id| self.key(id)) {
            // Once the field is shown: a window that is not drawing yet, or a field that comes
            // in with its motion, takes it when it does.
            tx.focus_when_shown(key, false);
        }
    }

    /// Whether the control keyed `key` before these batches is one that they removed. A control is
    /// its node and not its key: a new one under the same key (the next page's button, with the
    /// same `testID`) is another control.
    fn is_removed(&self, key: &str, gone: &[Rc<Gone>]) -> bool {
        gone.iter().any(|g| g.keys.contains(key))
            && !self.tree().nodes.iter().any(|(id, n)| n.key == key && !gone.iter().any(|g| g.made.contains(id)))
    }

    /// The keys of the scroll areas and lists around the element keyed `key`.
    fn areas_around(&self, key: &str) -> Vec<String> {
        let tree = self.tree();
        let mut areas = Vec::new();
        let Some(mut at) = tree.nodes.values().find(|n| n.key == key).map(|n| n.parent) else {
            return areas;
        };
        while let Some(n) = tree.nodes.get(&at) {
            if matches!(n.kind, Kind::Scroll | Kind::VList | Kind::TList) {
                areas.push(n.key.clone());
            }
            if at == ROOT || n.parent == at {
                break;
            }
            at = n.parent;
        }
        areas
    }

    /// A node's key, while it is in the tree.
    pub(crate) fn key(&self, id: NodeId) -> Option<String> {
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

    pub(crate) fn is_password(&self, id: NodeId) -> bool {
        self.tree().inputs.get(&id).is_some_and(|i| i.password.is_some())
    }

    /// An editor for a text input, with its text and its initial selection.
    fn make_editor(&mut self, id: NodeId) {
        if let Some(i) = self.program.tree().inputs.get(&id) {
            let mut edit = TextEdit::new(&i.value);
            edit.set_single_line(!i.multiline);
            edit.set_secure(i.secure);
            edit.set_revealed(i.revealed);
            if i.document {
                crate::document::fill(&mut edit, &i.value);
            }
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
        self.text_places.remove(&id);
        self.tops.get_mut().remove(&id);
        self.told_blocks.get_mut().remove(&id);
        if let Some(e) = self.editors.remove(&id) {
            crate::autocorrect::set_correcting(e.model_id(), false);
        }
    }

    fn forget_input(&mut self, id: NodeId) {
        let mut sh = shared();
        sh.carets.remove(&id);
        sh.caret_rects.remove(&id);
        drop(sh);
        self.drop_editor(id);
        crate::password::gone(self, id);
    }

    /// The window this state drew has gone before the app took its content away: no batch will tell it
    /// that its text inputs went.
    pub(crate) fn forget_inputs(&mut self) {
        self.editors.keys().copied().collect::<Vec<_>>().into_iter().for_each(|id| self.forget_input(id));
    }

    /// Scrolls the area `key` on by itself at this speed, in points a second (positive: further
    /// from its start), to that end; 0 stops it. A menu's list that was on its way stops on a row.
    fn fling(&mut self, key: String, speed: f32, tx: &mut Tx) {
        // The fling's velocity is the content's, so it is the offset's turned round.
        if speed != 0.0 {
            self.flinging.insert(key.clone(), speed);
            // So small a deceleration that the speed stays as asked for as long as any menu is long.
            // Nothing moves by itself under the fingers: it starts when they lift.
            let steady = rune::ScrollFling::deceleration(0.01).keep_under_reduced_motion(true).without_snap().after_lift();
            return tx.fling_with(key, [0.0, -speed], steady);
        }
        let was = self.flinging.remove(&key);
        let row = self.tree().nodes.values().find(|n| n.key == key).and_then(|n| n.props.end_strips);
        match (was, row) {
            // A deceleration that would rest half a row on: the list snaps to the row that way, and
            // keeps its speed into it (`snap_on_glide`).
            (Some(was), Some(row)) => {
                // With two fingers on the pad that scroll never ran: nothing is left to stop.
                let stop = rune::ScrollFling::deceleration(was * was / row).keep_under_reduced_motion(true).unless_held();
                tx.fling_with(key, [0.0, -was], stop)
            }
            _ => tx.stop_scroll(key),
        }
    }

    pub(crate) fn effect(&mut self, fx: Effect, tx: &mut Tx) {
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
            Effect::ZoomTo(id, zoom, about) => crate::zoom_view::command(id, zoom, about, tx),
            Effect::ZoomMove(id, x, y, animated) => crate::zoom_view::move_to(id, x, y, animated, tx),
            Effect::InsertText(id, text) => {
                self.waiting_inserts.push((id, text));
                self.insert_waiting();
            }
            Effect::Edit(id, edit) => self.edit_field(id, edit, tx),
            Effect::ClearPassword(id) => {
                crate::password::clear(self, id, false);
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
            // A place shown, in the frame that draws this batch (a list built already scrolled, or
            // moved with its new rows), or moved to (moves.rs): a row by its virtual slot's key,
            // centred unless it is already in view.
            Effect::Show(key, id, place, moves) => {
                let moves = crate::moves::may_move(moves);
                match place {
                    // Its first and last edge along the way it scrolls: up and down, unless it
                    // scrolls sideways only (an end past the content is held to it).
                    kit_core::props::ScrollPlace::Start if moves && self.is_sideways(id) => crate::moves::to(tx, key, 0.0, f32::NAN),
                    kit_core::props::ScrollPlace::End if moves && self.is_sideways(id) => crate::moves::to(tx, key, f32::MAX, f32::NAN),
                    kit_core::props::ScrollPlace::Start if moves => crate::moves::to(tx, self.scroller(key, id), f32::NAN, 0.0),
                    kit_core::props::ScrollPlace::End if moves => crate::moves::to(tx, self.scroller(key, id), f32::NAN, f32::MAX),
                    kit_core::props::ScrollPlace::Offset(ScrollOffset::Along(x)) if moves && self.is_sideways(id) => crate::moves::to(tx, key, x, f32::NAN),
                    kit_core::props::ScrollPlace::Offset(ScrollOffset::Along(y)) if moves => crate::moves::to(tx, self.scroller(key, id), f32::NAN, y),
                    kit_core::props::ScrollPlace::Offset(ScrollOffset::Both { x, y }) if moves => crate::moves::to(tx, self.scroller(key, id), x, y),
                    kit_core::props::ScrollPlace::Start if self.is_sideways(id) => tx.scroll_to_x(key, 0.0),
                    kit_core::props::ScrollPlace::End if self.is_sideways(id) => tx.scroll_to_x(key, f32::MAX),
                    kit_core::props::ScrollPlace::Start => tx.scroll_to_y(self.scroller(key, id), 0.0),
                    kit_core::props::ScrollPlace::End => tx.scroll_to_bottom_instant(self.scroller(key, id)),
                    kit_core::props::ScrollPlace::Offset(ScrollOffset::Along(x)) if self.is_sideways(id) => tx.scroll_to_x(key, x),
                    kit_core::props::ScrollPlace::Offset(ScrollOffset::Along(y)) => tx.scroll_to_y(self.scroller(key, id), y),
                    // By the call that leaves out a way the area does not scroll: `scroll_to_x` and
                    // `scroll_to_y` move the nearest area around it that does.
                    kit_core::props::ScrollPlace::Offset(ScrollOffset::Both { x, y }) => tx.scroll_to_with(self.scroller(key, id), x, y, Spring::NONE),
                    kit_core::props::ScrollPlace::Row(k) => {
                        let row = crate::template::record_key(self, id, &k);
                        if moves {
                            crate::moves::to_middle(tx, key, row);
                        } else {
                            tx.scroll_center_unless_visible_in_instant(key, row);
                        }
                    }
                    // The smallest move.
                    // A place in a new input's text is found once it is laid out (place.rs). Until
                    // then it is at its start, not where one of the same key was left.
                    kit_core::props::ScrollPlace::Line { at, into } => {
                        self.text_places.insert(id, (at, into));
                        tx.scroll_to_y(self.scroller(key, id), 0.0);
                    }
                    kit_core::props::ScrollPlace::Visible(k) => {
                        let row = crate::template::record_key(self, id, &k);
                        if moves {
                            let around = self.areas_around(&key);
                            crate::moves::into_view(tx, Some(key), row, around);
                        } else {
                            tx.scroll_into_view_in(key, row);
                        }
                    }
                    // The row's top at the list's, wherever the list was: from the rows as laid out
                    // in this commit, one not built yet included (the renderer builds it and places
                    // it again). Always at once.
                    kit_core::props::ScrollPlace::Top { key: k, inset } => {
                        let below = inset.unwrap_or_else(|| self.start_fade(id));
                        tx.scroll_key_to(crate::template::record_key(self, id, &k), below)
                    }
                }
            }
            // Any element, in the nearest scroll areas around it, both ways.
            Effect::Reveal(key, moves) => {
                if crate::moves::may_move(moves) {
                    let around = self.areas_around(&key);
                    crate::moves::into_view(tx, None, key, around);
                } else {
                    tx.scroll_into_view(key);
                }
            }
            Effect::Say(_, words) => tx.announce(words, rune::LiveRegion::Polite),
            Effect::Fling(key, speed) => self.fling(key, speed, tx),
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
                let is_inside = |key: &str| h.tree().find_key_in(h.root, key).is_some_and(|f| h.tree().is_inside(f, id));
                let e = elements.iter().find(|e| e.focused && e.key.as_deref().is_some_and(is_inside));
                emit(Event::FocusPlace { ask, rect: e.map(|e| e.rect), visible: e.map(|e| e.visible) });
            }),
            Effect::PresentedIn(id, ask) if !self.tree().nodes.contains_key(&id) => emit(Event::PresentedIn { ask, shown: false }),
            Effect::PresentedIn(node, ask) => ShownIn { node, ask, is_shown: Cell::new(false) }.waits(tx),
            Effect::InputCreated(id) => self.make_editor(id),
            Effect::InputReplaced(id) => {
                if let (Some(i), Some(e)) = (self.program.tree().inputs.get(&id), self.editors.get_mut(&id)) {
                    if i.document {
                        crate::document::fill(e, &i.value);
                    } else {
                        e.replace_text(&i.value);
                    }
                    // The edit count is unchanged, and the caret may be at the same byte.
                    self.carets.get_mut().remove(&id);
                    self.told_blocks.get_mut().remove(&id);
                }
                self.select_initially(id);
            }
            Effect::InputConfigured(id) => {
                if let (Some(i), Some(e)) = (self.program.tree().inputs.get(&id), self.editors.get_mut(&id)) {
                    e.set_secure(i.secure);
                    e.set_revealed(i.revealed);
                    e.set_single_line(!i.multiline);
                    if i.document != e.has_title_line() {
                        e.set_title_line(i.document);
                        e.set_blocks(Vec::new());
                        if i.document {
                            crate::document::fill(e, &i.value);
                        }
                    }
                }
            }
            Effect::InputRemoved(id) => self.forget_input(id),
            // Before the view builds what is bound to the value it drives.
            Effect::Draggable(id) => crate::draggable::declared(id, self.tree().nodes.get(&id).map(|n| &**n)),
            Effect::Deleted(gone) => {
                self.program.overlays.borrow_mut().deleted(&gone);
                self.forget_deleted(&gone)
            }
            // Taken above, with the batch's other askers.
            Effect::AutoFocusCreated(_) => {}
            // Asked once each surface has its share (`apply_batch`).
            Effect::Handed(_) => {}
            // Of the whole frame that draws it. A list stays where it was scrolled to.
            Effect::Rest => {
                tx.settle_keep_scroll();
                self.motion.was_asked.set(false);
            }
            // What is bound to the value follows in this frame, laid out again with no view run
            // (a table's column widths during a resize, bound by every row).
            Effect::Value(name, v) => shared().set_value(&name, v, true),
        }
    }
}

#[cfg(test)]
mod tests {
    use std::sync::{Arc, Mutex};

    use rune::{Key, KeyEvent, Mods, Runtime};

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
        let came_to = |batch: &str| {
            host.program.apply(ops(batch));
            let (programs, effects) = host.program.take_effects();
            (programs, effects, host.program.tree.borrow_mut().take_touched())
        };
        assert_eq!(came_to(r#"[["c",1,"input",{}],["a",0,1,0]]"#), (vec![], vec![(Place::Root(ROOT), Effect::InputCreated(1))], vec![ROOT]));
        // What was in it is gone for the whole program.
        assert_eq!(came_to(r#"[["d",0,1]]"#).0, vec![Effect::Deleted(vec![1])]);
        assert_eq!(came_to(TWO), (vec![], vec![(Place::Root(1), Effect::InputCreated(2)), (Place::Root(3), Effect::InputCreated(4))], vec![1, 3]));
    }

    #[test]
    fn a_window_has_the_editors_of_its_node_once_it_draws_it() {
        let app = Host::default();
        app.program.apply(ops(
            r#"[["c",1,"window",{}],["c",2,"input",{}],["a",1,2,0],["a",0,1,0],["c",3,"window",{}],["c",4,"input",{}],["a",3,4,0],["a",0,3,0]]"#,
        ));
        let has = |h: &Host| h.editors.keys().copied().collect::<Vec<_>>();
        let mut second = Host::of_window(&app.program, 1);
        assert_eq!((has(&second), second.node(), second.draws(3)), (vec![], None, false));
        second.draw(3);
        assert_eq!((has(&second), second.node(), second.draws(3), second.draws(1)), (vec![4], Some(3), true, false));
        // Closed: it draws nothing again, and keeps nothing of what was typed.
        second.draw(NOWHERE);
        assert_eq!((has(&second), second.node()), (vec![], None));
        // The person closes it: the app takes its content away once the window has gone.
        second.draw(3);
        shared().carets.insert(4, (0, 0));
        second.forget_inputs();
        assert!(second.editors.is_empty() && !shared().carets.contains_key(&4));
        // The one window of an app that has no node for it draws everything, and names none.
        let mut own = Host { program: app.program.clone(), ..Host::default() };
        own.draw(ROOT);
        assert_eq!((has(&own).len(), own.node(), own.draws(3)), (2, None, true));
    }

    #[test]
    fn what_an_older_interface_says_of_the_window_beside_the_tree() {
        let host = Host::default();
        let hear = |json: &str| host.program.hear(&kit_core::protocol::decode_batch(json).unwrap());
        hear(r#"{"ops":[]}"#);
        assert_eq!(*host.program.said.borrow(), None);
        hear(r#"{"ops":[],"loading":true,"min_size":{"width":300,"height":200},"controls":{"closable":false,"minimizable":true}}"#);
        hear(r#"{"ops":[],"loading":false,"content_size":{"width":640,"height":480}}"#);
        let said = host.program.said.borrow().clone().unwrap();
        assert_eq!((said.loading, said.closable, said.minimizable, said.min_size), (false, false, true, Some((300.0, 200.0))));
        assert_eq!(said.content_size.map(|c| (c.width, c.height)), Some((640.0, 480.0)));
        hear(r#"{"ops":[],"min_size":null}"#);
        assert_eq!(host.program.said.borrow().as_ref().unwrap().min_size, None);
    }

    const SIZE: (f32, f32) = (300.0, 200.0);

    /// A batch as the app's own window carries it out, without the table of windows, which needs a
    /// running app.
    fn arrive(rt: &mut Runtime<Host>, batch: &str) {
        let batch = ops(batch);
        rt.update(move |h, tx| {
            h.program.apply(batch);
            let effects = h.program.take_effects().1.into_iter().map(|(_, effect)| effect).collect();
            let gone = Rc::new(h.program.tree.borrow_mut().take_gone());
            h.carry_out(effects, &[gone], tx);
        });
    }

    /// A frame, and what the app does once one is drawn.
    fn draw(rt: &mut Runtime<Host>, at: f64) {
        rt.frame(at);
        crate::field_edits::frame_drawn(&rt.state);
    }

    fn tab(rt: &mut Runtime<Host>, at: f64) {
        rt.key(KeyEvent { key: Key::Tab, mods: Mods::default() });
        draw(rt, at);
    }

    fn focused(rt: &mut Runtime<Host>) -> String {
        let seen = Arc::new(Mutex::new(String::new()));
        let told = seen.clone();
        rt.update(move |_, tx| *told.lock().unwrap() = tx.focused().unwrap_or("").to_owned());
        let seen = seen.lock().unwrap();
        seen.clone()
    }

    /// A page with one button, which has the keyboard.
    fn first_page() -> Runtime<Host> {
        let spec = rune::AppSpec::<Host>::new("kept", SIZE, Host::default, crate::view::view);
        let mut rt = rune::App::new(spec).presence_opt_in(true).headless_runtime(SIZE, rune::Env::new(false, 1.0));
        arrive(&mut rt, r#"[["c",1,"view",{}],["c",2,"view",{"id":"first"}],["c",3,"view",{"id":"next","focusable":true,"tw":{"w":100,"h":20}}],["a",2,3,0],["a",1,2,0],["a",0,1,0]]"#);
        draw(&mut rt, 0.0);
        // A window that never had the keyboard gives it to nothing.
        rt.window_focus(true);
        arrive(&mut rt, r#"[["f",3]]"#);
        draw(&mut rt, 0.1);
        assert_eq!(focused(&mut rt), "next");
        rt
    }

    /// T3113: the next page's button has the testID of the one that had the keyboard and is
    /// switched off from the start. A second batch comes before a frame is drawn, while the
    /// renderer still says that testID: the button has not had the keyboard and is no Tab stop.
    #[test]
    fn the_next_pages_switched_off_button_is_not_the_one_that_had_the_keyboard() {
        rune::credentials::scoped_headless(|| {
            let mut rt = first_page();
            arrive(&mut rt, r#"[["d",1,2],["c",4,"view",{"id":"second"}],["c",5,"view",{"id":"back","focusable":true,"tw":{"w":100,"h":20}}],["c",6,"view",{"id":"next","focusable":false,"disabled":true,"tw":{"w":100,"h":20}}],["c",7,"view",{"id":"last","focusable":true,"tw":{"w":100,"h":20}}],["a",4,5,0],["a",4,6,0],["a",4,7,0],["a",1,4,0]]"#);
            arrive(&mut rt, r#"[["f",5]]"#);
            draw(&mut rt, 0.2);
            assert_eq!(focused(&mut rt), "back");
            tab(&mut rt, 0.3);
            assert_eq!(focused(&mut rt), "last");
        });
    }

    /// A button switched off under the keyboard keeps it (T1886), through a batch that follows
    /// before a frame, until the app moves it: then it is switched off like any other.
    #[test]
    fn a_button_switched_off_under_the_keyboard_keeps_it_until_it_is_moved() {
        rune::credentials::scoped_headless(|| {
            let mut rt = first_page();
            arrive(&mut rt, r#"[["c",5,"view",{"id":"back","focusable":true,"tw":{"w":100,"h":20}}],["a",2,5,0]]"#);
            draw(&mut rt, 0.2);
            arrive(&mut rt, r#"[["u",3,{"focusable":false,"disabled":true,"tw":{"w":100,"h":20}}]]"#);
            arrive(&mut rt, r#"[["c",8,"text",{"text":"more"}],["a",2,8,0]]"#);
            draw(&mut rt, 0.3);
            assert_eq!(focused(&mut rt), "next");
            arrive(&mut rt, r#"[["f",5]]"#);
            draw(&mut rt, 0.4);
            assert_eq!(focused(&mut rt), "back");
            tab(&mut rt, 0.5);
            assert_eq!(focused(&mut rt), "back", "the switched-off button is no stop: back is the only one");
        });
    }
}
