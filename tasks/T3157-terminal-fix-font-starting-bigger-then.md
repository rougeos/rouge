---
id: T3157
title: Terminal: fix font starting bigger then shrinking when moving tabs or views
status: in-progress
owner: kit-coordinator
area: kit
created: 2027-01-02
updated: 2027-01-02T03:45Z
---

## Goal

Fix a visible font-scaling glitch in Terminal where the terminal text starts noticeably larger and then shrinks down when moving/switching/reordering tabs or moving the terminal view (observed on the M1 Air).

The owner, 2027-01-01: "Also on the terminal: when moving that, there's a weird scaling effect where the font starts bigger and then gets smaller."

Suspected root cause to verify (kit/crates/backend-rune/src/terminal.rs:71, 352-355, 581):
- Place initializes with hardcoded scale: 1.0 and draws the first frame using fit(asked, advance, 1.0) — which rounds cell advance to whole 1x pixels and scales the font size up proportionally — before on_layout_any fires with the real window scale (e.g. 2.0 on M1 Air) and triggers a rebuild that shrinks the font back to the true 2x-fitted size.
- Also check whether tab reordering / pane reparenting remounts TerminalView (resetting Place.scale to 1.0), and whether dragging the Terminal window or resizing under shrink mode (drawn_at=2 vs scale=1.777) triggers any transient font scale jump.

## Done when

- [ ] Root cause reproduced and confirmed (initial Place.scale=1.0 on mount/tab-move/reparent and/or window move under 2x / shrink scaling)
- [ ] TerminalView initializes with the real window scale before its first painted frame (and preserves scale cleanly across tab moves, switches, and window drags) with zero font size jump
- [ ] Covered by a regression test at scale 2.0 (and shrink mode) on both architectures

## Log

- 2027-01-02T00:23Z Read in the code: Terminal asks for 11 points. The first frame fits that to whole pixels of an ordinary screen (about 11.7), the next to those of a screen at 2 (about 10.8): about 8 percent smaller. An agent films which moves bring it, and repairs it, for Desktop 96 or 97
- 2027-01-02T00:23Z assigned: t3157-text-size
- 2027-01-02T00:23Z started
- 2027-01-02T00:23Z Owner confirmed (2027-01-01): 'Switching tab.' — confirms TerminalView remounting on tab switch hits Place { scale: 1.0 } on frame 1 before on_layout_any updates scale to 2.0 on frame 2.
- 2027-01-02T00:24Z Start: worktree and code read. Apps says a tab change and a pane move both make the terminal view anew. Filming those off screen first.
- 2027-01-02T00:24Z started
- 2027-01-02T00:26Z Cause read in the code and repaired: a new terminal view drew its first frame as if the screen were at 1. It now takes the window's scale from the view being built. A check for the first frame at 2 and at the shrunk 1440x900 scale is pushed; a hosted job is running it without and with the repair (kit/t3157-text-size).
- 2027-01-02T00:36Z Filmed a tab change off screen at 2 with 11 points, before the repair: the film tool only takes the picture once the new view has settled, so the one big frame is not in its pictures. The proof is the check of the first frame instead. Also tightened that check: the hosted machine's font fits 11 points alike at 1 and 2, so it now picks a size that differs.
- 2027-01-02T00:58Z Repair checked on kit/t3157-text-size (89cb93566f). On a hosted runner the check fails without the repair (first frame fitted for a screen at 1) and passes with it at 2 and at the shrunk 1440x900 scale; the terminal tests and clippy pass. No full kit run yet. Ready for the coordinator.
- 2027-01-02T00:58Z assigned: kit-coordinator
- 2027-01-02T00:58Z Repaired and read by the coordinator (89cb93566f); it goes in with Desktop 97. A terminal's first frame is now fitted to the window's own scale. The check of that frame fails without the repair (9.43 points, then 8.64) and passes with it. At 12 points, the size from Desktop 96 on, the app's font fits both scales alike, so the jump should already be gone there; the repair covers the other sizes. To be seen on the M1 Air
- 2027-01-02T03:45Z On main with desktop 97 (6dded88ba7), for image 47. Left: seen on a real computer with that image
