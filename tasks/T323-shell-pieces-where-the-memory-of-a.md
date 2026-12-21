---
id: T323
title: Shell pieces: where the memory of a framework process goes (360 MB for a gradient), and what cuts it
status: in-progress
owner: memory agent
area: kit
created: 2026-12-21
updated: 2026-12-21T10:42Z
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
- 2026-12-21T10:34Z The lab PC (the base system's coordinator ran the report: main at d3345665, RTX 5080 on NVIDIA's driver 620.85.02, 2560x1440, 24 CPUs, session idle 26 min). Raw output: build/perf-review/t323/ in the main checkout (not tracked).
  - Background piece: Rss 347 MB, Pss 291 MB, unique 247 MB, 19 threads. Plus 74 MiB of the card's own memory (nvidia-smi). Its Pss by kind (MB):
  - GPU user drivers 108: NVIDIA's shader compiler libnvidia-gpucomp 57 (44 of it private clean: pages only this process touched), libnvidia-rtcore 11, libnvidia-eglcore 9, libnvidia-glvkspirv 8, libnvidia-glcore 7; and Mesa, which a Vulkan app on NVIDIA should not need: libLLVM 11, libgallium 2.5, libEGL_mesa 0.3 (EGL is initialised in the piece: libEGL_nvidia and libGLdispatch are mapped too)
  - the C library's heap 72 (main 47, arenas 25), private dirty
  - other anonymous 37 (V8's two isolates, about 18; a 14 MB block the size of one 2560x1440 frame; NVIDIA's reservations)
  - our native module's code 35 (private clean)
  - node binary 21, ICU (the image's shared libicu) 2
  - /dev/nvidiactl mappings 12 (the driver's system memory, private)
  - Private dirty in all: 125 MB; private clean 122 MB; shared 101 MB. The private clean part (driver code, our module, node) is file pages: a second piece shares them, and the kernel can drop them.
  - Our compositor beside it: Rss 94 MB, Pss 61 MB, unique 35 MB (NVIDIA's libraries 37 of the Pss).
  - Container, lavapipe, 1920x1080 (runs 20261221-102219-80cd and -102744-43f1):
  - 1, 2, 3, 5 background pieces: Pss sums 399, 718, 1026, 1628 MB; each piece's unique size 287 to 290 MB whatever the count. So on the software path the n-th piece costs about 290 MB: almost all of it private dirty (lavapipe's 'GPU' memory and its 72 threads' heaps)
  - MALLOC_ARENA_MAX=2: 399 to 253 MB Pss (arenas 180 to 1.5 MB); =1: 240
  - LP_NUM_THREADS=1 (llvmpipe's threads, 88 to 20): 277; both: 239; both, five pieces: 733 MB in all instead of 1628 (147 each, unique 112)
  - KIT_THREAD=interface (no worker isolate) with MALLOC_ARENA_MAX=2: 234
  - V8 flags: --max-semi-space-size=1, --lite-mode, --single-threaded, --jitless: each within 1.5 MB of the default (the app's heap is 8 MB physical, 5.6 used). Not worth their speed cost
  - a display of 1280x800 instead of 1920x1080: no smaller
  - the painter app beside four backgrounds: 38 MB Pss, 30 MB unique (what a piece with no GPU costs once the code is shared)
  - Asked the base system's coordinator for the same with 1, 3 and 5 pieces on the real GPU (shell_memory_lab.sh: a private headless compositor, started and removed by the script).
- 2026-12-21T10:42Z Lab PC, pieces side by side (the OS coordinator ran the agent's script; Pss, private in brackets):
  - 1 piece: 240 MB (168 MB); headless compositor 131 MB.
  - 3 pieces: 186 to 193 MB each (120 to 123 MB); compositor 162 MB.
  - 5 pieces: 169 to 172 MB each (about 120 MB); compositor 184 MB; 1,032 MB in all.
  - So a further piece costs about 165 to 180 MB, about 120 MB of it private, and the compositor grows about 13 MB a piece.
  - Each piece had 111 threads in these runs against 19 for the session's own piece: to explain.
  - The two knobs (interface thread, two malloc arenas): about 9 MB less on one piece.
  - The piece maps Mesa's libraries (LLVM included) beside the Nvidia ones; every Mesa ICD is present on the Nvidia machine.
  - The script's default piece command fails on the image (it must start through the image's own launcher): to fix.
