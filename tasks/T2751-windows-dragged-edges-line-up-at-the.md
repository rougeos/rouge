---
id: T2751
title: Windows: dragged edges line up at the speed macOS allows, and on the dock's real edge
status: in-progress
owner: kit-coordinator
area: kit
created: 2026-12-30
updated: 2026-12-30T15:33Z
---

## Goal

The owner, 2026-12-29, using the M1 laptop (image 28), of windows that line up with edges: "Only works at very slow speed, let's match macOS." "Aligns too high with the dock (it should be the actual dock edge, not its shadow)."

It is built in desktop/compositor/src/align.rs (T451). A drag faster than 250 points a second passes an edge without being held.

## Done when

- [ ] A window dragged at an ordinary speed holds where edges line up, as on macOS, and a fast drag still passes; what macOS does is measured, not guessed
- [x] Beside the dock a window lines up with the dock's own edge, not with its shadow
- [ ] The owner has tried it on the M1 laptop

## Log

- 2026-12-30T07:21Z started
- 2026-12-30T07:26Z Waiting for the macOS test machine's screen: T2749 is posting events on it. Meanwhile: the dock part is being written (the compositor already knows the dock's drawn edge from the part it takes the pointer on; no new protocol word).
- 2026-12-30T09:07Z Took over from the agent that was cut off: found the dock-edge change committed, not pushed, its job red; a probe for measuring macOS written and not yet run. Measuring macOS now.
- 2026-12-30T09:29Z macOS measured on the test machine (posted events, scale 1):
  - a drag holds up to about 300 points a second and passes from about 350, the same from either side and at the screen's side; it holds about 32 points of pointer travel; it lines up 1 point short of the Dock's drawn edge.
  - Ours passes over 250 points a second, measured over 50 ms. Now setting ours.
- 2026-12-30T09:31Z Set the speed that passes to 300 points a second (was 250) and recorded the measurement in the proposal; the dock's edge is checked at the bottom and at the left side (head bcfe0341df on the branch). A hosted job runs the alignment check, then each change taken out.
- 2026-12-30T10:00Z Hosted job gh-52724504161 on head aee7f8a917: the alignment check passes (75 passes); with the speed back at 250 the 275 a second line fails; without the dock's edge the four dock lines fail.
  - The red job before was the check's own window, too narrow to press.
  - Left: the coordinator's join, and the owner's try on the M1 laptop with its trackpad. If a comfortable drag still passes there, the speed that passes is the value to raise: posted events cannot show what a real trackpad does.
- 2026-12-30T10:00Z checked: Beside the dock a window lines up with the dock's own edge, not with its shadow
- 2026-12-30T10:01Z Read by the coordinator at aee7f8a917: right, and in Build 81.
  - Beside the dock, a window lines up with the dock's own edge.
  - The speed at which a drag passes is 300 points a second, as measured on macOS (it was 250). That is a small change. Whether it is enough on the laptop's trackpad only a try there can say; the value can be changed there while the desktop runs.
- 2026-12-30T15:33Z What is built of this is on main with the desktop's 81st build (c0b80c9d85) and reaches a computer with image 33. Open until its last points are seen there.
