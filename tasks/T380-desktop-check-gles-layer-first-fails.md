---
id: T380
title: desktop check: gles layer_first fails when it is the first gles step after the warm-up
status: done
owner: t365-desktop-time
area: kit
created: 2026-12-22
updated: 2026-12-22T01:57Z
---

## Goal

The headless check's gles layer_first fails its 50 ms first-frame bound (68 to 71 ms) whenever it is the first gles step after the warm-up, in whichever part the step list puts it there: on the scroll branch's run 50942717909 (part 2) and its re-run, and on T375's branch (part 1, twice).

The warm-up (T365) maps an ordinary window and takes a picture; it never maps a layer surface.

Find what the first use is, make the warm-up pay it if it is a cost of the test set-up only, and make sure that whatever step comes first on a renderer passes, so that a new step cannot bring this back.

## Done when

- [x] Reproduced on main: gles, the warm-up, then layer_first first; the failing line pasted.
- [x] The first use named, from the compositor's frame log or another measurement; if a real session pays it too, said so.
- [x] The warm-up covers it, and layer_first passes when first after the warm-up.
- [x] A mode or proof that every step with a first-frame bound passes when first after the warm-up.
- [x] One desktop run green on the branch's head.

## Log

- 2026-12-22T01:36Z Started on kit/layer-first-warm-up from main. The remote machine's container cannot build the compositor (no libseat, libinput, gbm, libdrm or systemd headers, and no sudo to add them), so the reproduction runs in an OrbStack build machine that has them, through the shared lock.
- 2026-12-22T01:40Z Reproduced (build machine, fresh shader cache, --renderer gles --only layer_first): it passes there at 25 to 32 ms, since that machine is faster, and the same shape as the runner's 68.
  - With Mesa's shader cache already holding what layer_first compiled: 0 ms. With the cache off: 32 ms every time.
  - The compositor's frame log: the frame that draws the background takes 30.8 ms to draw, where an empty frame takes 6 ms.
  - The runner's line (T375 branch, part 1, twice): FAIL gles: a background's first buffer: its frame callback and presented within 50 ms (three frames): done 1 presented 1 discarded 0 after 68 68.
- 2026-12-22T01:40Z checked: Reproduced on main: gles, the warm-up, then layer_first first; the failing line pasted.
- 2026-12-22T01:40Z The first use: on llvmpipe, the first frame with a buffer that covers the whole output compiles a variant of its own. A fullscreen window in the warm-up pays it as well (layer_first then at 1 ms), so it is not specific to layer surfaces.
  - The warm-up's 64-pixel window never paid it. Mesa keeps the result in its shader cache on disk, which is why the step passed whenever an earlier gles step (run, shell) had drawn something full-size.
  - A real session: smithay links its GL programs when the renderer starts; llvmpipe compiles per draw state at first use. On a GPU this is most likely small, but it is not measured here.
- 2026-12-22T01:40Z checked: The first use named, from the compositor's frame log or another measurement; if a real session pays it too, said so.
- 2026-12-22T01:43Z The fix, on kit/layer-first-warm-up (44acf064, merged with main as cc508570, pushed; one desktop run):
  - The warm-up maps a background layer over the whole output, as layer_first does, after its window, and takes a picture of each.
  - Each step starts from its own copy of Mesa's shader cache as its renderer's warm-up left it, and from nothing an earlier step compiled. So the order of the steps, which the parts change whenever a step is added or weighed, cannot change a step's timings: every step is, for the cache, first after the warm-up, on every run. This is the property for the future, held by every run rather than by a separate mode.
  - Shown locally: with the old warm-up and the new per-step caches, layer_first after run and shell pays 26 ms (it was 0 when shell's compile carried over). With the new warm-up, layer_first alone and first: 4 ms, then 0.
  - scale_after's weight is added (from T375), which puts gles layer_first first in part 1: the run exercises the order that failed.
  - A full local run of both renderers with the per-step caches is going, to see whether any other step leaned on an earlier one's compile.
- 2026-12-22T01:43Z checked: The warm-up covers it, and layer_first passes when first after the warm-up.
- 2026-12-22T01:50Z Desktop run 50947229734 at cc508570: green, 63 of 63 steps over the four parts, 6m26s from push to verdict.
  - Part 1 now has gles layer_first first after the warm-up, the order that failed: 'after 1 1' where it was 68 ms.
  - No UNJUDGED line.
  - The kit run that the merge of main started (50947229877) ended in seconds with nothing built: T375 at work.
- 2026-12-22T01:50Z checked: One desktop run green on the branch's head.
- 2026-12-22T01:57Z The full local run of both renderers with the per-step shader caches (build machine, the branch's script before scale_after's weight): 63 of 63 steps, 1308 checks passed, 0 failed, no UNJUDGED line. So no other step leaned on an earlier step's compile, at least at that machine's speed.
- 2026-12-22T01:57Z checked: A mode or proof that every step with a first-frame bound passes when first after the warm-up.
- 2026-12-22T01:57Z checked: Reproduced on main: gles, the warm-up, then layer_first first; the failing line pasted.
- 2026-12-22T01:57Z checked: The first use named, from the compositor's frame log or another measurement; if a real session pays it too, said so.
- 2026-12-22T01:57Z checked: The warm-up covers it, and layer_first passes when first after the warm-up.
- 2026-12-22T01:57Z checked: A mode or proof that every step with a first-frame bound passes when first after the warm-up.
- 2026-12-22T01:57Z checked: One desktop run green on the branch's head.
- 2026-12-22T01:57Z done

## Result

On main (fa8e1340, from cc508570).

Cause: on the software GPU, the first frame with a buffer covering the whole output compiles a shader variant of its own (about 30 ms on a build machine, 68 on a runner). The warm-up's small window never paid it, and Mesa's shader cache on disk carried it from whichever step paid it to the later ones. So one check's 50 ms bound depended on the order of the steps, which any new step changes.

Fix: the warm-up draws a full-output background too, and each step starts from its own copy of the shader cache as the warm-up left it.

Read: the workflow run on the order that failed, green on four parts, the check at 1 ms (it was 68); a full local run of both renderers with the per-step caches, 63 of 63 steps, 1308 passes, none failed.

Not measured: what a real session pays at its first full-screen frame on a real GPU.
