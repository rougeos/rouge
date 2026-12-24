---
id: T517
title: CPU painter: a blurred layer inside a stage is redrawn whole on any change (checks, the canvas without a GPU)
status: done
owner: t517-blur-share
area: kit
created: 2026-12-22
updated: 2026-12-24T04:52Z
---

## Goal

Found in T476. On the CPU painter, a layer drawn through a buffer of its own that holds a backdrop blur is redrawn whole, blur included, whenever anything inside it changes: a blinking caret costs 38% of a processor in the canvas's Messages entry, 8.5 ms a frame.

Who pays: a frame drawn inside a stage (the canvas, a test entry) on the CPU painter, so our own checks, the canvas in a machine without a GPU, and possibly an app in a VM. Who does not, as measured: an app's own window (Messages: 0.4 to 0.5% on the CPU painter), and anything drawn on a GPU (1 to 3% through Metal, the same as a caret anywhere).

So this is not a fault a person on real hardware meets; it is the speed of our checks and of the canvas without a GPU. It waits behind the bricks.

The costly path is our own fork commit (the CPU painter drawing a backdrop blur inside a layer). The agent's sketch of the fix: damage tracked inside such a layer, about 200 to 300 lines in the renderer fork.

## Done when

- [x] Measured first: what share of our check suites' time and of the canvas's idle cost this path is; if small, closed with that number
- [ ] If worth it: the fix as a proposed fork patch with a count of repainted tiles as its check and the picture suite byte-identical

## Log

- 2026-12-24T02:35Z started
- 2026-12-24T02:35Z assigned: t517-blur-share
- 2026-12-24T02:39Z Method, before any job is spent.
  - A build of the renderer at the pin made for the measurement only (patch kept in the worktree, never landed): around the prerender and composite of a buffered layer that holds a backdrop blur it counts wall and processor time, and compares the layer's tile hashes with the last frame's, to say how much a kept buffer could have skipped. Every frame of the CPU painter writes one line.
  - Whole suites on hosted arm64 runners, not samples: behaviour 1 to 4, conformance, unit-pictures, one job each, each repeated. Ceiling for the wall share: all time of every frame that drew such a buffer, against the suite's wall time.
  - The canvas at rest: every entry, then Messages for 30 s three times, RUNE_CPU_FIRST=only.
- 2026-12-24T02:45Z First hosted job (gh-51493367592, arm64): the measurement build compiles and runs; the canvas lists 343 entries. It failed on my own script (the CLI's long answer is cut in a pipe), fixed. Eight jobs started: the canvas at rest in two halves, behaviour 1 to 4, conformance, unit-pictures.
- 2026-12-24T03:20Z First round read (arm64, 4 processors, all six suite jobs green: 0 FAIL).
  - Whole frames that drew a buffered backdrop blur, as a share of the suite's wall time (ceiling): behaviour-1 0.6%, behaviour-2 0, behaviour-3 4.3%, behaviour-4 0, conformance 0.4%, unit-pictures 1.0%.
  - behaviour-3 is not the longest suite; its frames are mostly the Messages and materials test windows.
  - My summary script misread its own lines; re-summed from the raw logs, no re-run needed. Second round started as the repeat, with the canvas's Messages field clicked (it did not blink as opened).
- 2026-12-24T04:09Z Second round (the repeat) read: all six suites within 2% of the first in every figure.
  - Share of suite wall, all frames that drew such a buffer: behaviour-1 0.56%, -2 none, -3 4.3%, -4 none, conformance 0.45%, unit-pictures 1.0%.
  - The canvas swept twice, 343 entries at scale 1: no entry at rest draws such a buffer.
  - Still open: the Messages entry with its message field in use; one more short job.
- 2026-12-24T04:36Z Messages canvas entry, message field focused and typed into, 30 s three times, arm64 4 processors.
  - Display scale 1: app 55% of one processor, the path 51%, a kept buffer could skip 50%; 480 of 52,800 layer tiles change.
  - Display scale 2: app 2%, no frame takes the path at all. Asking why before reporting (one more short job).
- 2026-12-24T04:44Z Result (agent t517-blur-share): the share is small. Recommend closing with these numbers.
  - Method: a measurement-only build of the renderer at the pin (never landed) on hosted arm64 runners, 4 processors; whole suite steps, two runs each, all green (0 FAIL; behaviour-2 has 5 UNJUDGED both times).
  - Suite step wall s (run 1, run 2) | all frames that drew such a buffer, s and share (ceiling) | those frames x their unchanged share, s (nearer the saving)
  - behaviour-1: 786, 781 | 4.4 (0.56%) | 2.2
  - behaviour-2 (longest): 1632, 1629 | 0 | 0
  - behaviour-3: 1118, 1100 | 48 (4.3%) | 25 (2.3%)
  - behaviour-4: 956, 906 | 0 | 0
  - conformance: 603, 603 | 2.7 (0.45%) | 0
  - unit-pictures: 1353, 1365 | 13.9 (1.0%) | 6.5 (likely overstated)
  - All six: wall ceiling 69 s of 6448 (1.1%), nearer 34 s (0.5%). Processor time: the path itself 72 s of 5045 busy (1.4%); with the rest of those frames' unchanged tiles about 112 s (2.2%); behaviour-3 alone 9%.
  - The verdict would come no sooner: the longest suite never takes the path.
  - Canvas at rest, scale 1, all 343 entries twice: none takes the path.
  - Canvas Messages, field focused and typed into, scale 1: 55% of one processor, 51% in the path, about 5% left with a kept buffer (2 of 220 layer tiles change a blink).
  - The same at scale 2: 2%, never takes the path: there the header's blur is in no enclosing layer (scale 1: inside one). Why the card is a layer at one scale only: not looked into.
  - Unsure: the wall figures are upper bounds (painting overlaps the checks' sleeps; no A/B, the path cannot be made free without changing pictures); x86_64 and macOS not measured.
- 2026-12-24T04:52Z checked: Measured first: what share of our check suites' time and of the canvas's idle cost this path is; if small, closed with that number
- 2026-12-24T04:52Z Read by the coordinator. The path costs at most 4.3 % of one suite (behaviour-3) and nothing of the longest one, so no verdict comes sooner without it; the bound agreed before measuring was 3 % of the longest suite.
  - The second item, the repair, is not done, on purpose: it was only for the case that it was worth it.
  - What is left as a fact: on a machine without a graphics card and a display at scale 1, a text field being typed into in Messages takes 55 % of one processor. If a machine like that is ever one we serve, this task is where the way is written down.
- 2026-12-24T04:52Z done

## Result

Measured and closed without a repair: the path costs at most 1.1 % of the six suites' time and nothing of the longest one, so no verdict comes sooner without it. The canvas at rest never takes it. It shows in one case only, typing in the canvas's Messages entry with no graphics card at display scale 1.
