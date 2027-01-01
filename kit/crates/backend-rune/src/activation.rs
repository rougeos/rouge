//! Whether the window is the active one: the look its `inactive:` styles follow, and the moment
//! its open overlays close because it was left (T560, T593).
//!
//! Two things say it, and they are not the same:
//!
//! - **The display server**, for a Wayland window: its activated state (`activated`). A popup of
//!   the window that holds the keyboard leaves it active, as on macOS; another window that takes
//!   the keyboard from that popup makes this one inactive, though the keyboard was not on it. Once
//!   it has spoken, the look is its word alone.
//! - **The keyboard** (`keyboard`), everywhere: the only word on macOS, on X11 and for a shell
//!   piece's surface. There the keyboard gone to a popup of the window's own is not the window
//!   left, and popups.rs says when it leaves that popup for somewhere else.
//!
//! Held keys and the caret follow the keyboard, in the renderer, whatever is said here.

use crate::Host;
use crate::host::Slot;
use rune::Tx;
use std::cell::RefCell;
use std::collections::HashSet;

thread_local! {
    /// The windows with `Host::window_in_use`, for one that asks about a window not its own.
    static IN_USE: RefCell<HashSet<Slot>> = RefCell::default();
}

pub(crate) fn is_in_use(slot: Slot) -> bool {
    IN_USE.with_borrow(|windows| windows.contains(&slot))
}

/// A window is gone, with its state: another may be given its slot.
pub(crate) fn forget(slot: Slot) {
    IN_USE.with_borrow_mut(|windows| windows.remove(&slot));
}

/// Sets `Host::window_in_use`, and says what it was.
fn set_in_use(h: &mut Host, is_in_use: bool) -> bool {
    IN_USE.with_borrow_mut(|windows| if is_in_use { windows.insert(h.slot) } else { windows.remove(&h.slot) });
    std::mem::replace(&mut h.window_in_use, is_in_use)
}

/// The display server says that the window became the active one, or stopped being it. A window
/// that opens behind the others hears `false` once its first frame has been shown, and one that
/// opens in front never does.
pub(crate) fn activated(h: &mut Host, active: bool, tx: &mut Tx) {
    crate::trace_window("activated", &format!(r#""active":{active}"#));
    h.window_activated = Some(active);
    crate::front::set(h.slot, active);
    if active {
        crate::launches::heard_keyboard(h.slot);
        set_in_use(h, true);
        crate::windows::note_used(h.slot);
    } else {
        crate::launches::heard_behind(h.slot);
        left(h);
    }
    crate::signals::focus(h);
    look(h, !active, tx);
}

/// The renderer's word on the keyboard as it is now, heard at once ([`Host::has_keyboard`]).
pub(crate) fn keyboard_now(h: &mut Host, focused: bool, tx: &mut Tx) {
    h.has_keyboard = Some(focused);
    tx.live_only();
}

/// [`keyboard`] is run with the window's next frame, which for a window behind is late: the app
/// was then told of a window that is behind, and kept it as the one used last (T3057). A gain is an
/// old one where the keyboard has gone again since and the display server says that the window is
/// not active. Neither word alone will do: the keyboard gone to a popup of the window's own leaves
/// it active, and a display server may give the keyboard and leave the active window as it was
/// (our compositor's `test_focus`). Where the word "active" follows the gain, [`activated`] does all
/// that the gain left.
fn is_old_gain(activated: Option<bool>, has_keyboard: Option<bool>) -> bool {
    activated == Some(false) && has_keyboard == Some(false)
}

/// The window gained or lost the keyboard.
pub(crate) fn keyboard(h: &mut Host, focused: bool, tx: &mut Tx) {
    crate::trace_window("keyboard", &format!(r#""slot":{},"focused":{focused}"#, h.slot));
    #[cfg(feature = "overlay-surfaces")]
    let to_popup = !focused && crate::popups::has_popups(h.slot);
    #[cfg(not(feature = "overlay-surfaces"))]
    let to_popup = false;
    if focused {
        h.focus_moved(tx);
        // An old gain still counts for the fields and for the keys, and not as the person's use of
        // the window.
        if !is_old_gain(h.window_activated, h.has_keyboard) {
            crate::launches::heard_keyboard(h.slot);
            set_in_use(h, true);
            if !crate::shell::active() {
                crate::windows::note_used(h.slot);
            }
        }
    } else if !to_popup {
        left(h);
    }
    // A popup of the window's own holding the keyboard leaves it where it was.
    if h.window_activated.is_none() && !to_popup {
        crate::front::set(h.slot, focused);
    }
    let inactive = match h.window_activated {
        Some(active) => !active,
        None if to_popup => h.window_inactive,
        None => !focused,
    };
    crate::signals::focus(h);
    crate::terminal::window_changed();
    #[cfg(feature = "overlay-surfaces")]
    crate::popups::parent_focus(h, focused);
    look(h, inactive, tx);
}

/// Where the display server says nothing: a popup of the window held the keyboard and lost it to
/// neither another popup nor the window (popups.rs), so the window was left. (A shell piece's
/// popup may hold the keyboard when the piece itself never did. A piece has no inactive look to take
/// then: a bar would keep it, as it is never told that it has the keyboard.)
#[cfg(feature = "overlay-surfaces")]
pub(crate) fn left_from_popup(h: &mut Host) {
    crate::front::set(h.slot, false);
    set_in_use(h, false);
    h.window_inactive = !crate::shell::active();
    crate::terminal::window_left(h);
    crate::overlay::window_left(h);
    crate::signals::focus(h);
    crate::trace_window("look", &format!(r#""inactive":{}"#, h.window_inactive));
}

/// A window was opened again (an app that runs without one): nothing has been said of it yet, and
/// it starts with the active look, as a process's first window does.
pub(crate) fn opened(h: &mut Host) {
    crate::front::set(h.slot, false);
    h.window_activated = None;
    h.has_keyboard = None;
    set_in_use(h, false);
    h.window_inactive = false;
    crate::signals::focus(h);
}

/// The window was left: what a press outside closes is asked to close, in popups and in the
/// window alike, once for each time it was in use.
fn left(h: &mut Host) {
    if set_in_use(h, false) {
        crate::terminal::window_left(h);
        crate::overlay::window_left(h);
    }
}

/// The look from here on. A view, and so a frame, runs only when it changes: the keyboard back
/// from a popup of the window's own changes nothing, and drew a whole frame on a slow painter
/// before the press (T535).
fn look(h: &mut Host, inactive: bool, tx: &mut Tx) {
    if h.window_inactive == inactive {
        tx.live_only();
        return;
    }
    h.window_inactive = inactive;
    crate::trace_window("look", &format!(r#""inactive":{inactive}"#));
}

#[cfg(test)]
mod tests {
    use super::is_old_gain;

    #[test]
    fn a_gain_is_old_only_with_the_keyboard_gone_and_the_window_not_active() {
        let words = [None, Some(true), Some(false)];
        let old: Vec<_> = words.iter().flat_map(|a| words.iter().map(move |k| (*a, *k))).filter(|(a, k)| is_old_gain(*a, *k)).collect();
        assert_eq!(old, [(Some(false), Some(false))]);
    }
}
