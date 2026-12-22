---
id: T450
title: Lab machine: windows are drawn with the fallback frame (no shadow, square bottom corners)
status: in-progress
owner: compositor agent
area: kit
created: 2026-12-22
updated: 2026-12-22T07:56Z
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

## Log

- 2026-12-22T07:49Z A second reading, after the image agent compared with the VM's test at the same pin (its message, 2026-12-22T07:48Z): the fallback frame is only one of two explanations.
  - In the VM the painter's set is shown 17 ms before the compositor says it is ready, and Files there has four rounded corners and a soft shadow. So the painter's frames work in the VM.
  - But Demo's lower corners have never been seen in the VM: it is placed so that its bottom edge sits under the strip in every picture. On the lab machine it is placed in the middle of a larger screen, so its lower edge shows for the first time.
  - So either the painter's pictures are absent on the lab machine (the first reading), or they are there and a framed window's lower corners are simply not rounded and its lower shadow not drawn, a fault of the frame that no check has looked at.
  - The lab session's journal line 'painter: switched to set' tells the two apart. The thin band to Demo's right is Tasks behind it, which is wider: not a fault.
- 2026-12-22T07:55Z assigned: compositor agent
- 2026-12-22T07:55Z From the OS coordinator, on the live session (its message, 2026-12-22T07:48Z): a second picture two minutes later is the same, so 'never', not 'late'. The painter bound its global and its set was switched in; no refused, failed or gone line; its process is alive. Demo's bar has a title, which the fallback never draws.
  - So the painter's pieces are in use and the first reading (the fallback frame) is very likely wrong. What is left: a framed window's lower corners are not cut, and perhaps its lower shadow not drawn, on a real GPU or everywhere.
  - Given to the compositor's agent, with the OS coordinator's offer of further readings from the session.
- 2026-12-22T07:56Z started
