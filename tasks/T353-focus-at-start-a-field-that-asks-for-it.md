---
id: T353
title: Focus at start: a field that asks for it has no focus when its window opens under our compositor
status: in-progress
owner: framework agent
area: kit
created: 2026-12-21
updated: 2026-12-21T14:54Z
---

## Goal

Seen by the image agent on the second play image (our compositor, the pins at 3b40a7a0): the Messages prototype opens with no text field focused, whether opened from the strip or started directly. Typed keys go nowhere until a click in the field.

Its composer asks for the focus at start (shouldAutoFocus), and the inspect tree shows the field without the focused state after start.

Not yet known: whether it is a fault of that app, of focus at start on Linux in general (it has never been checked under our compositor), or of the order in which a new window gets the keyboard and the field asks for it.

## Done when

- [ ] The cause, with evidence: which of the app, the framework's focus at start, or the window's keyboard focus arriving late
- [ ] A check, written first and seen to fail: a window whose field asks for the focus at start has it once the window is active, under the test compositor and under ours
- [ ] The fix; Messages on the image takes typed keys at once
