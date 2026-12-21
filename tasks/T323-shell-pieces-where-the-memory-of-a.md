---
id: T323
title: Shell pieces: where the memory of a framework process goes (360 MB for a gradient), and what cuts it
status: in-progress
owner: memory agent
area: kit
created: 2026-12-21
updated: 2026-12-21T10:24Z
---

## Goal

Measured by the base system's coordinator on the lab PC on 2026-12-21 (an Nvidia card, main at d3345665, our session, idle): the process that draws the desktop's background, a gradient, is 360 MB resident (shared pages included); the whole session holds 163 MB of anonymous memory and 490 MB of file pages; our compositor is 98 MB resident.

That is a lot for one shell piece, and the bar, the dock, the launcher and the notifications are each planned as a piece of that kind. Earlier numbers of ours point the same way (a shell-surface process 291 MB with a GPU, the painter about 100 MB).

Find where the memory of a framework process goes, on Linux, and what would cut it: first what one piece costs by itself and what it shares with the next (so that the cost of five pieces is known, not guessed), then the cuts, ranked, each with its measurement.

It ends in a choice for the shell's shape if the numbers call for one (one process for all the shell's surfaces, or one each).

## Done when

- [ ] The breakdown of one idle shell piece on Linux: private against shared (proportional and unique set sizes), by kind: the JavaScript engine and its heap, the renderer and the GPU driver's mappings, fonts and text, our own code and data; on the software painter and on a GPU
- [ ] The cost of the second, third and fifth piece measured (what is really shared), and of one process holding several surfaces
- [ ] A ranked list of cuts, each with its measured saving and its cost, and what is not ours to cut (a driver's mappings)
- [ ] If the numbers call for it: the options for the shell's shape put to the owner, with the measurements

## Log

- 2026-12-21T10:08Z started
- 2026-12-21T10:14Z Started. Measuring scripts on branch kit/t323-memory, under kit/tests/bench/ (where the performance checks live):
  - shell_memory_report.mjs: a read-only report of /proc (Rss, Pss, unique set size, by kind of mapping, threads, DRM fdinfo, the session's cgroup); the same file is what goes to the lab PC
  - shell_memory.py: starts our compositor headless with N pieces, reads the report and V8's own statistics (a preload)
  - shell_memory.sh: builds the module, the apps and the compositor in the workflow's container, then runs it
  - Where: the remote build machine's container (aarch64, 18 CPUs, Node 26.15.0 from nodejs.org, ICU's data built into the node binary: 32 MB).
- 2026-12-21T10:19Z First breakdown: the background piece, idle, in the workflow's container on the remote machine (aarch64, 18 CPUs, 1920x1080 at scale 1, our compositor headless on pixman; the piece draws on Vulkan on lavapipe, the only GPU path there). Run 20261221-101457-e556, tests/bench/shell_memory.sh.
  - Background piece: Rss 458 MB, Pss 399 MB, unique 344 MB, 88 threads. By kind (Pss, MB):
  - the C library's heap: 258 (main arena 78, per-thread arenas 180), all private dirty. This is the bulk; it holds the renderer's and Mesa's allocations (on lavapipe the 'GPU' memory is ordinary malloc memory) and LLVM's
  - GPU user drivers (Mesa, lavapipe, LLVM): 46 (74 Rss, 55 of it shared)
  - our native module's code: 30 (private clean: file pages, shared by every piece and reclaimable)
  - the node binary: 24 (42 Rss); of ICU's 32 MB of data built into it, 0.5 MB is resident
  - other anonymous (V8's two heaps and code, large blocks): 27. V8's own statistics: the app's isolate (a worker) 8 MB physical, 5.6 MB used
  - wl_shm buffers shared with the compositor (two 8 MB frames): 9
  - other libraries 4, thread stacks 0.5
  - Threads: 36 llvmpipe threads (one per CPU, twice), 38 more unnamed threads started by native code, 4 V8 platform threads.
  - Same, RUNE_CPU_FIRST=only: no change (387 MB Pss): a shell surface does not take the software painter; it still draws on lavapipe.
  - Same, KIT_THREAD=interface (no worker isolate): 384 MB Pss, 15 MB less.
  - The painter app (no surface, no GPU, CPU pictures): Rss 80 MB, Pss 59 MB, unique 40 MB, 8 threads; the C library's heap 17 MB, V8 10 MB physical.
  - So JavaScript is not where the memory goes: V8 is under 20 MB, React and the bundle inside it. The native heap of the drawing path is. Next: what in that heap (ablations, an allocation trace), and the same report on the lab PC with a real GPU.
- 2026-12-21T10:24Z Asked the base system's coordinator (on agentcom) to run the read-only report on the lab PC, idle session, main's image: kit/tests/bench/shell_memory_report.mjs at 914daf25, as the session's user, text and JSON. Waiting on that; the container work goes on meanwhile.
  - Floors measured in the container (Pss / unique, MB): Node alone, idle: 44 / 26 (the node binary's pages 22 of the Pss). Node with our native module loaded and nothing started: 46 / 27.
