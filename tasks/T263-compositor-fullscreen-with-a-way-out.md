---
id: T263
title: Compositor: fullscreen with a way out that never depends on the app
status: in-progress
owner: compositor agent
area: kit
created: 2026-12-19
updated: 2026-12-21T00:58Z
---

## Goal

A window can be fullscreen in our compositor, and a person can always leave it without the app's help (an owner's principle: an app can never trap the user). A minimal fullscreen was added beside the shape protocol (T120) to test its rules and came back from two outside readings with faults each time: decisions read from the state the client asked for and not the one in force, a restore rectangle lost between maximize and fullscreen, a window dragged out of fullscreen snapping back at the client's next commit, a client that never acknowledges staying fullscreen. The coordinator took it out of that change. This task builds it on one rule: the compositor's own mode for a window (normal, maximized, fullscreen, with one saved place and size) is the truth, for drawing, hit-testing and placement; the client's acknowledgement only decides when its buffer's size follows. A window the compositor has taken out of fullscreen is out, whatever its client does.

## Done when

- [x] A half-page design of the window's mode and its transitions (request, configure, acknowledge, commit, unmap, the modifier drag, a client that never answers), read by the coordinator before the build.
- [ ] Built with checks first: every sequence of maximize, fullscreen and back keeps the saved place and size; a client that never acknowledges; a client that has stopped reading is taken out by the modifier drag and stays out; unmap and map again; client-chosen sizes near the integer limits.
- [ ] Read by both outside reviewers before the image's pin carries it; checked by the coordinator and on main.

## Log

- 2026-12-21T00:42Z started
- 2026-12-21T00:42Z Started: design first (mode, transitions, the guarantee, layers, findings answered), to the coordinator before any code.
- 2026-12-21T00:43Z Design written in desktop/compositor/docs/window-frames.md (section 'Fullscreen and maximize: the window's mode'), kit/t120 at 71b9e1a8 [skip ci], main merged first. Sent to the coordinator; waiting for its answer before any code.
- 2026-12-21T00:43Z checked: A half-page design of the window's mode and its transitions (request, configure, acknowledge, commit, unmap, the modifier drag, a client that never answers), read by the coordinator before the build.
- 2026-12-21T00:44Z checked: A half-page design of the window's mode and its transitions (request, configure, acknowledge, commit, unmap, the modifier drag, a client that never answers), read by the coordinator before the build.
- 2026-12-21T00:44Z The design (desktop/compositor/docs/window-frames.md, 'Fullscreen and maximize: the window's mode', kit/t120 at 71b9e1a8) is read and agreed by the coordinator: one mode per window (normal, maximized, fullscreen with where it goes back to) and one saved rectangle, changed only by the compositor and deciding placement, drawing and hits; the client's acknowledgement decides only when its buffer follows; until then a black backdrop (into fullscreen) or a crop (out of it); a window taken out by the person is out at once. Rulings: the taken-out mark is the client's, so that a client cannot answer with a new fullscreen window, and holds until the person next presses or types in one of its windows; popups stay above; no variant for minimize until the owner's answer; all of it in one file for the outside reviews.
- 2026-12-21T00:47Z Design agreed with four rulings (the mark is the client's; popups above a fullscreen window and the overlay keeps the pointer; the backdrop shows the default pointer and the drag works from it; no minimize). Building in src/mode.rs; checks first.
- 2026-12-21T00:52Z Checks first: step 'modes' (rows R1-R14, the orders, the guarantee, layers, popup, backdrop, frame time); on the code before the mode, the first 34 failed (the layers part needed a shell process of the check's own, fixed). src/mode.rs written and wired (requests, zoom, the drag, unmap, map, commit, refit, clip, backdrop, the client's mark, the default pointer over no client's surface). Running.
- 2026-12-21T00:56Z Found and fixed a deadlock the new hit-testing exposed: surface_under held the layer map's lock while hitting windows, and the clip of a maximized window asks for the usable area, which takes that lock (seen with gdb in the build machine, installed there for it). The map is now locked per look.
- 2026-12-21T00:58Z modes step: 39 of 40 pass locally on pixman after the fixes (pixels read away from the pointer; the last was the check counting a click as one button event). Full suites next.
