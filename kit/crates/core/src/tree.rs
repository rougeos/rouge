//! The retained tree: a flat store of nodes by id, changed by [`Op`]s.
//!
//! Every node carries a version that moves when it or a descendant changes, so a backend can
//! reuse what it built for an unchanged subtree. Text inputs keep their value and an edit
//! counter here (the fence that stops a late value from the interface overwriting newer
//! typing); the caret, selection and input-method composition are the backend's.
//!
//! What a backend must do in response to an op (move focus, scroll, replace a field's text) is
//! queued as an [`Effect`] and taken with [`Tree::take_effects`] after a batch.

use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use serde_json::{Map, Value};

use crate::password_calls::Field;
use crate::props::{AssistiveRefusal, Password, Props, WindowProps};
use crate::protocol::{FieldEdit, Kind, Op};
use crate::role::Role;
use crate::row_keys::{RowKey, RowKeys};
use crate::styles::ClassList;
use crate::template::{ListData, TNode};
use crate::unread::{Unread, without_unread};
use crate::{NodeId, ROOT};

pub struct Node {
    pub kind: Kind,
    /// The props as sent, so a patch can change some of them.
    pub raw: Map<String, Value>,
    /// Its class list where that is one of the interface's shared ones: not in `raw` then.
    pub classes: Option<Arc<ClassList>>,
    pub props: Props,
    pub parent: NodeId,
    pub children: Vec<NodeId>,
    /// The tree's revision when this node or a descendant last changed.
    pub ver: u64,
    /// Number of text inputs in this subtree, the node included.
    pub inputs_below: u32,
    /// The stable key: the `id` prop, or `n<id>`.
    pub key: String,
}

impl Node {
    /// Its class list as it was sent.
    pub fn sent_classes(&self) -> Option<&Value> {
        self.classes.as_ref().map(|c| &*c.sent).or(self.raw.get("tw"))
    }

    /// Whether the element itself can take the keyboard's focus: what its props say
    /// ([`Props::focusable`]), else a field, a range control, a surface or a terminal. Never a disabled one.
    pub fn takes_focus(&self) -> bool {
        !self.props.disabled
            && self.props.focusable().unwrap_or(matches!(self.kind, Kind::Input | Kind::Surface | Kind::Terminal) || self.props.listens(crate::protocol::listen::ADJUST))
    }
}

/// A text input's state as the core knows it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct InputState {
    pub value: String,
    /// Bumped on every user edit; the interface echoes it back so stale values are ignored.
    pub seq: u64,
    pub secure: bool,
    pub revealed: bool,
    pub multiline: bool,
    /// It asks for a password: `value` is then always empty.
    pub password: Option<Password>,
    /// What the interface was last told of the password.
    pub told: PasswordTold,
    /// `value` is a document's string (document.rs).
    pub document: bool,
}

/// What the interface knows of a password field.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PasswordTold {
    pub empty: bool,
    pub same: bool,
}

impl Default for PasswordTold {
    fn default() -> Self {
        PasswordTold { empty: true, same: false }
    }
}

/// Work for the backend that an op asked for.
#[derive(Clone, Debug, PartialEq)]
pub enum Effect {
    /// Move keyboard focus to the node with this key.
    Focus(String),
    Blur,
    /// Scroll the scroll area or the multi-line input with this key and id to an offset.
    ScrollTo(String, NodeId, f32, f32),
    /// Show a place in the list or scroll area with this key (the node's id for a template
    /// list's rows): on its creation (`scroll_start`) or by the `show` op. The last: the view may
    /// move there rather than jump (kit/docs/scrolling.md, "Bringing into view").
    Show(String, NodeId, crate::props::ScrollPlace, bool),
    /// Insert this text at an input's caret, over its selection.
    InsertText(NodeId, String),
    /// Zoom this zoomable scroll area, about a place of it or its middle.
    ZoomTo(NodeId, crate::zoom_view::Zoom, Option<[f32; 2]>),
    ZoomMove(NodeId, Option<f32>, f32, bool),
    /// Do this edit in an input, as its key does.
    Edit(NodeId, FieldEdit),
    /// Empty this password field.
    ClearPassword(NodeId),
    /// Bring the node with this key into view, by the smallest move on each axis. The last: the
    /// view may move there rather than jump.
    Reveal(String, bool),
    /// Say these words to assistive technology, in the window of this node.
    Say(NodeId, String),
    /// Scroll the area with this key on by itself at this speed ([`crate::protocol::Op::Fling`]).
    Fling(String, f32),
    /// Focus this node or the first thing in it that can take the focus, bring the node into
    /// view, and answer the ask with whether there was one ([`Tree::first_focusable`]).
    FocusFirst(NodeId, u64),
    /// Answer the ask with the place of what has the focus inside this node.
    FocusPlace(NodeId, u64),
    /// Answer the ask once the window that draws this node has shown it as it is now.
    PresentedIn(NodeId, u64),
    /// Answer the ask once each shell surface has given the display server its picture as it is now.
    Handed(u64),
    /// Land what the batch changed, and all that moves already ([`Op::Rest`]).
    Rest,
    /// The records of a template list that follows its end changed: if it was at its end, the
    /// backend keeps it there in the frame that draws the change.
    Follow(String, NodeId),
    /// A text input was created; its state is in [`Tree::inputs`].
    InputCreated(NodeId),
    /// An element other than an input was created with `autofocus` (a list): the backend gives
    /// it the focus as it gives a field's (T094).
    AutoFocusCreated(NodeId),
    /// The interface replaced an input's text; the backend replaces its editor's text.
    InputReplaced(NodeId),
    /// An input's `secure`, `multiline` or `document` changed.
    InputConfigured(NodeId),
    InputRemoved(NodeId),
    /// The nodes an `Op::Remove` deleted, the subtree's root and every descendant: a backend that
    /// keeps tables by node id removes them (T541).
    Deleted(Vec<NodeId>),
    /// An element's `draggable` prop was given, changed or taken away.
    Draggable(NodeId),
    /// The interface set a shared value (the `sv` op).
    Value(String, f32),
}

/// Where an effect is carried out in a program that draws several roots.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Place {
    /// By the state that draws this root: its focus, its scrolling and its editors are its own.
    Root(NodeId),
    /// By the state of every root.
    EveryRoot,
    /// Once, by any state: what it changes is the program's.
    Program,
}

/// What an effect is about, from which its [`Place`] is told once the whole batch is applied.
#[derive(Clone, Copy, Debug)]
enum About {
    /// A node, in the root it is in by then.
    Node(NodeId),
    /// What was in this root, and is gone.
    WasIn(Option<NodeId>),
    EveryRoot,
    Program,
}

#[derive(Default)]
pub struct Tree {
    /// Each node boxed: the map's slots, with their slack and the room a removal leaves, are 16
    /// bytes each and not the node's own size (T581).
    pub nodes: HashMap<NodeId, Box<Node>>,
    /// The root's children.
    pub root: Vec<NodeId>,
    /// The windows the interface has taken out of the tree and that are still whole, until the
    /// backend lets each go ([`Tree::let_go`]).
    left: Vec<NodeId>,
    pub root_ver: u64,
    pub inputs: HashMap<NodeId, InputState>,
    /// Bumped on every change.
    pub rev: u64,
    effects: Vec<(About, Effect)>,
    /// What went and came since [`Tree::take_gone`].
    gone: Gone,
    /// The roots whose content changed since [`Tree::take_touched`], and [`ROOT`] for what is at
    /// the top in no root.
    touched: Vec<NodeId>,
    /// How each node changed since [`Tree::take_changes`].
    changes: HashMap<NodeId, Change>,
    /// The changes applied now move ([`Tree::animate`]).
    is_moving: bool,
    /// The scroll areas and lists that had something in them before this batch
    /// ([`Tree::note_standing`]).
    standing: HashSet<NodeId>,
    /// Per virtual list: (its version, row index -> child id).
    #[allow(clippy::type_complexity, reason = "one map, named by its comment")]
    rows: RefCell<HashMap<NodeId, (u64, HashMap<usize, NodeId>)>>,
    /// Per virtual list whose keys were asked for: its version when last worked out, and its rows'
    /// keys (`row_keys.rs`).
    row_keys: RefCell<HashMap<NodeId, (u64, RowKeys)>>,
    /// Problems found while applying ops (bad props), for the backend to report.
    warnings: Vec<String>,
    /// What the log has named already ([`Tree::name_unread`]).
    unread: HashSet<String>,
    /// The nodes that have been hidden from assistive technology (`aria-hidden`), and those of
    /// them already named for holding what takes the focus ([`Tree::name_hidden_focus`]).
    hidden_from_assistive: HashSet<NodeId>,
    named_hidden_focus: HashSet<NodeId>,
    /// Set once any node has had a style with window-relative lengths: from then on, what a
    /// backend built depends on the window's exact size, not only on its breakpoint.
    pub window_relative: bool,
    /// Set once any node has had an `assistive_refusal`: until then nobody looks for one.
    has_assistive_refusal: bool,
    /// Template lists: their template and records (`template.rs`).
    pub lists: HashMap<NodeId, ListData>,
    /// In the tree of a template list's rows, which are kept apart from the list: what the list box
    /// or the grid of items around it is told as on macOS ([`Tree::mac_list_around`]).
    pub rows_of: Option<Role>,
    /// Paragraphs whose content the core gives in place of the interface's words
    /// ([`crate::paragraph`], for localization).
    pub arrangements: HashMap<NodeId, crate::paragraph::Arrangement>,
    /// The commands of each window as last published, by its node ([`ROOT`]: the app's one window,
    /// with no node; `Op::Commands`, `docs/commands.md`).
    commands: HashMap<NodeId, Arc<Value>>,
}

/// What a stretch of batches deleted, and what it made ([`Tree::take_gone`]).
#[derive(Debug, Default)]
pub struct Gone {
    /// The keys of the deleted nodes. One of them may be a new node's key.
    pub keys: HashSet<String>,
    /// The nodes that were made and are still there: one of these was never the node that had a
    /// key before, whatever its key says.
    pub made: HashSet<NodeId>,
}

/// How a node changed: by a batch that moves, or by one that lands at once ([`crate::motion`]). The last
/// one counts.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Change {
    /// It lands at once.
    pub lands: bool,
    /// It moves. Neither: nothing of it changed but what it holds.
    pub moves: bool,
    /// It was put where it is by a change that landed at once: it does not enter.
    pub comes_at_once: bool,
    /// It lost a child by one: that child does not leave.
    pub loses_at_once: bool,
}

fn key_for(id: NodeId, p: &Props) -> String {
    p.id.clone().unwrap_or_else(|| format!("n{id}"))
}

impl Tree {
    /// The props of an element of `kind`. What cannot be read is taken out of `raw`, so that the
    /// element's next patch finds it readable.
    fn decode(&mut self, kind: Kind, raw: &mut Map<String, Value>) -> Props {
        let read = Props::decode(raw);
        self.or_the_rest(kind, raw, read)
    }

    fn or_the_rest(&mut self, kind: Kind, raw: &mut Map<String, Value>, read: Result<Props, String>) -> Props {
        let mut props = read.unwrap_or_else(|_| self.decode_the_rest(kind, raw));
        if props.password.is_some() {
            props.secure = true;
            props.multiline = false;
        } else if props.revealed {
            props.revealed = false;
            // Out of `raw` too, or it would come true when the element is given a password later.
            raw.remove("revealed");
            self.warnings.push("only a field that asks for a password can show its letters (`revealed`)".into());
        }
        self.window_relative |= props.uses_window();
        self.has_assistive_refusal |= props.assistive_refusal.is_some();
        props
    }

    /// Gives `props` the shared class list of their element, which is of `kind`.
    fn with_classes(&mut self, kind: Kind, props: &mut Props, list: &ClassList) {
        props.tw = list.read.clone();
        self.window_relative |= props.uses_window();
        if !list.unread.is_empty() {
            self.name_unread(kind, list.unread.clone());
        }
    }

    #[cold]
    #[inline(never)]
    fn decode_the_rest(&mut self, kind: Kind, raw: &mut Map<String, Value>) -> Props {
        let (props, unread) = without_unread(raw);
        self.name_unread(kind, unread);
        props
    }

    /// Names in the log what was left out of an element of `kind`: once for each prop of a kind,
    /// however many elements have it.
    fn name_unread(&mut self, kind: Kind, unread: Vec<Unread>) {
        for Unread { at, why } in unread {
            let what = format!("{}: the prop {at} cannot be read and is left out", kind.name());
            if self.unread.insert(what.clone()) {
                // The decoder's words may quote the value, which may be a person's text.
                self.warnings.push(format!("{what}: {}", why.chars().take(160).collect::<String>()));
            }
        }
    }

    fn bump(&mut self, mut id: NodeId) {
        self.rev += 1;
        let rev = self.rev;
        let mut top = ROOT;
        while id != ROOT {
            let Some(n) = self.nodes.get_mut(&id) else { break };
            n.ver = rev;
            top = id;
            id = n.parent;
        }
        self.root_ver = rev;
        if top != ROOT {
            self.touch(top);
        }
    }

    /// Something in `top`, a node at the top, changed. One that is not in the tree yet is noted
    /// when it is put there.
    fn touch(&mut self, top: NodeId) {
        let is_root = self.nodes.get(&top).is_some_and(|n| n.kind.is_root());
        if !is_root && !self.root.contains(&top) {
            return;
        }
        let root = if is_root { top } else { ROOT };
        if !self.touched.contains(&root) {
            self.touched.push(root);
        }
    }

    /// Whether the changes applied from here on move, or land at once.
    pub fn animate(&mut self, is_moving: bool) {
        self.is_moving = is_moving;
    }

    /// Notes which scroll areas and lists have something in them, before a batch that brings
    /// something into view: one that is new, or that gets its rows with that batch, is shown at its
    /// place at once.
    pub fn note_standing(&mut self) {
        self.standing = self
            .nodes
            .iter()
            .filter(|(id, n)| match n.kind {
                Kind::Scroll => !n.children.is_empty(),
                Kind::VList => n.props.count.is_some_and(|count| count > 0),
                Kind::TList => self.lists.get(*id).is_some_and(|data| !data.records.is_empty()),
                _ => false,
            })
            .map(|(id, _)| *id)
            .collect();
    }

    /// Whether the nearest scroll area or list from `id` outwards had something in it before this
    /// batch.
    fn stood(&self, mut id: NodeId) -> bool {
        while let Some(n) = self.nodes.get(&id) {
            if matches!(n.kind, Kind::Scroll | Kind::VList | Kind::TList) {
                return self.standing.contains(&id);
            }
            id = n.parent;
        }
        false
    }

    /// How the nodes that `is_ours` changed since the last call. The others' stay, for whoever draws them.
    pub fn take_changes(&mut self, is_ours: impl Fn(&Tree, NodeId) -> bool) -> HashMap<NodeId, Change> {
        let all = std::mem::take(&mut self.changes);
        // One root draws all of it.
        if self.root.len() <= 1 && self.left.is_empty() {
            return all;
        }
        let (ours, others) = all.into_iter().partition(|(id, _)| is_ours(self, *id));
        self.changes = others;
        ours
    }

    fn note(&mut self, id: NodeId) {
        let is_moving = self.is_moving;
        let change = self.changes.entry(id).or_default();
        (change.lands, change.moves) = (!is_moving, is_moving);
    }

    fn ask(&mut self, id: NodeId, effect: Effect) {
        self.effects.push((About::Node(id), effect));
    }

    fn add_inputs(&mut self, mut id: NodeId, delta: i64) {
        while id != ROOT {
            let Some(n) = self.nodes.get_mut(&id) else { break };
            n.inputs_below = (n.inputs_below as i64 + delta).max(0) as u32;
            id = n.parent;
        }
    }

    fn detach(&mut self, child: NodeId) {
        let Some(n) = self.nodes.get(&child) else { return };
        let (parent, inputs) = (n.parent, n.inputs_below);
        if parent == ROOT {
            self.touch(child);
            self.root.retain(|c| *c != child);
            self.bump(ROOT);
        } else {
            if let Some(p) = self.nodes.get_mut(&parent) {
                p.children.retain(|c| *c != child);
            }
            self.add_inputs(parent, -(inputs as i64));
            self.bump(parent);
        }
        if let Some(n) = self.nodes.get_mut(&child) {
            n.parent = ROOT
        }
    }

    fn delete_whole(&mut self, id: NodeId, root: Option<NodeId>) {
        let mut gone = Vec::new();
        self.delete(id, root, &mut gone);
        if !gone.is_empty() {
            self.effects.push((About::Program, Effect::Deleted(gone)));
        }
        // A map keeps its room after its entries go: room for the largest tree ever shown. With no
        // node left, as when an app kept with no window has closed it, the map starts again empty
        // (T541).
        if self.nodes.is_empty() {
            self.nodes = HashMap::new();
        }
    }

    /// The windows the interface has taken out of the tree, in order: nothing of it has a word to say
    /// about them any more, but each can still be drawn whole ([`Tree::drawn_in`]) until the backend
    /// lets it go. So one that makes way for another can stay on the screen until that one is.
    pub fn left(&self) -> &[NodeId] {
        &self.left
    }

    /// Deletes a window that was taken out of the tree, with all that was in it.
    pub fn let_go(&mut self, window: NodeId) {
        if let Some(i) = self.left.iter().position(|id| *id == window) {
            self.left.remove(i);
            self.delete_whole(window, Some(window));
        }
    }

    /// `root`: the one it was in, if it was in the tree.
    fn delete(&mut self, id: NodeId, root: Option<NodeId>, gone: &mut Vec<NodeId>) {
        if let Some(n) = self.nodes.remove(&id) {
            gone.push(id);
            self.changes.remove(&id);
            if self.inputs.remove(&id).is_some() {
                self.effects.push((About::WasIn(root), Effect::InputRemoved(id)));
            }
            self.rows.borrow_mut().remove(&id);
            self.row_keys.borrow_mut().remove(&id);
            self.lists.remove(&id);
            self.arrangements.remove(&id);
            self.commands.remove(&id);
            for c in n.children {
                self.delete(c, root, gone)
            }
            self.gone.made.remove(&id);
            self.gone.keys.insert(n.key);
        }
    }

    /// How many entries each of the tree's tables holds, for the inspect interface's `memory`
    /// (T541): a removed subtree leaves none behind.
    pub fn counts(&self) -> serde_json::Value {
        serde_json::json!({
            "nodes": self.nodes.len(),
            "root": self.root.len(),
            "inputs": self.inputs.len(),
            "rows": self.rows.borrow().len(),
            "lists": self.lists.len(),
            "arrangements": self.arrangements.len(),
        })
    }

    fn is_attached(&self, id: NodeId) -> bool {
        self.nodes.get(&id).is_some_and(|n| n.parent != ROOT) || self.root.contains(&id)
    }

    /// Applies one op. Returns whether what is drawn may have changed (the backend's view must
    /// run again).
    pub fn apply(&mut self, op: Op) -> Result<bool, String> {
        match op {
            Op::Create { id, kind, props: mut raw, classes } => {
                let mut props = self.decode(kind, &mut raw);
                if let Some(list) = &classes {
                    self.with_classes(kind, &mut props, list);
                }
                let key = key_for(id, &props);
                self.gone.made.insert(id);
                if kind == Kind::Input {
                    let state = InputState { secure: props.secure, revealed: props.revealed, multiline: props.multiline, password: props.password, document: props.document, ..InputState::default() };
                    self.inputs.insert(id, state);
                    self.ask(id, Effect::InputCreated(id));
                } else if props.autofocus {
                    self.ask(id, Effect::AutoFocusCreated(id));
                }
                if kind == Kind::TList {
                    self.set_template(id, &raw);
                }
                if kind == Kind::ShellSurface && props.shell.is_none() {
                    self.warnings.push(format!("shell surface {id}: no `shell` prop (its name and level)"));
                }
                if kind == Kind::ShellSurface
                    && let Some(p) = props.shell.as_ref().and_then(crate::shell::ShellSurface::problem)
                {
                    self.warnings.push(p);
                }
                if props.draggable.is_some() {
                    self.effects.push((About::Program, Effect::Draggable(id)));
                }
                if kind == Kind::Image {
                    self.warnings.extend(crate::image::warnings(id, &props));
                }
                if let Some(place) = props.scroll_start.clone() {
                    self.ask(id, Effect::Show(key.clone(), id, place, false));
                } else if props.follow_end {
                    self.ask(id, Effect::Show(key.clone(), id, crate::props::ScrollPlace::End, false));
                }
                if props.assistive_hidden {
                    self.hidden_from_assistive.insert(id);
                }
                self.rev += 1;
                let inputs_below = (kind == Kind::Input) as u32;
                self.nodes.insert(id, Box::new(Node { kind, raw, classes, props, parent: ROOT, children: vec![], ver: self.rev, inputs_below, key }));
                Ok(false)
            }
            Op::Patch { id, changes, classes } => {
                let n = self.nodes.get_mut(&id).ok_or_else(|| format!("patch: unknown node {id}"))?;
                let (kind, mut raw, was) = (n.kind, std::mem::take(&mut n.raw), std::mem::take(&mut n.props));
                let mut is_changed = Props::SHARED.map(|key| changes.contains_key(key));
                let was_classes = n.classes.take().filter(|_| !is_changed[0]);
                if classes.is_some() {
                    is_changed[0] = true;
                    raw.remove("tw");
                }
                let classes = classes.unwrap_or(was_classes);
                let template_changed = ["template", "key", "counted", "reorder"].iter().any(|k| changes.contains_key(*k));
                for (k, v) in changes {
                    if v.is_null() {
                        raw.remove(&k);
                    } else {
                        raw.insert(k, v);
                    }
                }
                let read = Props::decode_again(&raw, &was, is_changed);
                let mut props = self.or_the_rest(kind, &mut raw, read);
                // An input keeps the first password it is given, for good: what is typed in it, and what is
                // on its way to the interface, is that one's.
                if let Some(first) = was.password.filter(|_| props.password != was.password) {
                    raw.insert("password".into(), serde_json::json!({"key": first.key, "repeats": first.repeats}));
                    props.rare_mut().password = Some(first);
                    (props.secure, props.multiline) = (true, false);
                    // What came with the other password is not for this one's letters: dots.
                    raw.remove("revealed");
                    props.revealed = false;
                    self.warnings.push(format!("input {id}: it keeps the password it was given first; another password, or an ordinary field, is another element, with a `key` of its own"));
                }
                if let Some(list) = &classes {
                    self.with_classes(kind, &mut props, list);
                }
                let n = self.nodes.get_mut(&id).expect("checked above");
                if n.kind == Kind::ShellSurface
                    && let Some(p) = props.shell.as_ref().and_then(crate::shell::ShellSurface::problem)
                {
                    self.warnings.push(p);
                }
                n.key = key_for(id, &props);
                n.raw = raw;
                n.classes = classes;
                if n.kind == Kind::Input
                    && let Some(i) = self.inputs.get_mut(&id)
                    && (i.secure != props.secure || i.revealed != props.revealed || i.multiline != props.multiline || i.password != props.password || i.document != props.document)
                {
                    // An ordinary input from here on asks for one: what is in it is none.
                    if i.password != props.password {
                        self.effects.push((About::Node(id), Effect::ClearPassword(id)));
                        i.value.clear();
                    }
                    i.secure = props.secure;
                    i.revealed = props.revealed;
                    i.multiline = props.multiline;
                    i.password = props.password;
                    i.document = props.document;
                    self.effects.push((About::Node(id), Effect::InputConfigured(id)));
                }
                if was.draggable != props.draggable {
                    self.effects.push((About::Program, Effect::Draggable(id)));
                }
                if props.assistive_hidden {
                    self.hidden_from_assistive.insert(id);
                }
                n.props = props;
                if n.kind == Kind::TList && template_changed {
                    let raw = n.raw.clone();
                    self.set_template(id, &raw);
                }
                self.note(id);
                self.bump(id);
                Ok(true)
            }
            Op::Records { id, start, delete, records, drawings } => {
                if self.nodes.get(&id).is_none_or(|n| n.kind != Kind::TList) {
                    return Err(format!("records: not a template list {id}"));
                }
                self.lists.entry(id).or_default().splice(start, delete, records, &drawings);
                self.note(id);
                self.bump(id);
                if let Some(n) = self.nodes.get(&id).filter(|n| n.props.follow_end) {
                    self.effects.push((About::Node(id), Effect::Follow(n.key.clone(), id)));
                }
                Ok(true)
            }
            Op::Text { id, text } => {
                let n = self.nodes.get_mut(&id).ok_or_else(|| format!("text: unknown node {id}"))?;
                n.raw.insert("text".into(), Value::String(text.clone()));
                n.props.text = Some(text);
                self.note(id);
                self.bump(id);
                Ok(true)
            }
            Op::Value { id, value, ack } => {
                let i = self.inputs.get_mut(&id).ok_or_else(|| format!("value: not an input {id}"))?;
                // The user typed after the interface's render started: its value is stale. A password
                // field takes none.
                if ack < i.seq || i.value == value || i.password.is_some() {
                    return Ok(false);
                }
                i.value = value;
                self.ask(id, Effect::InputReplaced(id));
                self.bump(id);
                Ok(true)
            }
            Op::Insert { parent, child, before } => {
                if !self.nodes.contains_key(&child) || self.left.contains(&child) {
                    return Err(format!("insert: unknown child {child}"));
                }
                if parent != ROOT && !self.nodes.contains_key(&parent) {
                    return Err(format!("insert: unknown parent {parent}"));
                }
                let kind = self.nodes[&child].kind;
                if parent != ROOT && kind.is_root() {
                    let what = if kind == Kind::Window { "window" } else { "shell surface" };
                    return Err(format!("insert: {what} {child} inside node {parent}: a {what} is only at the top of the tree"));
                }
                if self.is_attached(child) {
                    self.detach(child)
                }
                let inputs = self.nodes[&child].inputs_below;
                let list = if parent == ROOT { &mut self.root } else { &mut self.nodes.get_mut(&parent).expect("checked above").children };
                let at = if before == 0 { list.len() } else { list.iter().position(|c| *c == before).unwrap_or(list.len()) };
                list.insert(at, child);
                self.nodes.get_mut(&child).expect("checked above").parent = parent;
                if parent != ROOT {
                    self.add_inputs(parent, inputs as i64)
                } else {
                    self.touch(child)
                }
                self.note(child);
                self.changes.entry(child).or_default().comes_at_once = !self.is_moving;
                self.bump(parent);
                Ok(true)
            }
            Op::Remove { parent: _, child } => {
                let root = self.root_of(child);
                if let Some(parent) = self.nodes.get(&child).map(|n| n.parent).filter(|p| *p != ROOT) {
                    self.changes.entry(parent).or_default().loses_at_once = !self.is_moving;
                }
                self.detach(child);
                if root == Some(child) && self.nodes[&child].kind == Kind::Window {
                    self.left.push(child);
                } else {
                    self.delete_whole(child, root);
                }
                Ok(true)
            }
            Op::Animate { on } => {
                self.is_moving = on;
                Ok(false)
            }
            Op::Focus { id } => {
                if let Some(n) = self.nodes.get(&id) {
                    self.effects.push((About::Node(id), Effect::Focus(n.key.clone())))
                }
                Ok(false)
            }
            Op::Blur => {
                self.effects.push((About::EveryRoot, Effect::Blur));
                Ok(false)
            }
            Op::ScrollTo { id, x, y } => {
                if let Some(n) = self.nodes.get(&id) {
                    self.effects.push((About::Node(id), Effect::ScrollTo(n.key.clone(), id, x, y)))
                }
                Ok(false)
            }
            Op::InsertText { id, text } => {
                // The editor's text changes, and the app may answer nothing: drawn again for it.
                let takes = self.takes_insert(id);
                if takes {
                    self.ask(id, Effect::InsertText(id, text));
                    if let Some(top) = self.top_of(id) {
                        self.touch(top);
                    }
                }
                Ok(takes)
            }
            Op::ZoomTo { id, zoom, about } => {
                let is_zoomable = self.nodes.get(&id).is_some_and(|n| n.props.zoomable.is_some());
                if is_zoomable {
                    self.ask(id, Effect::ZoomTo(id, zoom, about));
                    // What is scrolled is laid out again.
                    if let Some(top) = self.top_of(id) {
                        self.touch(top);
                    }
                }
                Ok(is_zoomable)
            }
            Op::ZoomMove { id, x, y, animated } => {
                let is_zoomable = self.nodes.get(&id).is_some_and(|n| n.props.zoomable.is_some());
                if is_zoomable {
                    self.ask(id, Effect::ZoomMove(id, x, y, animated));
                    // What is scrolled is laid out again.
                    if let Some(top) = self.top_of(id) {
                        self.touch(top);
                    }
                }
                Ok(is_zoomable)
            }
            Op::ClearPassword { id } => {
                let clears = self.inputs.get(&id).is_some_and(|i| i.password.is_some());
                if clears {
                    self.ask(id, Effect::ClearPassword(id));
                    self.bump(id);
                }
                Ok(clears)
            }
            Op::Edit { id, edit } => {
                let takes = self.takes_edits(id);
                if takes {
                    self.ask(id, Effect::Edit(id, edit));
                    if let Some(top) = self.top_of(id) {
                        self.touch(top);
                    }
                }
                Ok(takes)
            }
            Op::Show { id, place, animated } => {
                // A row of a list is brought into view with movement unless the app says
                // otherwise; a place (an end, an offset) only where it asks.
                let asks = animated.unwrap_or(matches!(place, crate::props::ScrollPlace::Row(_) | crate::props::ScrollPlace::Visible(_)));
                let moves = asks && self.is_moving && self.stood(id);
                if let Some(n) = self.nodes.get(&id) {
                    self.effects.push((About::Node(id), Effect::Show(n.key.clone(), id, place, moves)))
                }
                Ok(false)
            }
            Op::Fling { id, speed } => {
                if let Some(n) = self.nodes.get(&id) {
                    self.effects.push((About::Node(id), Effect::Fling(n.key.clone(), speed)))
                }
                Ok(false)
            }
            Op::Reveal { id } => {
                if let Some(n) = self.nodes.get(&id) {
                    // Of the areas around it: the element itself is not the one that scrolls.
                    let moves = self.is_moving && self.stood(n.parent);
                    self.effects.push((About::Node(id), Effect::Reveal(n.key.clone(), moves)))
                }
                Ok(false)
            }
            Op::Say { id, words } => {
                if self.nodes.contains_key(&id) {
                    self.effects.push((About::Node(id), Effect::Say(id, words)))
                }
                Ok(false)
            }
            // A node that is gone is answered too: the app waits for it.
            Op::FocusFirst { id, ask } => {
                self.ask(id, Effect::FocusFirst(id, ask));
                Ok(false)
            }
            Op::FocusPlace { id, ask } => {
                self.ask(id, Effect::FocusPlace(id, ask));
                Ok(false)
            }
            Op::PresentedIn { id, ask } => {
                self.ask(id, Effect::PresentedIn(id, ask));
                Ok(false)
            }
            Op::Handed { ask } => {
                self.effects.push((About::Program, Effect::Handed(ask)));
                Ok(false)
            }
            Op::Rest => {
                self.effects.push((About::EveryRoot, Effect::Rest));
                Ok(false)
            }
            Op::SetValue { name, value } => {
                self.effects.push((About::Program, Effect::Value(name, value)));
                Ok(false)
            }
            Op::Commands { root, doc } => {
                if doc.is_null() {
                    self.commands.remove(&root);
                } else if root == ROOT || self.nodes.contains_key(&root) {
                    self.commands.insert(root, Arc::new(doc));
                }
                Ok(false)
            }
        }
    }

    fn set_template(&mut self, id: NodeId, raw: &Map<String, Value>) {
        let mut unread = Vec::new();
        let template = raw.get("template").map(|t| TNode::read(t, &mut unread)).transpose().unwrap_or_else(|e| {
            self.warnings.push(format!("template list {id}: {e}"));
            None
        });
        self.name_unread(Kind::TList, unread);
        let l = self.lists.entry(id).or_default();
        l.template = template;
        l.key_field = raw.get("key").and_then(Value::as_str).map(str::to_string);
        l.counted_field = raw.get("counted").and_then(Value::as_str).map(str::to_string);
        l.reorder_fields = raw.get("reorder").and_then(|v| serde::Deserialize::deserialize(v).ok());
        l.version += 1;
        let v = l.version;
        l.changed.iter_mut().for_each(|c| *c = v);
    }

    /// Gives paragraph `id` its content in a language's order, or with `None` returns it to the
    /// interface's words ([`crate::paragraph`]). A change inside the core: no event goes to the
    /// interface, and the paragraph is drawn again in the next frame.
    pub fn set_arrangement(&mut self, id: NodeId, arrangement: Option<crate::paragraph::Arrangement>) {
        if !self.nodes.contains_key(&id) {
            return;
        }
        match arrangement {
            Some(a) => self.arrangements.insert(id, a),
            None => self.arrangements.remove(&id),
        };
        self.bump(id);
    }

    /// The nodes deleted and made since the last call. Until the next frame the focus still names a
    /// deleted one that had it, by its key, which a new node may have too.
    pub fn take_gone(&mut self) -> Gone {
        std::mem::take(&mut self.gone)
    }

    /// The effects queued since the last call, in order, for a program that draws one root.
    pub fn take_effects(&mut self) -> Vec<Effect> {
        std::mem::take(&mut self.effects).into_iter().map(|(_, effect)| effect).collect()
    }

    /// The effects queued since the last call, in order, each with where it is carried out. One
    /// about a node that is not in the tree yet waits until it is. Of those about a node that is
    /// gone, only the one that is answered is left.
    pub fn take_effects_by_root(&mut self) -> Vec<(Place, Effect)> {
        let mut taken = Vec::with_capacity(self.effects.len());
        for (about, effect) in std::mem::take(&mut self.effects) {
            let place = match about {
                About::EveryRoot => Place::EveryRoot,
                About::Program => Place::Program,
                About::WasIn(root) => root.map_or(Place::Program, Place::Root),
                About::Node(id) => match self.root_of(id) {
                    Some(root) => Place::Root(root),
                    None if self.nodes.contains_key(&id) => {
                        self.effects.push((about, effect));
                        continue;
                    }
                    None if matches!(effect, Effect::FocusFirst(..) | Effect::FocusPlace(..) | Effect::PresentedIn(..)) => Place::Program,
                    None => continue,
                },
            };
            taken.push((place, effect));
        }
        taken
    }

    /// The roots whose content changed since the last call. One that is gone may be among them.
    pub fn take_touched(&mut self) -> Vec<NodeId> {
        let mut touched = std::mem::take(&mut self.touched);
        if let Some(i) = touched.iter().position(|t| *t == ROOT) {
            touched.remove(i);
            let root = self.root_of_loose();
            if !touched.contains(&root) {
                touched.push(root);
            }
        }
        touched
    }

    /// The node at the top that holds `id`, or is it; None when it is not in the tree, nor in a window
    /// that was just taken out of it.
    fn top_of(&self, mut id: NodeId) -> Option<NodeId> {
        loop {
            let parent = self.nodes.get(&id)?.parent;
            if parent == ROOT {
                return (self.root.contains(&id) || self.left.contains(&id)).then_some(id);
            }
            id = parent;
        }
    }

    /// The node is in the tree: not deleted, and not of a window that has been taken out and waits
    /// to be let go.
    pub fn is_shown(&self, id: NodeId) -> bool {
        self.top_of(id).is_some_and(|top| self.root.contains(&top))
    }

    /// The root `id` is drawn in ([`Tree::drawn_in`]); None when it is not in the tree. In an app
    /// whose window has no node, [`ROOT`].
    pub fn root_of(&self, id: NodeId) -> Option<NodeId> {
        let top = self.top_of(id)?;
        Some(if self.nodes[&top].kind.is_root() { top } else { self.root_of_loose() })
    }

    /// The root that draws what is at the top in no root: the first.
    fn root_of_loose(&self) -> NodeId {
        self.roots().next().map_or(ROOT, |(id, _)| id)
    }

    /// The roots, in order: the nodes at the top that are drawn on their own, each in its surface
    /// or its window ([`Kind::is_root`]). None in an app whose window has no node.
    pub fn roots(&self) -> impl Iterator<Item = (NodeId, &Node)> {
        self.root.iter().filter_map(move |id| Some((*id, &**self.nodes.get(id)?))).filter(|(_, n)| n.kind.is_root())
    }

    /// What is drawn for `root`, in order: its own node, and with the first root's what is at the
    /// top in no root. For [`ROOT`], the one window of an app that has no node for it: all of the
    /// top. For [`crate::NOWHERE`]: nothing. For a window that was taken out ([`Tree::left`]): itself.
    pub fn drawn_in(&self, root: NodeId) -> impl Iterator<Item = NodeId> {
        let holds_loose = root == self.root_of_loose();
        let left = self.left.iter().copied().filter(move |id| *id == root);
        self.root.iter().copied().filter(move |id| root == ROOT || *id == root || (holds_loose && self.nodes.get(id).is_some_and(|n| !n.kind.is_root()))).chain(left)
    }

    /// What the app says of the window that `root` is of: nothing in an app whose window has no node.
    pub fn window_props(&self, root: NodeId) -> Option<&WindowProps> {
        self.nodes.get(&root).and_then(|n| n.props.window.as_deref())
    }

    /// The windows at the top of the tree, in order, each with its `id`.
    pub fn windows(&self) -> impl Iterator<Item = (NodeId, Option<&str>)> {
        self.roots().filter(|(_, n)| n.kind == Kind::Window).map(|(at, n)| (at, n.props.window.as_ref().and_then(|w| w.id.as_deref())))
    }

    /// The commands that the window of `root` has published, or else those published in no window;
    /// `Null` before there are any.
    pub fn commands_in(&self, root: NodeId) -> &Value {
        self.commands.get(&root).or_else(|| self.commands.get(&ROOT)).map_or(&Value::Null, |doc| &**doc)
    }

    /// The same, to keep: another one each time they are published. None where there are none.
    pub fn commands_kept(&self, root: NodeId) -> Option<Arc<Value>> {
        [root, ROOT].iter().find_map(|root| self.commands.get(root).cloned())
    }

    /// Whether `root` has something to draw: the node of a window, or of a surface, is nothing alone.
    pub fn has_content(&self, root: NodeId) -> bool {
        self.drawn_in(root).filter_map(|id| self.nodes.get(&id)).any(|n| !n.kind.is_root() || !n.children.is_empty())
    }

    /// The shell surfaces at the top of the tree, in order, with their place on the display
    /// (`docs/shell-surfaces.md`). One without a `shell` prop, or whose props have a problem
    /// (`ShellSurface::problem`), is left out (it was warned of).
    pub fn shell_surfaces(&self) -> Vec<(NodeId, &crate::shell::ShellSurface)> {
        self.root
            .iter()
            .filter_map(|id| {
                let n = self.nodes.get(id)?;
                (n.kind == Kind::ShellSurface).then_some(())?;
                let s = n.props.shell.as_ref()?;
                s.problem().is_none().then_some((*id, s))
            })
            .collect()
    }

    /// Warns, once for each, of a part hidden from assistive technology that holds something the
    /// keyboard's focus can reach: a person with a screen reader would land on nothing there.
    fn name_hidden_focus(&mut self) {
        let found: Vec<(NodeId, String)> = self
            .hidden_from_assistive
            .iter()
            .filter(|id| !self.named_hidden_focus.contains(id))
            .filter_map(|&id| {
                let n = self.nodes.get(&id).filter(|n| n.props.assistive_hidden)?;
                let at = self.first_focusable(id, &|_| false)?;
                Some((id, format!("{}: hidden from assistive technology (aria-hidden), and {} in it takes the keyboard's focus: a screen reader would land on nothing", n.key, self.nodes[&at].key)))
            })
            .collect();
        for (id, warning) in found {
            self.named_hidden_focus.insert(id);
            self.warnings.push(warning);
        }
    }

    /// Problems found since the last call (props that could not be decoded, a focusable element
    /// in a hidden part).
    pub fn take_warnings(&mut self) -> Vec<String> {
        self.name_hidden_focus();
        std::mem::take(&mut self.warnings)
    }

    /// The user edited an input (the backend's editor now holds `value`): bumps the field's
    /// edit counter and returns it.
    pub fn input_edited(&mut self, id: NodeId, value: &str) -> Option<u64> {
        let i = self.inputs.get_mut(&id)?;
        i.seq += 1;
        i.value = value.to_string();
        let seq = i.seq;
        self.bump(id);
        Some(seq)
    }

    /// The password field `id` was edited, or what it repeats was: `now` is what the interface may
    /// know of it. Whether that is news.
    pub fn password_is(&mut self, id: NodeId, now: PasswordTold) -> bool {
        let Some(i) = self.inputs.get_mut(&id).filter(|i| i.password.is_some()) else { return false };
        let is_news = std::mem::replace(&mut i.told, now) != now;
        self.bump(id);
        is_news
    }

    /// The input that asks for the password `key`: the newest, should the app give two the same.
    pub fn password_field(&self, key: u64) -> Option<NodeId> {
        self.inputs.iter().filter(|(_, i)| i.password.is_some_and(|p| p.key == key)).map(|(id, _)| *id).max()
    }

    /// The input that password field `id` repeats.
    pub fn repeated_by(&self, id: NodeId) -> Option<NodeId> {
        self.password_field(self.inputs.get(&id)?.password?.repeats?)
    }

    /// Every field that has to hold the same as password field `id`, itself among them: those of the password
    /// that it repeats, or of its own, and those of the passwords that repeat that one.
    pub fn alike(&self, id: NodeId) -> Vec<Field> {
        let Some(asked) = self.inputs.get(&id).and_then(|i| i.password) else { return vec![] };
        let first = asked.repeats.unwrap_or(asked.key);
        let is_alike = |p: &Password| p.key == first || p.repeats == Some(first);
        self.inputs.iter().filter_map(|(&id, i)| i.password.filter(is_alike).map(|p| Field { id, key: p.key })).collect()
    }

    /// Whether this node takes the person's edits: an input, not one that is disabled.
    pub fn takes_edits(&self, id: NodeId) -> bool {
        // A surface: a web page. Its backend knows whether whoever draws on it takes any.
        self.nodes.get(&id).is_some_and(|n| matches!(n.kind, Kind::Input | Kind::Surface)) && !self.is_disabled_within(id)
    }

    /// Whether the app may insert text in this node: one that takes edits, and not a secure one,
    /// which the app reads and writes as a whole only.
    pub fn takes_insert(&self, id: NodeId) -> bool {
        self.takes_edits(id) && self.nodes[&id].kind == Kind::Input && !self.nodes[&id].props.secure
    }

    /// The keys of virtual list `list`'s rows, as its children are now. Rows that went since they
    /// were last worked out, and not by way of [`Tree::settle_row_keys`], give their keys up.
    fn with_row_keys<T>(&self, list: NodeId, read: impl FnOnce(&RowKeys) -> T) -> Option<T> {
        let n = self.nodes.get(&list)?;
        let mut all = self.row_keys.borrow_mut();
        let (ver, keys) = all.entry(list).or_insert_with(|| (u64::MAX, RowKeys::default()));
        if *ver != n.ver {
            keys.set(&self.placed(&n.children), n.props.estimate, |_| true);
            *ver = n.ver;
        }
        Some(read(keys))
    }

    fn placed(&self, children: &[NodeId]) -> Vec<(usize, NodeId)> {
        children.iter().filter_map(|c| Some((self.nodes.get(c)?.props.index?, *c))).collect()
    }

    /// The key of row `index` of virtual list `list`.
    pub fn row_key(&self, list: NodeId, index: usize) -> RowKey {
        self.with_row_keys(list, |keys| keys.key(index)).unwrap_or((index, 0))
    }

    /// Changes when, and only when, the key of some row of `list` does.
    pub fn row_keys_version(&self, list: NodeId) -> u64 {
        self.with_row_keys(list, RowKeys::version).unwrap_or(0)
    }

    /// The mounted row of `list` that has the key `key`.
    pub fn row_with_key(&self, list: NodeId, key: RowKey) -> Option<NodeId> {
        // Looks only: the id is read from a key's text, which a template list's rows have too.
        self.row_keys.borrow().get(&list)?.1.child(key)
    }

    /// After a batch: the keys of every list's rows are worked out again. `is_held(list, child)`
    /// says whether a row that went holds what must not pass to a later one at its place.
    pub fn settle_row_keys(&self, is_held: impl Fn(NodeId, NodeId) -> bool) {
        for (list, (ver, keys)) in self.row_keys.borrow_mut().iter_mut() {
            let Some(n) = self.nodes.get(list) else { continue };
            if *ver != n.ver {
                keys.set(&self.placed(&n.children), n.props.estimate, |child| is_held(*list, child));
                *ver = n.ver;
            }
        }
    }

    /// The child of virtual list `list` that renders row `index`, if the interface sent it.
    pub fn row(&self, list: NodeId, index: usize) -> Option<NodeId> {
        let n = self.nodes.get(&list)?;
        let mut rows = self.rows.borrow_mut();
        let entry = rows.entry(list).or_insert((u64::MAX, HashMap::new()));
        if entry.0 != n.ver {
            entry.1.clear();
            for c in &n.children {
                if let Some(ix) = self.nodes.get(c).and_then(|c| c.props.index) {
                    entry.1.insert(ix, *c);
                }
            }
            entry.0 = n.ver;
        }
        entry.1.get(&index).copied()
    }

    /// The first element, `id` itself or one inside it in document order, that can take the
    /// keyboard's focus: none that is hidden (`is_hidden`, by the style in effect, which the
    /// backend knows) or disabled, itself or by an element around it. A template list counts as
    /// one when its rows hold something that takes the focus.
    pub fn first_focusable(&self, id: NodeId, is_hidden: &dyn Fn(NodeId) -> bool) -> Option<NodeId> {
        let is_out = |id: NodeId, n: &Node| n.props.disabled || is_hidden(id);
        let mut at = self.nodes.get(&id)?.parent;
        while let Some(n) = self.nodes.get(&at) {
            if is_out(at, n) {
                return None;
            }
            at = n.parent;
        }
        let mut stack = vec![id];
        while let Some(id) = stack.pop() {
            let Some(n) = self.nodes.get(&id) else { continue };
            if is_out(id, n) {
                continue;
            }
            let rows_take = || self.lists.get(&id).is_some_and(|l| !l.records.is_empty() && l.template.as_ref().is_some_and(TNode::takes_focus));
            if n.takes_focus() || (n.kind == Kind::TList && rows_take()) {
                return Some(id);
            }
            stack.extend(n.children.iter().rev());
        }
        None
    }

    /// The role a node is told with on macOS: its own, but for list boxes and their options, and for
    /// a grid of items side by side.
    ///
    /// - A list box that is an overlay (a select's list) is a menu there, and its options menu
    ///   items, as in the system's own pop-up button. Told as a list, VoiceOver's press goes to the
    ///   row that was chosen as it opened and not to the one it has just said, or each row the
    ///   arrows come to is selected, which chooses it (T1058).
    /// - One over a template list is an outline, and its options rows, as the system's own lists
    ///   are. Only the rows near the view are told, and VoiceOver finds the next of rows that come
    ///   and go by the index each states, which it asks of a table's and an outline's (T1121).
    /// - A grid over a template list with an `item_width` is such an outline too, and its cells rows.
    ///   VoiceOver finds a grid's cells by its rows, and here no element stands for one (T2395).
    pub fn mac_role(&self, id: NodeId) -> Option<Role> {
        match self.nodes.get(&id)?.props.role {
            Some(Role::ListBox) => Some(self.mac_list_box(id)),
            Some(Role::Option) => {
                let around = self.list_box_around(id).map(|list| self.mac_list_box(list)).or(self.rows_of);
                Some(match around {
                    Some(Role::Menu) => Role::MenuItem,
                    Some(Role::Tree) => Role::TreeItem,
                    _ => Role::Option,
                })
            }
            Some(Role::Grid) if self.lists.keys().any(|list| self.item_grid_around(*list) == Some(id)) => Some(Role::Tree),
            // An item the interface draws itself is in this tree, not in the one of the list's rows.
            Some(Role::Cell) if self.rows_of == Some(Role::Tree) || self.is_item_of_grid(id) => Some(Role::TreeItem),
            role => role,
        }
    }

    /// Whether node `id` is what a dialog stands on: a modal overlay that says nothing of itself, with
    /// the dialog directly in it. It holds the input; the dialog is the one of the two that assistive
    /// technology is told of, as modal (T2476).
    pub fn is_dialog_ground(&self, id: NodeId) -> bool {
        self.nodes.get(&id).is_some_and(|n| {
            n.props.overlay.as_ref().is_some_and(|o| o.modal)
                && matches!(n.props.role, None | Some(Role::None))
                && n.props.label.is_none()
                && n.children.iter().any(|c| self.nodes.get(c).is_some_and(|c| c.props.role == Some(Role::Dialog)))
        })
    }

    /// What the nearest element around node `id` that refuses what assistive technology asks
    /// (`assistive_refusal`) has said instead; none where nothing around it does.
    pub fn refusal_around(&self, id: NodeId) -> Option<&AssistiveRefusal> {
        let node = self.nodes.get(&id).filter(|_| self.has_assistive_refusal);
        std::iter::successors(node, |n| self.nodes.get(&n.parent)).skip(1).find_map(|n| n.props.assistive_refusal.as_ref())
    }

    /// What the list box around template list `list`, or the grid of its items, is told as on macOS, for
    /// the tree of its rows ([`Tree::rows_of`]).
    pub fn mac_list_around(&self, list: NodeId) -> Option<Role> {
        self.list_box_around(list).map(|l| self.mac_list_box(l)).or_else(|| self.item_grid_around(list).map(|_| Role::Tree))
    }

    /// Whether node `id` is inside a list's row that is told as an outline's on macOS. VoiceOver
    /// says the first text it finds in such a row, and the row's own label only when nothing is told
    /// inside it (T1121).
    pub fn is_in_mac_row(&self, id: NodeId) -> bool {
        self.rows_of == Some(Role::Tree)
            && self.nodes.get(&id).and_then(|n| self.nodes.get(&n.parent)).is_some_and(|row| matches!(row.props.role, Some(Role::Option | Role::Cell)) && row.props.label.is_some())
    }

    fn mac_list_box(&self, id: NodeId) -> Role {
        if self.nodes.get(&id).is_some_and(|n| n.props.overlay.is_some()) {
            Role::Menu
        } else if self.lists.keys().any(|list| self.list_box_around(*list) == Some(id)) {
            Role::Tree
        } else {
            Role::ListBox
        }
    }

    /// The nearest list box around node `id`.
    fn list_box_around(&self, id: NodeId) -> Option<NodeId> {
        self.nearest_around(id, Role::ListBox)
    }

    /// The nearest grid around template list `list`, when its items stand side by side.
    fn item_grid_around(&self, list: NodeId) -> Option<NodeId> {
        self.nodes.get(&list)?.props.item_width?;
        self.nearest_around(list, Role::Grid)
    }

    fn is_item_of_grid(&self, id: NodeId) -> bool {
        self.around(id).find(|id| self.lists.contains_key(id)).is_some_and(|list| self.item_grid_around(list).is_some())
    }

    fn nearest_around(&self, id: NodeId, role: Role) -> Option<NodeId> {
        self.around(id).find(|id| self.nodes.get(id).is_some_and(|n| n.props.role == Some(role)))
    }

    /// The nodes around `id`, the nearest first.
    fn around(&self, id: NodeId) -> impl Iterator<Item = NodeId> + '_ {
        let above = |id: NodeId| self.nodes.get(&id).map(|n| n.parent);
        std::iter::successors(above(id), move |id| above(*id))
    }

    /// The node with this key, if any (keys are unique when the interface gives unique ids). In an app
    /// of several windows that show the same, each has one: [`Tree::find_key_in`].
    pub fn find_key(&self, key: &str) -> Option<NodeId> {
        self.nodes.iter().find(|(_, n)| n.key == key).map(|(id, _)| *id)
    }

    /// Whether node `id` is a menu or inside one.
    pub fn is_in_menu(&self, id: NodeId) -> bool {
        std::iter::successors(self.nodes.get(&id), |n| self.nodes.get(&n.parent)).any(|n| n.props.role == Some(Role::Menu))
    }

    /// Whether node `id` is switched off, by itself or by what it is in.
    pub fn is_disabled_within(&self, id: NodeId) -> bool {
        std::iter::successors(self.nodes.get(&id), |n| self.nodes.get(&n.parent)).any(|n| n.props.disabled)
    }

    /// The node with this key that is drawn for `root`.
    pub fn find_key_in(&self, root: NodeId, key: &str) -> Option<NodeId> {
        self.nodes.iter().find(|(id, n)| n.key == key && self.root_of(**id) == Some(root)).map(|(id, _)| *id)
    }

    /// Whether node `id` is `around` or inside it.
    pub fn is_inside(&self, mut id: NodeId, around: NodeId) -> bool {
        while id != around {
            let Some(n) = self.nodes.get(&id) else { return false };
            id = n.parent;
        }
        true
    }
}
