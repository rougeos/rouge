---
id: T766
title: Renderer: a see-through window loses the quick first frame
status: in-progress
owner: t389-perf
area: kit
created: 2026-12-23
updated: 2026-12-28T01:38Z
blocked: A reading on an image: Files' first frame against 283 ms in the virtual machine, which every image build measures (the base's G8), and once on a real graphics card.
---

## Goal

An app's first window shows its first frame as fast as before the blur.

In the image with the desktop's work of 2026-12-23, Files' first frame came at 748 ms, against 283 ms on main. That is one reading each, in a VM with no graphics card; the first commit came earlier, 125 against 244 ms. Three more readings come with the base's run 51320947539.

Read by the base's agent in the sources and in the journal, not timed step by step:
- Since T530 an app's window opens see-through, so that the blur can show.
- The renderer starts only opaque windows on the CPU painter. A see-through one waits for the graphics driver and its programs, even an emulated driver.
- So the quick first frame is lost for every app with the window material, on a real graphics card too. By how much there is not measured yet: the base's coordinator reads it on the lab PC.

A way out, for Kit to judge: let see-through windows start on the CPU painter. The renderer can already do it when no graphics device is to be had.

It holds up the desktop's pin in the image (T704): the bar there is a first frame no more than 10 % later than on main.

## Done when

- [ ] Files' first frame in the image is no more than 10 % later than before the pin (283 ms in the VM), or the owner has accepted the difference
- [ ] The same is read on a real graphics card

## Log

- 2026-12-23T11:31Z Coordinator (OS): read on the lab PC (main's image, RTX 5080, files already in memory), so what the pin would cost on a real graphics card is known without waiting for it.
  - Messages' window, first frame after launch, five starts each: painted by the CPU first 79 to 93 ms (middle 82); by the graphics card from the start (RUNE_CPU_FIRST=off, which is what a see-through window gets) 159 to 195 ms (middle 161).
  - So about 80 ms later, twice the time, on a fast card. In a VM with no card it was 283 against 748 ms, one reading each.
  - Not read: a start with nothing in memory, a slower card, and Files itself with the pin.
- 2026-12-23T11:32Z assigned: t389-perf
- 2026-12-23T11:32Z Coordinator: the cause is confirmed in the renderer's source at main's pin, not timed.
  - On Linux a see-through window opens on the GPU whenever a GPU surface can be made (window/cpu_first.rs, opens_on_cpu returns false for one). The processor painter with see-through buffers exists already, as the fallback when no GPU can be had.
  - The way: let such a window open on the processor painter too, and hand over to the GPU as an opaque one does. It is a change of our fork, and goes into the next pin with T668, T593 and T684.
  - Given to t389-perf, first in its line.
- 2026-12-23T11:32Z Coordinator (OS): Kit confirmed the cause in the renderer's source and gave the fix to an agent, first in its line; it comes with the next pin of the renderer. The image waits for it (T704)
- 2026-12-23T11:33Z started
- 2026-12-23T11:37Z Read in the renderer at the pin (0a1cf38f), and a first patch written: kit/patches/rune/proposed/wayland-transparent-cpu-first.patch, on kit/t766-see-through-first-frame. Not built or measured yet.
  - One rule holds a see-through window back (opens_on_cpu). The painter already draws one into alpha buffers with subpixel text off, and the handover already carries the transparency to the GPU's surface.
  - The patch: on Wayland, with no adapter pinned, a see-through window follows an opaque one's rules. X11, a pinned adapter, Off and other systems are as before.
  - It holds for CpuFirst::Only too (the coordinator agrees). So the checks that ask for the CPU painter on our compositor move from the software GPU to the painter: shape, material, held-bar, lifetime, compositor-gone and others; the run below says whether any result changes.
  - A new check, see-through-start: the first frame is not the GPU's, and at most 60 ms after an opaque window's.
  - One run is queued on the build machine: first frames of Files and a small app before and after (12 rounds), what in them needs the GPU, the handover counted in pixels, then those checks. For the handover alone, a switch that is not in the patch makes the software GPU count as a real one.
- 2026-12-23T11:56Z First run on the build machine, the pin against the pin with the patch (median of 12 rounds each, mixed order, software drawing, our compositor, scale 1).
  - First frame of Files: 125 ms before (116 to 137), 68 after (67 to 88). A small see-through app: 97 before (96 to 104), 35 after (34 to 45). An opaque one: 32.
  - Nothing in Files' first frame needs the GPU: it stayed on the painter in every round, material included.
  - The handover, with a test-only switch that counts the software GPU as a real one: 0 pixels different between the painter's last frame and the GPU's first in 9 of 9 rounds, and no change of the screen's picture after the switch.
  - The new check fails without the patch and passes with it. Its margin of 60 ms is too wide and will be tightened.
  - Open: with the patch, the part lifetime stops at its half under our compositor, where the app no longer answers after its window is closed. A second run looks at whether the patch does that.
- 2026-12-23T12:10Z A fault with the patch, found by the part lifetime: an app that keeps running without its window dies (segmentation fault) when its see-through window is closed while the CPU painter draws it.
  - 5 of 8 closes with the patch; none of 40 others (the pin without the patch in every painter setting, opaque windows, the GPU asked for by name).
  - The patch must not be carried until this is explained and fixed. A job that catches the crash's backtrace is in the build machine's line.
  - Not from the patch: the window's shadow comes one picture after the window, about 21 ms later, with and without it. Our shape is told after the first drawn frame and applies with the next one.
- 2026-12-23T12:47Z The crash is ours, in the framework's backend, and a fix holds. The renderer's patch only brings it out.
  - shape.rs and material.rs ask the window's surface whether it is still alive. The renderer makes that surface with a Wayland library of its own, so the answer is always yes. When the app empties the tree of a window that has just closed, material.rs still sends a request on the freed surface.
  - The fix: requests go only to the window that is open now, by the renderer's own answer and a count of the windows opened.
  - A see-through window closed once in a kept app, on the CPU painter: 14 of 24 processes died without the fix, 0 of 24 with it.
  - With the fix and the patch, twelve parts under our compositor pass (287 checks, lifetime and see-through-start among them).
  - Not settled: one process of the build without the patch and without the fix also died, as it opened its window again. So main may have the fault too, rarely. A run with a backtrace and more rounds is in the line.
  - The first form of the new check (a window closed and opened again in one process) did not catch the fault: it opened again too soon. Changed, to be shown failing in the same run.
- 2026-12-23T12:50Z Waiting for the build machine: the run with the backtrace and the changed check is tenth of eleven in its line. Meanwhile the fix and its texts are made ready on the branch.
- 2026-12-23T12:51Z The fix for the closed window's surface goes to main first and by itself, with t258 (T668), who found the same fault from the other side: its objects are released just before the window is destroyed. My fix, the reproduction and the new check are handed over. This branch takes main's fix when it lands.
- 2026-12-23T12:52Z Which checks change painter with the patch: those that ask for the painter by name (only) and open a see-through window, so those under our compositor. They ran on the software GPU before and run on the CPU painter with it.
  - shape, material, painter, focus-dismiss, focus-at-start, held-bar, scroll-points, window-size, closing, lifetime, flick, hold, compositor-gone, first-content, patches, session-start.
  - All of them pass with the patch, with no expected picture or bound changed. For lifetime that is with a fix of the closed window's surface in.
  - None of them needs the GPU by name. The checks that do (drawn-on.gpu, gpu-pictures, and the system's own check of the demo) ask for it already, with off.
  - The patch's note and the tighter margin of the new check (30 ms; the old behavior is 65 ms late) are on the branch, fe47d57da.
- 2026-12-23T13:31Z The backtrace confirms the cause of the crash, and two things said earlier here are corrected.
  - 13 of 24 processes died without a fix, every one on the same path: the app empties the closed window's tree, and the backend sets the opaque region on the freed surface. 0 of 24 with my fix.
  - Corrected: the new check with repeated closes did not catch it, also in its changed form (32 closes without a fix, all passed). The form on main reads the order of the app's requests, and does not depend on where memory lands.
  - Corrected: the fault has nothing to do with the memory given back 200 ms after a close. The process dies at once.
  - main's fix (T668) is merged into the branch, 433cd999c. A run of the patch with that fix, 72 single closes and the parts under our compositor, is in the build machine's line. The patch waits for it.
- 2026-12-23T13:38Z The run with the backtrace has ended (20261223-124731-a791). With the patch and this task's own form of the fix, the twelve parts under our compositor pass (287 checks), and lifetime passes twice more. It says nothing about the fix that is on main: that is the run still in the line (20261223-133144-2ff0).
- 2026-12-23T13:49Z A small piece from the coordinator while this waits: the check decoded-pixels.many.gone failed by chance in run 51336207434 (x86_64), with nothing leaked.
  - What it reads: the process's memory after each of two turns of 200 dropped pictures, and it takes a difference as growth. The allocator may keep free room at the end of a turn, or give it back.
  - To be measured on the build machine: what decides which, over many turns, and with the allocator's own threshold set low and high.
  - A first form of the rule reads the bytes in use by the allocator's own count, which free room does not change. It is to be shown failing with a picture kept each turn, and with 4 MiB kept each turn that our own count does not see.
  - Tests only, on its own branch from main, kit/decoded-pixels-growth. The run is 20261223-134946-5d34, in the line.
- 2026-12-23T14:25Z Ready for the joint pin: kit/t766-see-through-first-frame at 55b443e6c. The run of the patch with the fix as it is on main (20261223-133144-2ff0):
  - one close per process, on the CPU painter: 0 of 72 processes died;
  - eighteen parts under our compositor: 372 checks pass, none fails and none is unjudged;
  - first frame of a small see-through app 40 ms, an opaque one 33 (medians of 7).
  - Not covered: x86_64, a real graphics card, Files in the image. The two Done when items are read with the pin.
  - The part see-through-start fails without the patch, so the branch lands with the pin and not before.
- 2026-12-23T14:54Z On it again after the stop of 14:37Z. The fork's 432b3e09 holds this patch unchanged: on its parent it gives the same tree as the file at 55b443e6c. joint-pin-d passed behaviour 1 to 4 on arm64 with it.
- 2026-12-23T14:59Z decoded-pixels.many.gone, which failed on two hosted runs with no leak: the rule is changed on kit/decoded-pixels-growth (da80b45a0).
  - What decides it is whether the allocator keeps its free room (about 42 MiB) or gives it back after a turn. The old rule took the room's growth from one turn to the next for a leak.
  - The new rule judges what the allocator has in use after each turn, 2 MiB at most. Measured: 0.11 MiB at most over 17 clean starts, 4 and 8 MiB with a picture kept each turn.
  - The pushed form has not run yet; it is in job 20261223-145711-03cb.
- 2026-12-23T15:18Z The two checks that failed on slow runners are corrected and tried: kit/first-content-slow-start, 813c57042, tests only.
  - decoded-pixels judges what is in use after each turn. It passes twice, and fails on both leaks made on purpose, 4 MiB kept each turn.
  - first-content judges the hold itself (150 ms) and the step to the first frame, by the app's own times. 36 pass as it is. It fails with nothing held, and with a hold of 600 ms.
  - Why three hosted runs were slow is not proven. An empty shader cache and files read again from disk are ruled out. Shared cores come closest, but do not explain the processor time those runs used.
  - Not shown: a whole run where the old check fails that way and the new one passes.
- 2026-12-23T16:58Z On main with tonight's pin, 46d500b7d. Nothing is left to do here: it waits only for the coordinator to close it.
- 2026-12-23T16:58Z Corrected: it does not wait only to be closed. Both items above are open. They need an image that holds tonight's pin: Files' first frame in the VM against 283 ms, then the same on a real graphics card.
- 2026-12-28T01:38Z blocked: A reading on an image: Files' first frame against 283 ms in the virtual machine, which every image build measures (the base's G8), and once on a real graphics card.
