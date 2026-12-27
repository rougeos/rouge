---
id: T1185
title: Launcher: after a change of scale the hidden panel stops drawing until it is opened
status: done
owner: t1185-launcher-scale
area: kit
created: 2026-12-24
updated: 2026-12-24T05:05Z
---

## Goal

Found in T1068's work; the fault is older and belongs to the launcher (T972).

At a change of scale that leaves the screen shorter than the launcher's panel (680 points), the hidden panel stops drawing until it is opened once. So the first picture at the key can be out of date. Seen at 1200 x 800, from scale 1 to 1.25.

What happens: the compositor configures 704 x 640, the renderer acknowledges it and then asks for 704 x 680 again. The compositor answers only when the size changed, so nothing comes, and the renderer waits for an answer.

A screen that is short from the start is right: the panel asks for 704 x 640 itself and opens in 17.7 ms.

The check launcher.right-at-another-scale passes over the fault: the color it takes as the opaque one is another one there than at scale 1.

## Done when

- [x] The compositor answers every size the launcher's surface asks for with a configure, also when the size it may have did not change; a check of the compositor fails without it
- [x] launcher.right-at-another-scale judges the panel's opaque color after the change of scale, and is seen to fail without the repair
- [x] The blur turned on or off while the panel is hidden, after such a change of scale, is heard without opening it first; a check
- [x] Checked by the coordinator and on main

## Log

- 2026-12-24T02:34Z started
- 2026-12-24T02:35Z assigned: t1185-launcher-scale
- 2026-12-24T02:37Z Cause read in the code: the panel asks 704x680 after being configured 704x640; the compositor answers only a changed size, and the renderer holds its frame until a configure. Base has no launcher material (T1068 not in it); the blur item is checked in a job over kit/t1068-on-g.
- 2026-12-24T02:39Z The branch starts from T1068's (c9d304e48) and not from the joint tree: the blur the third check is about comes with T1068. The brief named the wrong start; the agent found it before writing code.
- 2026-12-24T02:40Z Repair written on top of kit/t1068-on-g (f251916c4, pushed to kit/t1185-launcher-scale). Two hosted jobs started: the compositor's steps, unit tests and clippy; the launcher part with the renderer patch, with and without the repair.
- 2026-12-24T02:55Z gh-51493835764 (arm64, renderer patch): launcher part 25 pass with the repair; without it launcher.hears-the-blur-unopened-at-another-scale and launcher.right-at-another-scale fail (opaque [33,34,37] against [24,24,24]).
  - Trace: the exchange at the change of scale ends after two configures.
  - On a screen shorter than the panel the renderer keeps asking 680 once per change of content, each answered with 640: its work area is stale.
- 2026-12-24T03:00Z checked: The compositor answers every size the launcher's surface asks for with a configure, also when the size it may have did not change; a check of the compositor fails without it
- 2026-12-24T03:00Z checked: launcher.right-at-another-scale judges the panel's opaque color after the change of scale, and is seen to fail without the repair
- 2026-12-24T03:00Z checked: The blur turned on or off while the panel is hidden, after such a change of scale, is heard without opening it first; a check
- 2026-12-24T03:00Z gh-51493805760 (arm64): 28 launcher and layer-surface steps on each painter, 2004 pass, 0 fail; without the repair the three T1185 lines fail on both painters; 307 unit tests pass; clippy finds nothing.
  - Head 4a061ef84 on kit/t1185-launcher-scale, on kit/t1068-on-g 2cf05c8d1. Ready for the coordinator.
- 2026-12-24T03:00Z checked: Checked by the coordinator and on main
- 2026-12-24T03:00Z unchecked: Checked by the coordinator and on main
- 2026-12-24T04:20Z blocked: waits for the seventh tree's landing
- 2026-12-24T05:05Z checked: Checked by the coordinator and on main
- 2026-12-24T05:05Z done

## Result

On main in c51ae4260: the launcher's surface is answered for every size it asks for, so the hidden panel draws again after a change of scale; kit run 51506102329 and desktop run 51506106486, read job by job (Linux on both processors, macOS).
