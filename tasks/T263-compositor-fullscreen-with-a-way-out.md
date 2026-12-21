---
id: T263
title: Compositor: fullscreen with a way out that never depends on the app
status: in-progress
owner: compositor agent
area: kit
created: 2026-12-19
updated: 2026-12-21T00:42Z
---

## Goal

A window can be fullscreen in our compositor, and a person can always leave it without the app's help (an owner's principle: an app can never trap the user). A minimal fullscreen was added beside the shape protocol (T120) to test its rules and came back from two outside readings with faults each time: decisions read from the state the client asked for and not the one in force, a restore rectangle lost between maximize and fullscreen, a window dragged out of fullscreen snapping back at the client's next commit, a client that never acknowledges staying fullscreen. The coordinator took it out of that change. This task builds it on one rule: the compositor's own mode for a window (normal, maximized, fullscreen, with one saved place and size) is the truth, for drawing, hit-testing and placement; the client's acknowledgement only decides when its buffer's size follows. A window the compositor has taken out of fullscreen is out, whatever its client does.

## Done when

- [ ] A half-page design of the window's mode and its transitions (request, configure, acknowledge, commit, unmap, the modifier drag, a client that never answers), read by the coordinator before the build.
- [ ] Built with checks first: every sequence of maximize, fullscreen and back keeps the saved place and size; a client that never acknowledges; a client that has stopped reading is taken out by the modifier drag and stays out; unmap and map again; client-chosen sizes near the integer limits.
- [ ] Read by both outside reviewers before the image's pin carries it; checked by the coordinator and on main.

## Log

- 2026-12-21T00:42Z started
- 2026-12-21T00:42Z Started: design first (mode, transitions, the guarantee, layers, findings answered), to the coordinator before any code.
