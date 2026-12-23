---
id: T820
title: Framework: several windows in one app
status: in-progress
owner: t258-painter, after T808
area: kit
created: 2026-12-23
updated: 2026-12-23T21:02Z
---

## Goal

An app shows more than one window at once, from one process.

Today a second <Window> is not drawn; the app's log says so. Files needs it for New Window, and the apps' design round for windows and pop-outs stands on it.

The renderer can already open several windows on one app's state. What has one window today is ours: the React root, the protocol, the core's tree, the backend, and what addresses a window from outside (the checks, the inspect interface, the focused window's commands). The study is section 3 of kit/docs/proposals/app-lifetime.md.

It shares its ground with T808 (several desktop surfaces from one program): several roots in one tree, each with its own layout and frames. So T808's protocol is written to serve both, and this comes right after it.

## Done when

- [ ] An app renders any number of <Window>, each with its key, title, size and close; closing one leaves the others, and the last one ends the app as today
- [ ] Every event, overlay, focus, spell check and drag belongs to its own window; a change in one does not redraw another (measured)
- [ ] A command acts on the focused window; a window of the same app can be asked for by its key instead of being opened twice
- [ ] What moving a view into a window of its own keeps and loses is written for app authors, with an example whose state lives above both windows
- [ ] The memory and the time of a second and a third window are measured on Linux
- [ ] Green on arm64, x86_64 and macOS; the apps coordinator has the interface before the design round closes

## Log

- 2026-12-23T19:36Z started
- 2026-12-23T19:36Z The page first: how an app shows several windows, what it writes, and what each layer changes. Nothing is built. It stands on tree D, which has the surfaces of T808.
- 2026-12-23T19:40Z A trial runs on a hosted runner (gh-51421397866): the renderer's two ways to open further windows, against a process for each.
  - It reads the memory, the time to the first frame, and whether a change in one window draws the others again.
  - Read in the renderer already: windows that share the app's state are all drawn again at each change, so the way named in app-lifetime.md, section 3, does not fit this task. Windows with a state of their own over our one tree do, as the surfaces are built.
- 2026-12-23T20:11Z The trial's first figures (gh-51421397866, arm64, drawn by the processor; windows of 600 × 440, the renderer alone).
  - Each window after the first adds 9 to 12 MB and is on screen 21 ms after it is asked for.
  - Ten changes in one window ran another's view ten times where windows share the app's state, and not once where each has its own: the design takes the second.
  - Not read: the first window's own time, and the graphics card's path. A faulty counter of the trial waited 20 s for the first; it is repaired and runs again as gh-51427645867.
- 2026-12-23T20:43Z The page is written and pushed: kit/docs/proposals/several-windows.md, bd55fcd4f on kit/t820-windows. Six points in it wait for the coordinator's ruling; no code before that.
  - The repaired trial (gh-51427645867, arm64, drawn by the processor, the renderer alone, windows of 600 × 440): one window 78 MB, two 88, three 99, five 119; a window more is on the screen after 22 ms; ten changes in one draw nothing in the others, and ten times each where the windows share a state.
  - Not leaking: 89.5 MB after 20 windows had come and gone, 89.7 after 60.
  - Not read: the graphics card's path. The program ended without a word there, as the machine has no card; it is for the test PC after step 2.
- 2026-12-23T20:43Z The design page (bd55fcd4f on kit/t820-windows) is accepted by the coordinator, all six points, with two additions:
  - A window that a commit adds counts as open from that commit on, so an app does not end between its last window and the next.
  - A launch waits for the app's answer at most half a second; then the window used last comes forward.
  - Step 1 starts: an app's one window on the ground that several surfaces share, with nothing to see.
- 2026-12-23T20:44Z The page is accepted (#8115); the rulings are in it, on kit/t820-ground from the joint tree. Sections 1 to 3 are sent to the apps coordinator.
  - Asked of the kit coordinator for step 3: under today's rule a window that is open already, named after the 500 ms, stays behind and asks for attention, while a new one comes in front (activation.rs, read).
  - Step 1 starts: an app's one window becomes a root with a state of its own.
- 2026-12-23T20:46Z The apps coordinator read sections 1 to 3 (#8119): the ids, each window's own size and the handover in one commit fit Files. Three additions came of it, in the page and sent to the kit coordinator: the close of any window waits for the app while work is under way; the old window stays until the new one is drawn also when others are open; a launch is answered by what its handler returns.
  - For T949 (#8121), room to leave in step 2: a window's first frame, its focus and its input name their window; focus says whether a press on that window caused it; a key or a press carries the time it began.
- 2026-12-23T21:02Z Step 1 is written on kit/t820-ground (not compiled yet: a hosted job of this branch is still going, and nothing compiles on the Mac).
  - The app's own window is a root of the tree, drawn by root as shell surfaces are; `<Window>` is an element at the top and takes `id` and `title`. The React package's tests pass (151), and the types.
  - A change to the page's section 5, with its reasons to come with the trial's figures: the app's own window keeps the app's own state, and only further windows get a state of their own.
  - Ruled today and written into the page: a window that is not the last asks only when the work under way is its own (kit coordinator); a window replaced before its first frame keeps the old one on the screen, within the same 500 ms (asked by Files, T1035).
