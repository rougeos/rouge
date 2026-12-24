---
id: T1185
title: Launcher: after a change of scale the hidden panel stops drawing until it is opened
status: in-progress
owner: t1185-launcher-scale
area: kit
created: 2026-12-24
updated: 2026-12-24T02:39Z
---

## Goal

Found in T1068's work; the fault is older and belongs to the launcher (T972).

At a change of scale that leaves the screen shorter than the launcher's panel (680 points), the hidden panel stops drawing until it is opened once. So the first picture at the key can be out of date. Seen at 1200 x 800, from scale 1 to 1.25.

What happens: the compositor configures 704 x 640, the renderer acknowledges it and then asks for 704 x 680 again. The compositor answers only when the size changed, so nothing comes, and the renderer waits for an answer.

A screen that is short from the start is right: the panel asks for 704 x 640 itself and opens in 17.7 ms.

The check launcher.right-at-another-scale passes over the fault: the color it takes as the opaque one is another one there than at scale 1.

## Done when

- [ ] The compositor answers every size the launcher's surface asks for with a configure, also when the size it may have did not change; a check of the compositor fails without it
- [ ] launcher.right-at-another-scale judges the panel's opaque color after the change of scale, and is seen to fail without the repair
- [ ] The blur turned on or off while the panel is hidden, after such a change of scale, is heard without opening it first; a check
- [ ] Checked by the coordinator and on main

## Log

- 2026-12-24T02:34Z started
- 2026-12-24T02:35Z assigned: t1185-launcher-scale
- 2026-12-24T02:37Z Cause read in the code: the panel asks 704x680 after being configured 704x640; the compositor answers only a changed size, and the renderer holds its frame until a configure. Base has no launcher material (T1068 not in it); the blur item is checked in a job over kit/t1068-on-g.
- 2026-12-24T02:39Z The branch starts from T1068's (c9d304e48) and not from the joint tree: the blur the third check is about comes with T1068. The brief named the wrong start; the agent found it before writing code.
