---
id: T476
title: Idle cost: Messages with its message field focused uses 25 to 45% of a processor while nothing moves
status: in-progress
owner: t042-rebase
area: kit
created: 2026-12-22
updated: 2026-12-22T13:02Z
---

## Goal

Found while measuring the list's Range events (T471), on main: the Messages prototype at rest, with its message field focused and nothing moving, uses 25 to 45% of a processor.

Measured by the agent on the remote machine: about 10 frames a second, each taking 5 to 8 ms to encode. With the search field focused instead: 1 to 4% (0.2 ms a frame). A small app with a focused growing field: 0.3 to 1%.

So a focused field keeps frames coming (the caret, most likely), and in Messages each of those frames costs a whole expensive scene. An app left open with the caret in its field would drain a laptop's battery for nothing.

## Done when

- [ ] The cause named with measurements: what asks for the frames (the caret's blink, something else), and what makes each frame cost 5 to 8 ms in Messages and 0.2 ms elsewhere (the long list, the translucent header's blur, a whole-window repaint for a caret-sized change).
- [ ] Fixed in the library where the fault is general: a blinking caret repaints what it must and no more; an idle app with a focused field stays near the small app's 1% in Messages too.
- [ ] A check that fails before the fix: CPU time of the app's process over a few idle seconds with a field focused, in Messages or a fixture with the same expensive parts; in a part and a shard, unjudged on a runner the speed gauge finds slow.
- [ ] Checked by the coordinator and on main; the apps' coordinator told.

## Log

- 2026-12-22T13:02Z started
- 2026-12-22T13:02Z Started on kit/T476-idle-caret (from origin/main).
  - What is known before measuring:
  - The caret's blink is a 1 s cycle with four held steps in each fade (docs/caret.md): about 10 changes a second, which matches the 10 frames a second seen in both fields. So the frames are most likely the caret's, in either field; what differs is the cost of each.
  - The T471 measurements used the CPU painter (the checks' default). Part of the question is whether the shipped painter pays the same.
  - First measurement (remote run 20261222-130239-3dab): Messages at rest, message field or search field focused, long or short thread, nothing focused; CPU, GPU and shipped painters. Each frame recorded with the renderer's path, damage, paint hits and misses, through a scratch line in the probe on the remote only.
