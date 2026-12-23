# What the compositor works around in its libraries

The compositor's running list of behaviours in the libraries it builds on that it works around, and of changes it carries on their source, after the base system's list (`os/docs/upstream.md`).

Reporting to an outside project is the owner's call each time: nobody files an issue, a pull request or a comment in another project without the owner's word. When the owner says yes for a row, the row gets the date and the link.

## How the list is kept

- A workaround added, changed or dropped in the compositor changes its row here in the same commit.
- Each time a library's pin moves, its rows are read again: the behaviour may be gone, or the workaround may no longer hold. The checks named in a row say which.
- A row whose behaviour its project has changed is dropped, with the workaround, at the next move of that pin.

## Smithay (pinned in `Cargo.toml`)

| What the library does | What we do instead, and where | Checks | Since | State |
| --- | --- | --- | --- | --- |
| A popup grab (`PopupKeyboardGrab`, `PopupPointerGrab`, desktop/wayland/popup/grab.rs) looks at its popups only at its own next key or pointer event. When the client destroys a grabbing popup (Escape in a menu), the keyboard stays on the dead popup and the grabs stay set until the next input. A window looks inactive until then, and a pointer that was over the menu loses its next press. `PopupManager::cleanup` takes a destroyed popup off the grab's list only when it is called. | `popup_gone` (src/state.rs), from `popup_destroyed`: the popup manager cleaned up, the keyboard given to what the grab holds now (the menu below or the window), and both grabs ended once no grabbing popup is left. | `popup_keyboard` | T583 | Not reported; the owner has not been asked. |
| `PopupPointerGrab::unset` calls `PopupGrab::unset_keyboard_grab`, which ends the keyboard's grab and puts the keyboard on the root whenever that grab's serial is the old pointer grab's serial or the one before it. A submenu grabbed with its menu's serial (opened by hovering) loses its new keyboard grab when its pointer grab replaces the menu's, so nested menus had no keyboard grab. The library's own example sets the grabs in the same order as we did. | The xdg popup `grab` handler (src/state.rs) sets the keyboard's grab under a serial no grab has, then the pointer's grab, then the keyboard's grab under the grab's own serial. No step moves the keyboard's focus but the last, so the window is told no leave and enter. | `popup_keyboard` (the submenu with its menu's serial and with a key's) | T583 | Not reported; the owner has not been asked. |
| `KeyboardHandle::set_focus` calls `SeatHandler::focus_changed` when the keyboard's focus is set to a surface and never when it is unset (`None`). Whatever follows the focus there (the shell's feed of the focused window, the clipboard's and primary selection's client, the clients whose input serials may ask a popup grab) kept the last window's client. | `desktop_press` (src/state.rs), a press on the desktop that takes the keyboard from the windows, calls `focus_changed` itself after `set_focus(None)`. Other places that leave the keyboard with no focus (`keyboard_to_top` with no window left) do not, as yet. | `desktop_press` | T560 | Not reported; the owner has not been asked. |
