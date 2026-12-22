---
id: T380
title: desktop check: gles layer_first fails when it is the first gles step after the warm-up
status: in-progress
owner: t365-desktop-time
area: kit
created: 2026-12-22
updated: 2026-12-22T01:36Z
---

## Goal

The headless check's gles layer_first fails its 50 ms first-frame bound (68 to 71 ms) whenever it is the first gles step after the warm-up, in whichever part the step list puts it there: on the scroll branch's run 50942717909 (part 2) and its re-run, and on T375's branch (part 1, twice).

The warm-up (T365) maps an ordinary window and takes a picture; it never maps a layer surface.

Find what the first use is, make the warm-up pay it if it is a cost of the test set-up only, and make sure that whatever step comes first on a renderer passes, so that a new step cannot bring this back.

## Done when

- [ ] Reproduced on main: gles, the warm-up, then layer_first first; the failing line pasted.
- [ ] The first use named, from the compositor's frame log or another measurement; if a real session pays it too, said so.
- [ ] The warm-up covers it, and layer_first passes when first after the warm-up.
- [ ] A mode or proof that every step with a first-frame bound passes when first after the warm-up.
- [ ] One desktop run green on the branch's head.

## Log

- 2026-12-22T01:36Z Started on kit/layer-first-warm-up from main. The remote machine's container cannot build the compositor (no libseat, libinput, gbm, libdrm or systemd headers, and no sudo to add them), so the reproduction runs in an OrbStack build machine that has them, through the shared lock.
