---
id: T353
title: Focus at start: a field that asks for it has no focus when its window opens under our compositor
status: in-progress
owner: framework agent
area: kit
created: 2026-12-21
updated: 2026-12-21T15:22Z
---

## Goal

Seen by the image agent on the second play image (our compositor, the pins at 3b40a7a0): the Messages prototype opens with no text field focused, whether opened from the strip or started directly. Typed keys go nowhere until a click in the field.

Its composer asks for the focus at start (shouldAutoFocus), and the inspect tree shows the field without the focused state after start.

Not yet known: whether it is a fault of that app, of focus at start on Linux in general (it has never been checked under our compositor), or of the order in which a new window gets the keyboard and the field asks for it.

## Done when

- [ ] The cause, with evidence: which of the app, the framework's focus at start, or the window's keyboard focus arriving late
- [ ] A check, written first and seen to fail: a window whose field asks for the focus at start has it once the window is active, under the test compositor and under ours
- [ ] The fix; Messages on the image takes typed keys at once

## Log

- 2026-12-21T14:55Z started
- 2026-12-21T14:59Z Cause: (b), focus at start in an ordinary window, on any compositor. It is not that app, and not the order under our compositor. - Evidence: the new check (part focus-at-start, kit/t353-focus-at-start at 073f36dc; remote run 20261221-145645-0f64) fails all four cases: under sway and under our compositor, with the field in the first frame and mounted later. Each time the window is active, no field is focused, and typed keys land nowhere. - Why: kit passes autoFocus straight to the renderer's El::autofocus. The renderer acts on that only when a modal opens (a dialog) or in a popup host; an ordinary window never focuses it. Kit itself does so only for shell surfaces (shell.rs). The canvas's fields entry already says shouldAutoFocus applies in a dialog only. - No check of shouldAutoFocus in a window existed before this one. - Fix next, in the backend: the first field asking for the focus takes it once the window is active and nothing has the focus yet.
- 2026-12-21T15:01Z Fix: the backend focuses a field that asks for it (autoFocus) as it appears, when nothing in the window has the focus and the app moves none in that batch (crates/backend-rune/src/host.rs). Nothing specific to a windowing protocol. - Remote run 20261221-145956-75b7 on 3437f449: all four cases pass, under sway and our compositor, first frame and mounted later; typed text lands in the field. - The prop's docs, and the launcher's and the fields canvas's comments that stated the old limit, are corrected. The check's files are added to the workflow's painter list, so a branch that changes them builds the compositor. - Workflow run started on the branch head.
- 2026-12-21T15:22Z The coordinator asked what else the fix changes: the canvas's entries, pictures, the Tasks app, and a field mounted while another control has the focus. - A probe of the canvas window is running on the remote machine: every entry under kit/ is switched to, and both launch and switching are read for a focused field; D and Down are then sent to see whether they still reach the canvas. - A third case of the check, taken, is written: another field has the focus when the asking field mounts, and keeps it.
