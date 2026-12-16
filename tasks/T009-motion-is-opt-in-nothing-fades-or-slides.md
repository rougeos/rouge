---
id: T009
title: Motion is opt-in: nothing fades or slides in by default
status: in-progress
owner: motion agent
area: kit
created: 2026-12-16
updated: 2026-12-16T22:45Z
---

## Goal

The owner saw the Files and Messages content fade in ("I said I didn't want these kind of animations for now") and then decided: "Can we disable the 'default fade' behavior across the board? It should be opt-in, not opt-out." The renderer's default fade and spring are turned off at the root.

## Done when

- [ ] Reproduced on drawn frames; the cause stated.
- [ ] The default turned off once, for every element, including those the renderer builds itself.
- [ ] A check for every canvas entry: the first frame that shows it is its settled picture.
- [ ] A list of what moved only by default and no longer does.
- [ ] Checked by the orchestrator and on `main`.

## Log

- 2026-12-16T22:45Z started
