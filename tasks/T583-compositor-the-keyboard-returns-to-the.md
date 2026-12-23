---
id: T583
title: Compositor: the keyboard returns to the parent as soon as its grabbing popup goes
status: in-progress
owner: resize corners agent
area: kit
created: 2026-12-22
updated: 2026-12-23T00:04Z
---

## Goal

Found while moving menus to surfaces of their own (T535): when a popup that holds the keyboard is destroyed, our compositor does not give the keyboard back to its parent window at once. The popup's grab ends only at the next input.

What a person would see: a menu closed with Escape leaves its window looking inactive until the next key or click, and the first input after it pays for a whole redraw of the window as it becomes active again (measured in the app's trace: 34 to 41 ms from press to view against 19 to 21 on the software GPU).

It concerns every toolkit's popups, not only ours.

The framework's side keeps a window's active look while its own popup holds the keyboard (T535); this task is the compositor's side.

## Done when

- [ ] When a grabbing popup is destroyed or dismissed, the keyboard goes back to its parent (the popup below it, or the window) in the same turn, with no input needed; a check on both painters
- [ ] A key pressed right after a menu closes reaches the window: a check that sends Escape then a letter, with no pointer event between
- [ ] Nested popups: closing the inner one gives the keyboard to the outer one, not the window
- [ ] The whole headless check passes; the README says it

## Log

- 2026-12-22T23:20Z started
- 2026-12-22T23:21Z The cause, read at Smithay's pin 82b88fd4: PopupKeyboardGrab moves the keyboard only in its own input, input_repeat and set_focus. Nothing reacts to a popup's destruction, so the keyboard leaves a destroyed menu only at the next key.
  - has_ended() reads the grab's active list, which loses a destroyed popup only in PopupManager::cleanup(), called once a frame (render.rs).
  - The compositor's own dismissal (a press outside) already gives the keyboard back in the same turn.
  - Proposed to the coordinator, on our side only: in popup_destroyed, when a popup keyboard grab is set, clean up and set the focus to the destroyed popup's parent through the grab. Writing the checks meanwhile.
- 2026-12-22T23:26Z Built on our side, nothing patched in Smithay (the coordinator agreed, with the pointer grab in this task):
  - popup_destroyed calls popup_gone (state.rs): it cleans up the popup manager, then gives the keyboard to what the grab holds (the menu below, or the window), and ends both grabs once no grabbing popup is left.
  - ClientGrab keeps the PopupGrab.
  - The probe names popup and submenu in kfocus, has keys-on and submenu-destroy.
  - The headless step popup_keyboard covers 5 cases: destroy with no input, Escape then a letter, a click after Escape with the pointer over the menu, nested, and the app gone.
  - Commit ec96f454 [skip ci]. Remote job 20261222-232614-7ac8: the step on the base's state.rs (to see it fail), then the unit tests, clippy and the whole check.
- 2026-12-22T23:33Z Waiting: remote job 20261222-232614-7ac8 has been queued for a slot (2 kit jobs at once) since 23:26Z.
- 2026-12-22T23:44Z First remote job (20261222-232614-7ac8):
  - On the base's state.rs the step fails as expected: after a menu is destroyed the keyboard stays on it (kfocus none, grabs held) until the next input.
  - With the change, cases 1, 2, 3 and 5 pass on both renderers, with 109/109 unit tests and clippy clean.
  - The nested case fails on both builds, base and branch: right after the submenu opens, the keyboard grab is already gone and the keyboard is on the window. I'm looking into it, with the log printed by the step.
  - Case 3, as the coordinator asked: a still right click after Escape, delivered once, with the focus order checked. It passed on the base as a moving left click, so it is now a still right click.
- 2026-12-22T23:54Z The nested failure is a second cause, in Smithay (pin 82b88fd4): PopupPointerGrab::unset ends the keyboard grab whenever the keyboard grab carries the old pointer grab's serial.
  - A submenu grabbed with its menu's serial (a submenu opened by hover) therefore loses the keyboard grab the moment its pointer grab replaces the menu's. Main does it too.
  - Proposed to the coordinator: in grab(), set the keyboard grab under a fresh serial, then the pointer grab, then the keyboard grab under the grab's serial. No focus moves. Waiting for the answer before writing it.
- 2026-12-23T00:04Z The first job's whole check (cases 1 to 5 of the first change): 2525 PASS. The only 2 FAIL were the nested case, on both renderers, and no other step changed. The 54 tracebacks are T578's, not merged yet.
  - The coordinator agreed to fix the nested grab on our side, with conditions: the reason written at grab(), checks with the submenu's serial from hover and from a key, no leave or enter told to the window, and a press outside still dismissing the whole chain at once.
  - Commit a4c85742 [skip ci]: grab() sets the keyboard grab under a fresh serial, then the pointer grab, then the keyboard grab under its own serial. docs/upstream.md starts the compositor's list of library workarounds, and the README names it.
  - Remote job 20261223-000408-67e7: the step on the base's state.rs, then the branch's unit tests, clippy, the step and the whole check.
