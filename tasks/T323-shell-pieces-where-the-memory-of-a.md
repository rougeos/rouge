---
id: T323
title: How much memory the desktop uses, and how to cut it
status: done
owner: memory agent
area: kit
created: 2026-12-21
updated: 2026-12-24T01:37Z
---

## Goal

Measured by the base system's coordinator on the lab PC on 2026-12-21 (an Nvidia card, main at d3345665, our session, idle): the process that draws the desktop's background, a gradient, is 360 MB resident (shared pages included); the whole session holds 163 MB of anonymous memory and 490 MB of file pages; our compositor is 98 MB resident.

That is a lot for one shell piece, and the bar, the dock, the launcher and the notifications are each planned as a piece of that kind. Earlier numbers of ours point the same way (a shell-surface process 291 MB with a GPU, the painter about 100 MB).

Find where the memory of a framework process goes, on Linux, and what would cut it: first what one piece costs by itself and what it shares with the next (so that the cost of five pieces is known, not guessed), then the cuts, ranked, each with its measurement.

It ends in a choice for the shell's shape if the numbers call for one (one process for all the shell's surfaces, or one each).

## Choice

Should the parts of the desktop run as one program, to use less memory?

You are right that 1 GB is too much. Here is where it goes, measured on the test PC right after sign-in: 1,090 MB.

- About 480 MB should not count: a demo app, a development tool and Tasks, which only the test image starts by itself.
- About 320 MB is the background (183) and the menu bar (137).
- About 160 MB is Files, which stays ready so that its windows open at once.
- About 130 MB is all the rest, the program that draws the windows included.

So the desktop itself takes about 610 MB today. It is still a lot, for one reason: each part is a program of its own, and each brings its own copy of the same machinery (the engine that runs our interface code, the drawing code, the graphics driver's memory). That costs about 110 MB each time, even for a background that only draws a gradient.

It will grow: the dock, the notifications and the launcher are still to come. My estimates with all five parts:

- Each part its own program, as today: about 1 GB in all.
- All five in one program: about 650 MB in all, since the machinery is there once.

What we would give up: if that one program crashes, the bar, the dock and the others all vanish for under a second and come back. Your windows stay. Today only the part that crashed blinks.

In both cases I would also have the wallpaper drawn as a plain picture, with no program of its own. It then cannot be animated on the desktop; the lock screen still can.

1. Yes, one program for the desktop's parts (my pick)
2. No, keep one program for each part, and accept the memory
3. Decide later, when all five parts exist

Lean: 1

## Answer

- 2026-12-23T12:20Z wrote: I would do one program for the desktop parts, and then have files be its own app (with file dialogs, copy dialogs, and quick look part of that process)

## Done when

- [x] The breakdown of one idle shell piece on Linux: private against shared (proportional and unique set sizes), by kind: the JavaScript engine and its heap, the renderer and the GPU driver's mappings, fonts and text, our own code and data; on the software painter and on a GPU
- [x] The cost of the second, third and fifth piece measured (what is really shared), and of one process holding several surfaces
- [x] A ranked list of cuts, each with its measured saving and its cost, and what is not ours to cut (a driver's mappings)
- [x] If the numbers call for it: the options for the shell's shape put to the owner, with the measurements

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
- 2026-12-21T10:47Z Several pieces on the lab PC (raw: build/perf-review/t323/lab-pieces.txt, lab-knobs.txt, gpu-libraries.txt). The base system's coordinator ran shell_memory_lab.sh: a private headless compositor with 1, 3 and 5 background pieces at 2560x1440.
  - What it measured is not the hardware path: under our headless compositor no dmabuf is offered, so the pieces fell back to lavapipe (llvmpipe threads, libvulkan_lvp, wl_shm frames), with NVIDIA's libraries loaded beside it. As such:
  - 1 piece Pss 240 MB (unique 168); 3 pieces 186 to 193 each (unique 120 to 123); 5 pieces 168 to 172 each (unique about 120). The n-th piece costs about 120 MB on that path, and the compositor 14 MB more a piece (its half of the piece's two 14 MB frames)
  - KIT_THREAD=interface with MALLOC_ARENA_MAX=2, one piece: 231 MB Pss, unique 158: 9 MB less
  - The hardware piece is the session's own (first report). Its private dirty memory, 125 MB, is what a further piece would add on the real GPU, with 74 MiB more of the card's memory: an estimate from one piece (its private clean pages, 122 MB, are files a second piece shares), consistent with the lavapipe runs, where the unique size stays flat from the 2nd to the 5th piece. A real-GPU run with several pieces needs them under the session's compositor (extra files in its folders and a restart of the session); not done.
  - Seen on the way:
  - the session's piece maps EGL and both its vendors (libEGL_nvidia with libnvidia-eglcore and egl-wayland, and Mesa's libEGL_mesa, libgallium and libLLVM) though it draws with Vulkan: about 24 MB of its Pss, 36 MB Rss, 5 MB of it private dirty. The renderer's code says Linux is Vulkan-only and probes GL lazily; something still initialises EGL in a shell piece. Not found which; worth a look on the fork
  - Mesa's Vulkan ICDs are not mapped in the session's piece (the loader drops them); only the device-select layer stays. So trimming the ICDs on an NVIDIA image saves no resident memory
  - started outside the session (su), the piece could not create ~/.cache (read-only file system) and ran with the shader cache off; whether the session's own pieces can write theirs is worth checking (otherwise every start compiles every pipeline)
  - heaptrack (unpacked in the container) could not trace a piece: under it the piece did not draw within 20 s and the container reached its 6.5 GB limit. So the C library's heap (47 MB main arena on the lab) is not attributed by an allocation trace; what is known: V8 mallocs 0.4 MB, Node alone 14 MB of heap (arenas included), the rest is the renderer and the driver
- 2026-12-21T10:47Z Ranked cuts. Base: the session's background piece on the lab PC, Pss 291 MB, unique 247, private dirty 125, plus 74 MiB of the card's memory. M = measured, E = estimate (how it was made in brackets).
  - 1. The background as a picture the compositor holds, painted by the painter process that already runs; no background process.
  - saves the whole piece: 291 MB Pss and 74 MiB of card memory (M); adds one 2560x1440 picture in the compositor, about 15 MB (E: its size); the painter app costs 59 MB alone, 38 when it shares code with pieces (M, container), and it runs anyway
  - cost: a full-screen piece kind in the painter protocol (today's bound is 1012 pixels a side), a new paint when the wallpaper or the display changes; only for pieces that do not change by themselves
  - 2. One process for all the shell's surfaces.
  - five pieces: about 350 to 370 MB instead of about 790 to 830 (E: the first piece's 291 plus 4 x 15 to 20 MB per surface, its frame-sized block and tree; against 291 plus 4 x 125 to 135 private dirty a piece). Saves about 450 MB at five
  - cost: a renderer change (one surface per process today: one overlay per surface sharing the tree, or a tree per surface); a crash takes every surface of the shell down until the compositor starts it again (D86: windows stay; the surfaces are gone 0.3 to 0.8 s)
  - 3. Shell surfaces drawn by the CPU painter, no GPU device in the piece.
  - E: per piece about 60 to 90 MB Pss first, 30 to 45 further (the painter app's 59 and 30 unique, measured, plus its frames: two of 14 MB for a full-screen surface, well under 1 MB for a bar); saves about 200 MB on the first piece, about 90 on each further one, and all of its card memory
  - cost: today a shell surface ignores RUNE_CPU_FIRST=only (M: no change); a renderer change; CPU time on each frame that changes (cheap for a bar and a dock, dear for full-screen animation)
  - 4. Drop the GPU device of a static piece after its frame is shown (keep the last buffer), recreate it on the next change.
  - E: about 90 MB of the 125 private dirty a piece (the rest is Node and V8), and most of its card memory
  - cost: 300 to 600 ms and a burst of memory on each change (a clock that ticks each minute pays it each minute); renderer work
  - 5. No EGL in a piece that draws with Vulkan.
  - E: 24 MB Pss and 36 MB Rss of the first piece (Mesa's LLVM 11, gallium 2.5, NVIDIA's eglcore 9.2 and EGL 1), about 5 MB private dirty on each further piece (from the mappings)
  - cost: find what initialises it (the renderer's lazy GL path, or a pre-display warm-up) and stop it on the fork
  - 6. MALLOC_ARENA_MAX=2 in a piece's environment (kit-react, for shell pieces).
  - M: container 399 to 253 MB (its 72 lavapipe threads each had an arena); lab, lavapipe path, with KIT_THREAD=interface: 9 MB less. E on the real GPU: 15 to 20 MB of the 25 MB of arenas (19 threads)
  - cost: one variable; some malloc contention between the renderer's threads (frame times to check)
  - 7. KIT_THREAD=interface for shell pieces (no worker isolate).
  - M: container 15 MB Pss (399 to 384); its V8 heap alone is 8 MB physical
  - cost: a busy script stalls drawing (why windows run the app in a worker, D76); fine for a background, to weigh for a bar with menus
  - 8. Lazy pipelines in the renderer for a piece that draws one gradient.
  - E, not measured: the piece touches 35 MB of our module's code (the painter touches 6) and 57 MB of NVIDIA's shader compiler (44 MB of it private clean); compiling fewer pipelines would touch less, and leave less in the heap. Clean pages are files the kernel can drop; the heap part is unknown (no allocation trace)
  - cost: renderer work; a first-use stall when a piece later needs a pipeline
  - 9. A piece written in Rust alone, without Node.
  - E: about 45 to 50 MB less on the first piece (node binary 21, V8's two heaps about 18, Node's own heap 8), about 25 MB on each further one (the binary is shared)
  - cost: no React for shell pieces; the Rust interface is not written yet
  - Not worth it (M, container): V8 flags (--max-semi-space-size=1, --lite-mode, --single-threaded, --jitless: within 1.5 MB each, the app's heap is 5.6 MB used); ICU (0.5 MB of 32 resident when built in, 2 MB Pss as the image's library); a startup snapshot or code cache for memory (V8's code is 1 MB; maybe for start time); a smaller display (no change on lavapipe); trimming Vulkan ICDs on the image (not resident).
  - Not ours: NVIDIA's user-space driver. Of the piece's 347 MB Rss, its libraries are 133 MB Rss (108 Pss; mostly code pages shared with the compositor and clean) and /dev/nvidiactl 12 MB, private: about 40% of the Rss. Its private dirty share is about 23 MB a process (11 in its libraries' data, 12 in the device mappings), with the 74 MiB of card memory partly ours (frames, targets, atlases).
- 2026-12-21T10:48Z Proposal for the coordinator: the shell's shape. The numbers call for a choice: today's shape costs about 125 MB of private memory (and 74 MiB of card memory at 2560x1440) for every piece, whatever it draws, and five pieces come to about 800 MB.
  - Five pieces (background, menu bar, dock, notifications, launcher) on the lab PC. Memory: first piece measured, the rest E as in the ranked list.
  - A. One process a piece (today).
  - memory: about 790 to 830 MB, card about 370 MiB
  - a crash: takes one piece; the compositor starts it again (271 ms measured in a VM, T242)
  - start-up: each piece pays Node, V8, the GPU device and its pipelines: 0.57 s to the first frame in the container, 0.83 s in the VM; they start in parallel
  - B. One shell process with every surface.
  - memory: about 350 to 370 MB, card about 150 MiB (one device; the background's frames dominate, a bar's are small)
  - a crash: every shell surface gone for about 0.3 to 0.8 s, then back; windows untouched. A busy or leaking piece slows or bloats the others
  - start-up: one process start; each further surface is a mount, milliseconds (E)
  - needs: several surfaces in one process (a renderer change; shell-surfaces.md, 'One surface per process')
  - C. A mix: one process for the pieces always there (bar, dock), one for each transient (notifications, launcher), the background as in D.
  - memory: about 320 MB steady with the transients' processes stopped, plus about 125 MB while one is open; about 570 MB with both kept running (E)
  - a crash: the bar and the dock together, or one transient
  - start-up: a transient started on demand shows in 0.6 to 0.8 s, too slow for a launcher on a key press; so the launcher stays running, and C is near 450 MB in practice
  - D. The background as a picture in the compositor, painted by the painter (no process), with B or C for the rest.
  - memory: B's figure less about 275 MB: about 75 to 95 MB more than the painter, which runs anyway (E). With A for the rest: about 520 MB
  - a crash: the background cannot crash (it is a picture); a painter crash leaves it as it was
  - start-up: the painter paints it once (a CPU picture; the painter's pieces take milliseconds)
  - My recommendation: D now (the largest single cut, no renderer change in the piece, and a static wallpaper is exactly what the painter already does for frames), then B for the interactive pieces once a process can hold several surfaces, with per-surface error boundaries so that a script error in one surface's tree does not take the others; a native crash still takes them all for under a second, which D86's restart covers. Independently and cheaply: MALLOC_ARENA_MAX=2 and the interface thread for shell pieces (15 to 35 MB a piece, E), and finding what loads EGL in a Vulkan piece (24 MB, E).
- 2026-12-21T10:48Z Correction to the shape proposal above: D's figures were wrong (I took the whole piece off B, where the background is only one surface). Corrected, five pieces, lab PC, E from the first piece:
  - A, one process a piece: about 790 to 830 MB
  - D with A (background a picture, four processes): about 680 to 710 MB (291 + 3 x 125 to 135, + 15 for the picture)
  - B, one shell process: about 350 to 370 MB
  - D with B: about 350 to 365 MB, the same memory as B, about 44 MiB less card memory, and the background out of the shell process's crashes
  - C (bar and dock in one process, the launcher its own and kept running, notifications started when shown, background as D): about 450 MB steady, about 580 with a notification shown
  - So the order holds, with its reasons put right: D first because it needs no renderer change and takes a whole piece away today (125 MB private and 74 MiB of card memory, 291 Pss while it is the only piece); B is what brings five pieces near 350 MB.
- 2026-12-21T10:48Z checked: The breakdown of one idle shell piece on Linux: private against shared (proportional and unique set sizes), by kind: the JavaScript engine and its heap, the renderer and the GPU driver's mappings, fonts and text, our own code and data; on the software painter and on a GPU
- 2026-12-21T10:48Z checked: A ranked list of cuts, each with its measured saving and its cost, and what is not ours to cut (a driver's mappings)
- 2026-12-21T10:48Z Ticked 1 (the breakdown, software path in the container and the real GPU on the lab PC) and 3 (the ranked list). Not ticked:
  - 2: the 2nd, 3rd and 5th piece are measured on lavapipe (container and lab PC) and estimated on the real GPU; one process holding several surfaces cannot be measured today: a second ShellSurface is warned of and not shown (shell-surfaces.md, 'One surface per process'), so its cost is an estimate from what is per surface in the single piece
  - 4: the options are in the log for the coordinator to put to the owner
  - Scripts on kit/t323-memory (tests/bench/shell_memory*.{py,sh,mjs}), all commits [skip ci]. My part is done.
- 2026-12-21T10:49Z Correction by the coordinator: the side-by-side figures logged above (1, 3 and 5 pieces) are the SOFTWARE path's. Under the headless compositor no dmabuf is offered, so those pieces drew on lavapipe. The GPU's figures are the single session piece (291 MB proportional, 74 MiB of card memory) and an estimate for a further one (about 125 MB private). The owner had been given the side-by-side figures as the GPU's; corrected to them the same hour.
  - To measure several pieces on the GPU, they must run under the session's compositor: a way to start N more pieces there is owed to the OS coordinator.
  - Open from the OS coordinator's check: the session's cache folder holds only the driver's shader cache after an hour, nothing of the renderer's. Either the renderer keeps no pipeline cache, or it builds its path from HOME and fails quietly (the home's top is read-only by design; the XDG variables must be used).
- 2026-12-22T00:26Z Board review, 2026-12-22: the branch kit/t323-memory holds eight commits of bench scripts that main lacks, and the question of the shell's shape was never put to the owner.
  - Held by the coordinator until the runners are free again (the organization was at its job limit at 00:21Z): read the scripts, land them, then put the shape to the owner with the figures marked as measured (one piece on a GPU) or estimated (each further piece), and split the several-pieces-on-a-GPU run into a task shared with the OS coordinator.
- 2026-12-22T02:06Z blocked: the coordinator: no agent is at work on it. Its measurements are on a branch (eight bench commits to land), and its one open question, the shell's process shape, is held until runners and the image are free of the pieces in flight
- 2026-12-23T04:09Z Measured by the OS coordinator on the lab PC, 2026-12-23, main at 4ae16f1f, the session as it stands (the bar, the background, the strip, Tasks, the demo, Files): each framework process is 310 to 340 MB resident, the painter 98 MB, the compositor 123 MB; about 2.1 GB for the session, shared pages counted once for every process that maps them, so the true total is lower and is not measured.
  - The runners are free again, so the held question goes to the owner now, with each figure marked as measured or estimated.
- 2026-12-23T04:09Z asked: The shell's shape: one process for each piece of the desktop, or fewer? It decides how much memory an empty session takes. Where we are, measured on the lab PC today: six of our processes run in the session (the bar, the background, the strip, Tasks, the demo, Files), each 310 to 340 MB resident. Much of that is shared between them (the same code and driver mapped by each), so the sum, about 2.1 GB, overstates it. What one shell piece really costs, from the earlier study: (a) the first piece on a GPU: 291 MB (measured); (b) each further piece: about 125 to 135 MB that it shares with nobody, whatever it draws, and about 74 MiB of the graphics card's memory for a full-screen one (estimated from the first: several pieces on a real GPU could not be measured yet). The desktop is planned as five such pieces: background, menu bar, dock, notifications, launcher. Apps are not part of this question: each app stays its own process. The shapes, five pieces, on the lab PC (estimates but for the first piece): (1) Today, one process a piece: about 790 to 830 MB. A crash takes one piece and the compositor starts it again in about 0.3 s. (2) The background becomes a picture the compositor draws, and is no longer a process; the other four stay one process each: about 680 to 710 MB. No renderer change. The background could not animate by itself this way (the lock screen's scene is separate). (3) One shell process holding every surface, the background as a picture: about 350 to 365 MB. It needs a renderer change (one process can show only one shell surface today). A crash of the shell blanks all its surfaces for 0.3 to 0.8 s; windows stay. (4) A middle shape: bar and dock in one process, the launcher its own, notifications started only when shown, the background as a picture: about 450 MB at rest, about 580 with a notification showing. My lean is the background as a picture now, since it needs nothing new and takes a whole process away, and one shell process as the direction. What I give up is the isolation between the bar, the dock and the notifications: one fault in any of them blanks all three for under a second. (1: Background as a picture now, then one shell process: about 350 to 365 MB (the coordinator's lean); 2: Background as a picture only; pieces stay one process each: about 680 to 710 MB; 3: The middle shape: about 450 MB at rest; 4: Leave it as it is for now and measure again when the five pieces exist)
- 2026-12-23T04:10Z Measured by the OS coordinator on the lab PC, 2026-12-23, the same session about four minutes after its start, proportional sizes from each process's own figures (one reading, not a series).
  - The whole account, 23 processes: 1,090 MB proportional (2,304 MB resident, 716 MB anonymous).
  - The six framework processes: 960 MB proportional, 160 MB each on average, of which about 110 MB each is private anonymous memory: what a seventh adds.
  - Each, proportional / resident / anonymous, MB: the strip 199 / 365 / 153; the background 183 / 348 / 137; Files 156 / 325 / 96; Tasks 150 / 325 / 95; the menu bar 137 / 304 / 88; the demo 135 / 308 / 83.
  - The compositor 52 / 105 / 20; the painter 32 / 96 / 21.
  - So the study's estimate for a further piece (125 to 135 MB of its own) is close to what is measured here (83 to 153 MB anonymous, the background and the strip the largest).
- 2026-12-23T04:10Z reworded: The shell's shape: one process for each piece of the desktop, or fewer? It decides how much memory an empty session takes. Where we are, measured on the lab PC today (proportional sizes, each shared page counted once): the whole session is 1,090 MB. Six of our processes hold 960 MB of it (the bar, the background, the strip, Tasks, the demo, Files): 160 MB each on average, of which about 110 MB is the process's own and is what one more process adds. Per process: the background 183 MB, the menu bar 137 MB, Files 156 MB, Tasks 150 MB. The compositor is 52 MB and the painter 32 MB. The desktop is planned as five shell pieces: background, menu bar, dock, notifications, launcher. Apps are not part of this question: each app stays its own process. The shapes, for five pieces. Only today's pieces are measured; the rest is estimated from them and from the earlier study: (1) Today, one process a piece: about 790 to 830 MB. A crash takes one piece and the compositor starts it again in about 0.3 s. (2) The background becomes a picture the compositor draws, and is no longer a process (183 MB today); the other four stay one process each: about 680 to 710 MB. No renderer change. The background could not animate by itself this way (the lock screen's scene is separate). (3) One shell process holding every surface, the background as a picture: about 350 to 365 MB. It needs a renderer change (one process can show only one shell surface today). A crash of the shell blanks all its surfaces for 0.3 to 0.8 s; windows stay. (4) A middle shape: bar and dock in one process, the launcher its own, notifications started only when shown, the background as a picture: about 450 MB at rest, about 580 with a notification showing. My lean is the background as a picture now, since it needs nothing new and takes a whole process away, and one shell process as the direction. What I give up is the isolation between the bar, the dock and the notifications: one fault in any of them blanks all three for under a second. (Reworded 2026-12-23 with proportional figures; the first wording gave resident sizes, which count shared pages once per process.) (1: Background as a picture now, then one shell process: about 350 to 365 MB (the coordinator's lean); 2: Background as a picture only; pieces stay one process each: about 680 to 710 MB; 3: The middle shape: about 450 MB at rest; 4: Leave it as it is for now and measure again when the five pieces exist)
- 2026-12-23T11:06Z answered: I have 0 idea what this is about and what you're asking. Explain better. Also, more than 1GB of ram on boot sounds like a lot. How come we're using so much.
- 2026-12-23T11:10Z asked: Should the parts of the desktop run as one program, to use less memory? You are right that 1 GB is too much. Here is where it goes, measured on the test PC right after sign-in: 1,090 MB. - About 480 MB should not count: a demo app, a development tool and Tasks, which only the test image starts by itself. - About 320 MB is the background (183) and the menu bar (137). - About 160 MB is Files, which stays ready so that its windows open at once. - About 130 MB is all the rest, the program that draws the windows included. So the desktop itself takes about 610 MB today. It is still a lot, for one reason: each part is a program of its own, and each brings its own copy of the same machinery (the engine that runs our interface code, the drawing code, the graphics driver's memory). That costs about 110 MB each time, even for a background that only draws a gradient. It will grow: the dock, the notifications and the launcher are still to come. My estimates with all five parts: - Each part its own program, as today: about 1 GB in all. - All five in one program: about 650 MB in all, since the machinery is there once. What we would give up: if that one program crashes, the bar, the dock and the others all vanish for under a second and come back. Your windows stay. Today only the part that crashed blinks. In both cases I would also have the wallpaper drawn as a plain picture, with no program of its own. It then cannot be animated on the desktop; the lock screen still can. (1: Yes, one program for the desktop's parts (my pick); 2: No, keep one program for each part, and accept the memory; 3: Decide later, when all five parts exist)
- 2026-12-23T11:10Z The figures in the question, from what was logged at 04:10Z (proportional sizes, one reading, the test PC): the strip 199, the demo 135 and Tasks 150 are the test image's, 484 MB; the background 183 and the menu bar 137; Files 156; the compositor 52, the painter 32 and the 17 other processes about 46.
  - The totals with five parts are estimates: one program a part 680 to 830 MB, one program 350 to 365 MB, each with Files and the rest (about 286 MB) added. The figure of one shell process with several surfaces cannot be measured before the renderer allows it.
- 2026-12-23T12:20Z answered: I would do one program for the desktop parts, and then have files be its own app (with file dialogs, copy dialogs, and quick look part of that process)
- 2026-12-23T12:47Z checked: If the numbers call for it: the options for the shell's shape put to the owner, with the measurements
- 2026-12-23T12:47Z The owner's answer is D236: one program for the desktop's parts, Files an app of its own. The work is T810, T808 and T809. The cost of several surfaces in one process, still open here, is the first step of T808.
- 2026-12-23T14:28Z blocked: its last item (what the second, third and fifth piece cost, and one process with several surfaces) is measured by T808, whose job is in the build machine's line
- 2026-12-23T15:30Z The last item's numbers are measured, in T808: five pieces in one program take 276 MB, against 826 MB as five programs (proportional set size, software drawing, build machine).
  - The second, third and fifth: 246, 257 and 276 MB in one program; 384, 526 and 826 MB as programs of their own.
  - The table and its limits: kit/docs/proposals/several-surfaces.md, section 1, on kit/t808-surfaces at 8d7475c22.
- 2026-12-23T16:32Z checked: The cost of the second, third and fifth piece measured (what is really shared), and of one process holding several surfaces
- 2026-12-23T16:32Z done
- 2026-12-23T19:12Z The memory bench for the desktop as it is since D236 (asked by the coordinator, for T809's before and after): kit/t323-bench at 3069292d4, from kit/base-d3. Three files and 318 lines, where kit/t323-memory had six and 786.
  - It compares the programs of the old image (painter, background, menu bar) with today's (painter, the one program), and one to five surfaces in one program with as many programs, over T808's test app.
  - The lab script now reads the session that runs, so with the graphics card; the old one started a compositor of its own, whose programs drew in software.
  - The old reader was a Node program and shared Node's pages with what it read, which made each program look smaller; a shell script copies the figures now, and Node adds them up after.
  - Two hosted jobs try it, on this branch and on T808's.
- 2026-12-23T19:21Z The bench's first figures (hosted job gh-51415865149, kit/t323-bench at 3069292d4): 1920x1080, 4 arm64 processors, no graphics card, so the processor draws. The median of three starts, memory shared out:
  - Before D236, three programs (painter 60 MB, background 198, menu bar 198): 457 MB, and 492 with the compositor.
  - Today, two programs (painter 70, the desktop's program 240): 311 MB, and 342 with the compositor.
  - The 150 MB between them come from the wallpaper, which the compositor draws itself since T810, so the background's program is gone. They are T810's and are not to be counted again for the one program (T809): with only the menu bar in it, it saves nothing yet.
  - Both lists are built from today's code; the old image itself was not run. What a card makes of it is for the test PC.
- 2026-12-23T19:25Z Several surfaces, on T808's branch (a2cc33a06, hosted job gh-51415882030), the same machine and way of measuring; memory shared out, the median of three starts:
  - One program with 1, 2, 3 and 5 surfaces: 261, 265, 268 and 289 MB.
  - As many programs of one surface each: 261, 398, 535 and 823 MB.
  - A further surface costs about 7 MB in the same program (3 or 4 for a small one, more for the two that fill the display) and about 140 MB as a program of its own. T808 read 8 and 146 on the build machine with its own script, so the two agree.
  - The pictures of all 21 starts were read: each shows exactly the surfaces it should.
  - Before and today came out as in the first job, within 3 MB.
- 2026-12-23T19:32Z The bench is ready for the next joint tree: kit/t323-bench at 683cab80e, three files under kit/tests/bench, 317 lines.
  - The test PC's script was tried as it will be typed, over a desktop in the container (gh-51417385046): 10 s for its three readings, two files, nothing left behind; with no desktop running it refuses. That job shows as failed only because the refusal was its last step.
  - Its files were named after the image's version, which an image does not tell a program, so two images could have taken one name. They are named by date and time now, or as one says (gh-51419408092).
  - Not tried anywhere: a machine with a card, and the column that says the card's own memory.
- 2026-12-23T23:53Z The lab script ran on a real machine with a graphics card for the first time, by the OS coordinator: three readings of 422 MB, and the card's own memory, 162 MB, was reported. Both had been untried. The figures are in T809's log.
- 2026-12-24T01:37Z For whoever reads the desktop's memory on a machine with an Nvidia card: not at the first start after an update.
  - The driver compiles the shaders then, and keeps about 54 MB for it in the compositor until it ends (found on T809).
  - Start the session once more and read that one, or say with the figure that it was a first start.

## Result

Measured on the build machine: the desktop's five parts as one program use 276 MB, against 826 MB as five programs. The desktop's parts become one program (D236); T808, T809 and T810 build it.
