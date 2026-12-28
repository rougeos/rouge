---
id: T353
title: Focus at start: a field that asks for it has no focus when its window opens under our compositor
status: done
owner: framework agent
area: kit
created: 2026-12-21
updated: 2026-12-27T21:33Z
---

## Goal

Seen by the image agent on the second play image (our compositor, the pins at 3b40a7a0): the Messages prototype opens with no text field focused, whether opened from the strip or started directly. Typed keys go nowhere until a click in the field.

Its composer asks for the focus at start (shouldAutoFocus), and the inspect tree shows the field without the focused state after start.

Not yet known: whether it is a fault of that app, of focus at start on Linux in general (it has never been checked under our compositor), or of the order in which a new window gets the keyboard and the field asks for it.

## Done when

- [x] The cause, with evidence: which of the app, the framework's focus at start, or the window's keyboard focus arriving late
- [x] A check, written first and seen to fail: a window whose field asks for the focus at start has it once the window is active, under the test compositor and under ours
- [x] The fix; Messages on the image takes typed keys at once

## Log

- 2026-12-21T14:55Z started
- 2026-12-21T14:59Z Cause: (b), focus at start in an ordinary window, on any compositor. It is not that app, and not the order under our compositor. - Evidence: the new check (part focus-at-start, kit/t353-focus-at-start at 073f36dc; remote run 20261221-145645-0f64) fails all four cases: under sway and under our compositor, with the field in the first frame and mounted later. Each time the window is active, no field is focused, and typed keys land nowhere. - Why: kit passes autoFocus straight to the renderer's El::autofocus. The renderer acts on that only when a modal opens (a dialog) or in a popup host; an ordinary window never focuses it. Kit itself does so only for shell surfaces (shell.rs). The canvas's fields entry already says shouldAutoFocus applies in a dialog only. - No check of shouldAutoFocus in a window existed before this one. - Fix next, in the backend: the first field asking for the focus takes it once the window is active and nothing has the focus yet.
- 2026-12-21T15:01Z Fix: the backend focuses a field that asks for it (autoFocus) as it appears, when nothing in the window has the focus and the app moves none in that batch (crates/backend-rune/src/host.rs). Nothing specific to a windowing protocol. - Remote run 20261221-145956-75b7 on 3437f449: all four cases pass, under sway and our compositor, first frame and mounted later; typed text lands in the field. - The prop's docs, and the launcher's and the fields canvas's comments that stated the old limit, are corrected. The check's files are added to the workflow's painter list, so a branch that changes them builds the compositor. - Workflow run started on the branch head.
- 2026-12-21T15:22Z The coordinator asked what else the fix changes: the canvas's entries, pictures, the Tasks app, and a field mounted while another control has the focus. - A probe of the canvas window is running on the remote machine: every entry under kit/ is switched to, and both launch and switching are read for a focused field; D and Down are then sent to see whether they still reach the canvas. - A third case of the check, taken, is written: another field has the focus when the asking field mounts, and keeps it.
- 2026-12-21T15:38Z Checks written first for the container rule the coordinator ruled on (ignoresAutoFocus), at cebd3cac (the fix without the rule); remote run 20261221-153723-f574. - scoped fails under sway and ours: a field inside the container takes the focus instead of its sibling outside. - canvas.launch, canvas.switch and canvas.focused fail: the entry's field takes the focus, so D types into it (the appearance stays light) and Down stays on the entry. - taken passes under both: a field mounted later while another field has the focus leaves it there.
- 2026-12-21T15:41Z The container rule: ignoresAutoFocus on a host view (ignores_autofocus in kit-core's props and the protocol), checked by the backend through the field's ancestors. - The canvas's stage sets it in the canvas and the focused canvas. The agent and snapshot canvases set it too, so no canvas mode changes from main. - Docs: the prop's docs, protocol.md, and a paragraph in the canvas README for entry authors. - Remote run 20261221-153841-5582: all 11 cases pass, the 8 window cases under sway and ours and the 3 canvas cases. Workflow run started on the head.
- 2026-12-21T16:06Z Workflow run 50836296138 on d776bb02 passed: arm64 all green, with macOS, the compositor and x86_64. - All 11 focus-at-start cases pass in behaviour-2 (arm64), including the 4 under our compositor and the 3 canvas cases. - unit-pictures passed on both architectures, so no stored picture changes. - x86_64 behaviour-2 has one failure, the animated-number timing case (never-blank), on a loaded runner. It is unrelated to focus; x86_64 reports without failing a run. - Ready for the coordinator.
- 2026-12-21T16:07Z Landed on main as 94a99040 (branch head d776bb02, run 50836296138 green on arm64, macOS and the compositor job; on x86_64, which does not fail a run, one timing case of the animated number failed, not this change).
  - Kept by the coordinator: the agent also set ignoresAutoFocus on the agent canvas's and the snapshot canvas's frames, so that no canvas mode behaves differently from before.
  - The rule is in specs/13, section 8. Still to see: Messages on the image taking typed keys at once, which needs an image with its kit pin at or after 94a99040 (the third push's pins are at 16fe7d76, before it).
- 2026-12-21T16:07Z checked: The cause, with evidence: which of the app, the framework's focus at start, or the window's keyboard focus arriving late
- 2026-12-21T16:07Z checked: A check, written first and seen to fail: a window whose field asks for the focus at start has it once the window is active, under the test compositor and under ours
- 2026-12-22T02:06Z blocked: the coordinator: no agent is at work on it. The fix is on main; what is left is the coordinator's look at the Messages prototype's focus on the booted image, with the next play image
- 2026-12-27T21:33Z checked: The fix; Messages on the image takes typed keys at once
- 2026-12-27T21:33Z done

## Result

A field that asks for the keyboard as its window opens has it. On the image: base run 52153791241 on main, read in its log. Messages is started, and what is typed then, with no press before, is in its field.
