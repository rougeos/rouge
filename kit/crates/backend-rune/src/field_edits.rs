//! The edits a text field does itself (Undo, Cut, Copy, Paste, Select All; a document's task list), asked of it from outside:
//! Edit > Copy in a menu does what the key does in the field with the focus (docs/commands.md, "The
//! field with the focus"; T1094).
//!
//! The app is told which field that is and what it can do now (`edits`), and names both to have an
//! edit done (the `ed` operation). A menu takes the focus while it is open, so the field it opened
//! over stays the one the edits go to, and has the focus again when the menu closes.

use std::cell::{Cell, RefCell};
use std::collections::HashSet;

use kit_core::props::Props;
use kit_core::protocol::{Event, FieldEdit};
use kit_core::role::Role;
use kit_core::surface::Edit;
use kit_core::NodeId;
use rune::{Key, KeyEvent, Mods, Runtime, TextEdit, Tx};

use crate::emit;
use crate::host::Host;
use crate::multiline::box_key;

/// Every edit, in the order the app is told of them.
const EDITS: [FieldEdit; 7] = [FieldEdit::Undo, FieldEdit::Redo, FieldEdit::Cut, FieldEdit::Copy, FieldEdit::Paste, FieldEdit::SelectAll, FieldEdit::TaskList];

/// What a state keeps of the field with the focus.
#[derive(Default)]
pub(crate) struct FieldEdits {
    /// What had the focus when a field or a menu last gained or lost it.
    pub(crate) focused: Option<NodeId>,
    /// What was switched off while it had the keyboard, and keeps it ([`Host::keeps_keyboard`]).
    pub(crate) kept: Option<NodeId>,
    /// What had the focus at the app's last batch: looked up again only once the focus has moved.
    had_focus: Option<NodeId>,
    /// What took the key of the element that had the keyboard as that one was removed: none of
    /// these has had it, though the renderer says that key until it has drawn ([`frame_drawn`]).
    strangers: RefCell<HashSet<NodeId>>,
    /// The field the edits go to, and which of [`EDITS`] it can do, as the app was last told.
    told: Cell<Option<(NodeId, [bool; 7])>>,
    /// A field that an edit was just done in: its caret is brought into view once a frame has drawn
    /// the edit ([`show_caret`]).
    edited: Option<NodeId>,
}

/// How an element is switched off in the renderer.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Off {
    No,
    /// It takes no input and can't get the keyboard.
    Fully,
    /// It is the element that keeps the keyboard, or a switched-off one around it: it takes no
    /// input, and the keyboard stays where it is. The renderer gives the focus of what is fully
    /// disabled to the next element, where what the person still types would go.
    Around,
}

/// Whether a key pressed on what keeps the keyboard works as if the window had it: Escape, Tab
/// and those with Command or Control. Every other one goes nowhere.
pub(crate) fn passes_on(k: &KeyEvent) -> bool {
    matches!(k.key, Key::Escape | Key::Tab) || k.mods.cmd || k.mods.ctrl || k.mods.logo
}

/// Whether an element is a menu that takes the focus from the field it opens over. One in a surface
/// of its own (popups.rs) does not: the window's focus stays where it is.
pub(crate) fn takes_focus(p: &Props) -> bool {
    let Some(o) = p.overlay.as_ref().filter(|_| p.role == Some(Role::Menu)) else { return false };
    #[cfg(feature = "overlay-surfaces")]
    return !crate::popups::wants(o);
    #[cfg(not(feature = "overlay-surfaces"))]
    {
        let _ = o;
        true
    }
}

/// What a field can do now: what its keys would do something for.
fn can(edit: &TextEdit) -> [bool; 7] {
    let (undo, redo) = edit.history_len();
    let copies = edit.has_any_selection() && !edit.is_secure();
    [undo > 0, redo > 0, copies, copies, true, !edit.text.is_empty(), edit.has_title_line()]
}

/// Called at the end of the window's view, when every move of the focus is over: which field the
/// edits go to, told when that or what it can do has changed.
pub(crate) fn tell(h: &Host) {
    let before = h.field_edits.told.get();
    let field = match h.field_edits.focused {
        Some(id) if h.editors.contains_key(&id) || crate::surface::takes_edits(&h.tree(), id).is_some() => Some(id),
        Some(id) if h.tree().is_in_menu(id) => before.map(|(field, _)| field),
        _ => None,
    };
    // What a web page can do now is in its own process: all of them are offered, but the task list,
    // which is a document's.
    let can_of = |id| h.editors.get(&id).map(can).or_else(|| crate::surface::takes_edits(&h.tree(), id).map(|_| [true, true, true, true, true, true, false]));
    let now = field.filter(|id| h.tree().takes_edits(*id)).and_then(|id| Some((id, can_of(id)?)));
    if now == before {
        return;
    }
    h.field_edits.told.set(now);
    let can = now.map_or([false; 7], |(_, can)| can);
    emit(Event::Edits {
        id: now.map(|(id, _)| id),
        can: EDITS.into_iter().zip(can).filter_map(|(edit, can)| can.then_some(edit)).collect(),
        root: h.node(),
    });
}

/// Called after each drawn frame: the renderer has put the keyboard where it belongs, and what it
/// says from now on is of the elements there now.
pub(crate) fn frame_drawn(h: &Host) {
    h.field_edits.strangers.borrow_mut().clear();
}

/// Called after each drawn frame: scrolls a multi-line field that was just edited to its caret, by the
/// smallest move. After a key the renderer does it, and only then.
pub(crate) fn show_caret(rt: &Runtime<Host>) {
    let h = &rt.state;
    let (Some(id), Some(handle)) = (h.field_edits.edited, crate::HANDLE.get()) else { return };
    let by = h.key(id).and_then(|key| {
        let ([_, top, _, height], _) = rt.presented(&box_key(&key))?;
        let [_, y, _, line] = rt.input_caret(&key)?;
        let by = (y - top).min(0.0) + (y + line - top - height).max(0.0);
        (by != 0.0).then(|| (box_key(&key), by))
    });
    let root = h.root;
    handle.update_where(move |_| Some(root), move |h, tx| {
        h.field_edits.edited = None;
        let Some((key, by)) = by else { return false };
        tx.scroll_by_f64(key, None, Some(by.into()));
        true
    });
}

impl Host {
    pub(crate) fn off(&self, id: NodeId) -> Off {
        let tree = self.tree();
        let is_disabled = |id| tree.nodes.get(&id).is_some_and(|n| n.props.disabled);
        let Some(kept) = self.field_edits.kept else { return if is_disabled(id) { Off::Fully } else { Off::No } };
        if tree.is_inside(kept, id) {
            return if is_disabled(id) || id == kept { Off::Around } else { Off::No };
        }
        // What is switched off around the keyboard no longer passes that down, so everything else
        // inside it is told itself.
        let mut around = std::iter::successors(tree.nodes.get(&id).map(|n| n.parent), |p| tree.nodes.get(p).map(|n| n.parent));
        if is_disabled(id) || around.any(|p| is_disabled(p) && tree.is_inside(kept, p)) { Off::Fully } else { Off::No }
    }

    /// What of the kept keyboard a built subtree of `id` depends on.
    pub(crate) fn keyboard_mark(&self, id: NodeId) -> u64 {
        let is_around = self.field_edits.kept.is_some_and(|kept| self.tree().is_inside(kept, id));
        (self.off(id) as u64) << 1 | u64::from(is_around)
    }

    /// A batch removed the element that had the keyboard, and the renderer still says `key`: what
    /// has that key now is another element, which has not had it (T3113).
    pub(crate) fn lost_keyboard(&self, key: &str) {
        let tree = self.tree();
        let now = tree.nodes.iter().filter(|(_, n)| n.key == key).map(|(id, _)| *id);
        self.field_edits.strangers.borrow_mut().extend(now);
    }

    /// Called with each batch of the app's: `current` is what has the focus now. When that is
    /// switched off it keeps the keyboard, until the focus moves (view.rs).
    pub(crate) fn keeps_keyboard(&mut self, current: Option<&str>) {
        let tree = self.tree();
        let id = current.and_then(|key| {
            // Finding a key walks the whole tree, and this runs with every batch of the app's.
            let is_still = |id: &NodeId| tree.nodes.get(id).is_some_and(|n| n.key == key) && tree.root_of(*id) == Some(self.root);
            self.field_edits.had_focus.filter(is_still).or_else(|| tree.find_key_in(self.root, key))
        });
        let kept = id.filter(|id| tree.is_disabled_within(*id) && !self.field_edits.strangers.borrow().contains(id));
        drop(tree);
        self.field_edits.had_focus = id;
        self.field_edits.kept = kept;
    }

    /// A field or a menu gained or lost the focus, or the window has the keyboard again.
    pub(crate) fn focus_moved(&mut self, tx: &Tx) {
        self.field_edits.focused = tx.focused().and_then(|key| self.tree().find_key_in(self.root, key));
    }

    /// Whether the element keyed `key` is one that a press opens a menu from.
    #[cfg(feature = "overlay-surfaces")]
    pub(crate) fn opens_menu(&self, key: &str) -> bool {
        self.tree().find_key_in(self.root, key).is_some_and(|id| self.tree().nodes[&id].props.popup.as_deref() == Some("menu"))
    }

    /// The key of the field that menu `id` opened over; None for a submenu, whose menu is still open.
    pub(crate) fn field_under(&self, id: NodeId) -> Option<String> {
        let (field, _) = self.field_edits.told.get()?;
        let tree = self.tree();
        tree.nodes.get(&id).filter(|n| takes_focus(&n.props) && !tree.is_in_menu(n.parent))?;
        tree.nodes.get(&field).map(|n| n.key.clone())
    }

    /// Does an edit in a field, as the edit's key does there.
    pub(crate) fn edit_field(&mut self, id: NodeId, edit: FieldEdit, tx: &mut Tx) {
        let surface = crate::surface::takes_edits(&self.tree(), id);
        if let Some(surface) = surface {
            // One that is switched off takes none of them, but for Copy, as a field.
            if !self.tree().takes_edits(id) && edit != FieldEdit::Copy {
                return;
            }
            return match edit {
                FieldEdit::Paste => surface.paste(tx),
                FieldEdit::Undo => surface.edit(Edit::Undo),
                FieldEdit::Redo => surface.edit(Edit::Redo),
                FieldEdit::Cut => surface.edit(Edit::Cut),
                FieldEdit::Copy => surface.edit(Edit::Copy),
                FieldEdit::SelectAll => surface.edit(Edit::SelectAll),
                // Not one of a surface's.
                FieldEdit::TaskList => {}
            };
        }
        crate::password::admits(self, id, "");
        // Asked for before the field was switched off, in the same batch.
        if !self.tree().takes_edits(id) && edit != FieldEdit::Copy {
            return;
        }
        let Some(e) = self.editors.get_mut(&id) else { return };
        let (key, shift) = match edit {
            // Read off this thread: it goes in once it is there.
            FieldEdit::Paste => {
                return tx.read_clipboard(move |h: &mut Host, content, _tx| {
                    if !content.has_plain() || !h.tree().takes_edits(id) || !crate::password::admits(h, id, content.text()) {
                        return;
                    }
                    let Some(e) = h.editors.get_mut(&id) else { return };
                    e.paste(content.text());
                    h.field_edits.edited = Some(id);
                    h.tell_text(id);
                });
            }
            // The person types the task next: the field has the focus again after a button's press.
            FieldEdit::TaskList => {
                if e.has_title_line() && !e.is_composing() {
                    crate::document::toggle_task_list(e);
                    self.field_edits.edited = Some(id);
                    self.tell_text(id);
                    if let Some(key) = self.key(id) {
                        let ring = tx.focus_visible();
                        tx.focus(key, ring);
                    }
                }
                return;
            }
            FieldEdit::Undo => ('z', false),
            FieldEdit::Redo => ('z', true),
            FieldEdit::Cut => ('x', false),
            FieldEdit::Copy => ('c', false),
            FieldEdit::SelectAll => ('a', false),
        };
        let before = e.content_revision();
        let marked = if e.has_title_line() { crate::document::copied(e) } else { None };
        let out = e.key(&KeyEvent { key: Key::Command(key), mods: Mods { cmd: true, shift, ..Mods::default() } }, None);
        let is_changed = e.content_revision() != before;
        // With nothing selected, what is in the clipboard stays.
        if let Some(text) = out.copy.filter(|t| !t.is_empty()) {
            // (A copy that was not made is said, and nothing of what it was.)
            tx.copy_then(marked.unwrap_or(text), |_: &mut Host, result, _| {
                if let Err(e) = result {
                    eprintln!("kit: what was copied in a field was not put on the clipboard: {e}");
                }
            });
        }
        self.field_edits.edited = Some(id);
        if is_changed {
            self.tell_text(id);
        }
    }
}
