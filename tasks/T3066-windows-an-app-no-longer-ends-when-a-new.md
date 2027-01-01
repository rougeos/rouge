---
id: T3066
title: Windows: an app no longer ends when a new window is read before its first picture
status: in-progress
owner: kit-coordinator
area: kit
created: 2027-01-01
updated: 2027-01-01T19:14Z
parent: T3027
---

## Goal

An app ended by itself as one of its windows closed and the next one opened. Seen once in the checks of main with desktop 91, and then under heavy load in 9 of 240 tries on both processors. Without load: 0 of 300.

The renderer is asked where things stand in a window that has opened and has no picture yet. It looks for a place that is not there, and the whole app ends.

The checks ask that through their own interface. A screen reader or another client of the accessibility bus cannot cause this: the tree it gets is built only once the window has its picture.

A client's text selection in a covered window that was rebuilt can reach the same fault by another way; the repair covers it too.

A window that is not drawn yet answers that it has nothing, or a moment later, and the app goes on.

## Done when

- [x] It is known who can cause it: only the checks' own interface, or a screen reader and the accessibility bus too
- [x] Reading a window that has opened and is not drawn yet no longer ends the app, in a check that is red before, on both processors
- [x] The same repeats under load, 240 of 240 without an end

## Log

- 2027-01-01T13:56Z started
- 2027-01-01T13:56Z Who can cause it (by reading the renderer at the pin): not a screen reader or an accessibility bus client, on Linux or on macOS.
  - Their first request only asks for activation and gets a placeholder; the tree is then built only once the window has been painted (the same guard covers later updates).
  - The unguarded path is the renderer's whole-tree read, used by the checks' own interface (the tooling tree dump) and the popup inspection. Repair: give that read the same guard; goes with the next move of the pin after desktop 92. Still to settle: a client's action between a rebuild and its paint.
- 2027-01-01T13:59Z Checks written on kit/undrawn-window: a window committed and not drawn has no tree; a client's text selection on a field that a rebuild moved, before the next frame, is refused. Running without and with the proposed renderer patch on both processors.
- 2027-01-01T13:59Z reworded the goal; it was:
  - An app ended by itself as one of its windows closed and the next one opened. Seen once in the checks of main with desktop 91, and then under heavy load in 9 of 240 tries on both processors. Without load: 0 of 300.
  - The renderer is asked where things stand in a window that has opened and has no picture yet. It looks for a place that is not there, and the whole app ends.
  - The checks ask that through their own interface. A screen reader asks the same of every window that opens, so a person who uses one could lose an app this way. Whether that is so is the first thing to find out.
  - A window that is not drawn yet answers that it has nothing, or a moment later, and the app goes on.
- 2027-01-01T14:13Z Repeats with the proposed renderer patch, under load: 240 of 240 without an end (120 arm64: gh-53148607620; 120 x86_64: gh-53148620532).
- 2027-01-01T14:13Z checked: The same repeats under load, 240 of 240 without an end
- 2027-01-01T14:13Z checked: It is known who can cause it: only the checks' own interface, or a screen reader and the accessibility bus too
- 2027-01-01T14:33Z Checks red without the proposed renderer patch and green with it, on both processors (gh-53151326540 arm64, gh-53151337226 x86_64).
  - A window committed and not drawn: the read ends the app at the renderer's view.rs:135.
  - The client's case is real too, in a runtime test: a text selection asked of a field that a rebuild moved, before the next frame, ends it the same way. The patch covers both.
  - The checks are kit-backend-rune's view.rs undrawn_tests; they stay red on a build without the patch, so the branch lands with the pin that carries it.
- 2027-01-01T14:33Z checked: Reading a window that has opened and is not drawn yet no longer ends the app, in a check that is red before, on both processors
- 2027-01-01T14:35Z Every other action a client can ask, read in the renderer: none reads a box that has not been drawn. No further guard.
- 2027-01-01T14:36Z Repaired and read: 240 of 240 under load on both processors, where 9 of 240 ended before. No other action of a screen reader has the same gap. It needs a move of the renderer's pin, with its own whole runs, and goes first into desktop 93
- 2027-01-01T15:25Z In desktop 93's first whole run (53153132819): 41 jobs green, both new checks green on arm64 and x86_64, macOS green with the new renderer pin. Its one red is T3057's. Left: 93 on main
- 2027-01-01T19:14Z On main with desktop 93 (7ee7867797). It is looked at once on image 43, then closed
