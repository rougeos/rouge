---
id: T009
title: Motion is opt-in: nothing fades or slides in by default
status: in-progress
owner: motion agent
area: kit
created: 2026-12-16
updated: 2026-12-16T23:26Z
---

## Goal

The owner saw the Files and Messages content fade in ("I said I didn't want these kind of animations for now") and then decided: "Can we disable the 'default fade' behavior across the board? It should be opt-in, not opt-out." The renderer's default fade and spring are turned off at the root.

## Done when

- [x] Reproduced on drawn frames; the cause stated.
- [ ] The default turned off once, for every element, including those the renderer builds itself.
- [ ] A check for every canvas entry: the first frame that shows it is its settled picture.
- [ ] A list of what moved only by default and no longer does.
- [ ] Checked by the orchestrator and on `main`.

## Log

- 2026-12-16T22:45Z started
- 2026-12-16T22:46Z Reproduced on drawn frames: on a switch to Files or Messages in the canvas, the whole stage fades in over about 22 frames (opacity 0.15 to 1.0). Cause: the scroll bar's wrapper in the renderer takes the scroll area's transition, leaving the scroll area itself on the renderer's default fade. A setting that makes presence opt-in is committed on a local branch of the renderer fork; the backend turns it on. Now measuring before/after with the new first-frame and settled checks.
- 2026-12-16T22:46Z checked: Reproduced on drawn frames; the cause stated.
- 2026-12-16T23:26Z Renderer setting committed on a local branch of the fork (not pushed): App::presence_opt_in, with a small test. Kit builds against it with an uncommitted local override. Running the first-frame and settled checks on main's backend and on the fix, for before/after numbers.
