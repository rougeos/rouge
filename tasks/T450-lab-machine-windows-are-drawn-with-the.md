---
id: T450
title: Lab machine: windows are drawn with the fallback frame (no shadow, square bottom corners)
status: in-progress
owner: coordinator
area: kit
created: 2026-12-22
updated: 2026-12-22T07:48Z
---

## Goal

Seen by the OS coordinator on the lab machine, 2026-12-21, on the first image with the desktop at pin 8af969d2 under the vendor's driver, in a picture the kit coordinator then looked at:

The Demo window, in front of Tasks, has square bottom corners, no shadow, a flat title bar and plain buttons.

That is what the compositor draws by itself when the painter's pictures are absent (its fallback, made in code). In the VM's graphics test the same pin draws the painter's frames and shadows, and the test checks the shadow.

So on that machine the painter's pictures did not arrive, or arrived after the picture was taken. Not known which, nor why.

First the facts, from the lab machine's journal (asked of the OS coordinator): what the compositor and the painter's piece logged in that session. Then the cause.

## Done when

- [ ] The cause is named from the lab session's journal: the painter's piece did not start, failed, was refused, or was late.
- [ ] Fixed where the fault is, or, if it is a matter of timing at start, the compositor's frames change to the painter's pictures when they arrive and a check shows it.
- [ ] Seen by the OS coordinator on the lab machine: frames, shadows and rounded corners as in the VM. Checked by the coordinator and on main.
