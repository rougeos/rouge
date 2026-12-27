---
id: T465
title: macOS: the first start compiles the shaders at run time (5 to 7 s), the precompiled libraries being stale
status: done
owner: t389-perf
area: kit
created: 2026-12-22
updated: 2026-12-27T21:33Z
---

## Goal

On macOS a first start with no pipeline cache takes 5 to 7 seconds on main, measured by the pill-ends agent on 2026-12-22 (a one-entry canvas, six starts): the shaders are compiled at run time, because the precompiled Metal libraries and their sentinels in the renderer have been stale since our corner patch changed the shader sources. A warm start is about 0.85 s.

Find what regenerating them takes without running the renderer's own tests (which we never do), whether it can be a step of the fork's move, and what a cold start is with them fresh.

## Done when

- [x] Measured: a cold and a warm start on macOS with stale and with fresh libraries, same machine, alternated.
- [x] A way to regenerate them that does not compile or run the renderer's test suite, written into the fork's steps; or the reason there is none, and what the cold start costs a person (once per update, or more often).
- [x] Checked by the coordinator and on main.

## Log

- 2026-12-23T22:47Z assigned: t389-perf
- 2026-12-23T22:47Z started: Started: first how long a first start takes on a hosted macOS runner, with and without kept shaders, with stale and fresh libraries. Nothing runs on the owner's Mac.
- 2026-12-23T22:55Z A macOS trial is started (branch kit/t465-mac-trial, never to land).
  - It measures starts of two apps with the libraries as they are, makes the libraries again, builds the module with them, and measures both by turns, each start cold and then with what it kept.
  - The maker: the renderer's own script, with its two test runs replaced by one small program of ours. Nothing of the renderer's tests is compiled or run.
  - A check that needs no build tells when the shaders have changed since the libraries were made. On today's pin it says they are not known to match.
- 2026-12-23T23:22Z First figures, from a hosted macOS runner (run 51458135565; seven starts of each, by turns; launch to the first frame, medians).
  - Nothing kept, the libraries as they are: 540 to 756 ms, over three apps.
  - Nothing kept, the libraries made again: 226 to 239 ms.
  - With what an earlier start kept: 156 to 212 ms, either way.
  - So a first start there loses about 0.3 to 0.5 s to the stale libraries, not 5 to 7 s.
  - The runner's graphics card is a virtual one, on which the renderer keeps no archive of its own. A real Mac does more on a first start, and this run cannot show how much.
  - The 5 to 7 s of 2026-12-22 was a whole canvas snapshot command with a new home folder, not a window's first frame.
  - The maker works: 2 min 43 s on that runner, with Xcode 16.4, and no test of the renderer compiled or run. Its patch is 1.0 MB of text, 25 files.
  - A second run now proves that nothing is left to compile, and repeats the snapshot measurement with both modules.
- 2026-12-23T23:47Z The second macOS run (51462742393) is green, and its figures agree with the first.
  - With the new libraries nothing is left to compile: 0 of the renderer's own pipelines.
  - The maker gives the same bytes twice: both runs' patches are identical (1.0 MB, 25 files).
  - First frame, nothing kept: 617 to 696 ms with the stale libraries, 239 to 262 ms with new ones. With shaders kept: 164 to 239 ms either way.
  - A pass's first use, compiled against taken from the library: the backdrop blur 180 to 13 ms, the layers' effects 671 to 53 ms, a video 133 to 8 ms. So the first menu or dialog gains too, not only the window.
  - The snapshot command of 2026-12-22, whole: 2.3 s in a new home folder, 1.7 s with one that was used. With new libraries: 1.7 s both times.
  - So the 5 to 7 s could not be reproduced there. A runner has no real graphics card, so what is left on a real Mac is not known.
  - A third run compares the canvas's pictures with both modules, since built-ahead shaders draw everything on macOS from then on, and tries the check that is to go in the macOS job.
- 2026-12-24T00:13Z Third macOS run (51466822991): the check and the maker work as a step of the macOS job, on today's stale pin (4 min 14 s, a warning and the patch in the logs).
  - Pictures at scale 2, 279 entries, light and dark: 552 are the same with both modules, bit for bit. The other 6 differ between two runs of one module and say nothing.
  - Pictures at scale 1: not compared. The snapshot with the new libraries failed there, about 20 s after its start; the reason was not kept.
  - That one failure is not explained. Nothing is proposed until it is: a fourth run repeats it a hundred times with each module and looks at where a stuck one stands.
- 2026-12-24T00:59Z The one failed start is explained, and it was not the libraries: a hundred more starts, fifty with each module, none failed (run 51470860048).
  - A canvas over all the entries took 15 to 20 s to load on that runner, with either module, and the snapshot gives up at 20 s. The time is the emoji picker prototype's full catalog, made when its file loads: 10.6 s with Node 22, which the macOS runner has, 0.47 s with Node 26, which the pin and the build container have (hosted run gh-51477920460). That the failed start stopped at this limit is a deduction: its own message was not kept.
  - The macOS job on main takes no such snapshot, so nothing on main is affected.
  - Pictures with the new libraries: 279 entries, light and dark, at scales 1 and 2: the same, but for the 5 or 6 pictures that differ between any two runs.
  - Pushed: kit/t465-metal-libraries at 13d99b386 (the maker, the check, the macOS job's step, the documents) to land; kit/t465-libraries-proposed at cbf9171d2, one commit more, the proposed patch for the fork (1.0 MB, 25 files), which applies to main's pin 24870d5b.
  - Not measured: a real Mac's cold start. The runner's graphics card is a virtual one.
- 2026-12-24T01:00Z checked: Measured: a cold and a warm start on macOS with stale and with fresh libraries, same machine, alternated.
- 2026-12-24T01:00Z checked: A way to regenerate them that does not compile or run the renderer's test suite, written into the fork's steps; or the reason there is none, and what the cold start costs a person (once per update, or more often).
- 2026-12-24T01:22Z The coordinator's decision: the new Metal libraries go in with the renderer's next move to upstream (T385), not before. They shorten the first start after an update on a Mac from 540 to 756 ms to 226 to 262; the move replaces the shaders, so they would be built twice within three weeks.
- 2026-12-24T01:30Z The coordinator's decision: the new Metal libraries wait for the renderer's next move to upstream (T385). What they buy is the first start after an update on a Mac, and the move replaces the shaders they are built from.
  - For whoever does the move, on the branch kit/t465-metal-libraries (13d99b386, the tool; 3d42cc48b, the move's step in the README, a commit that lands alone):
  - Are they stale: `kit/patches/rune/metal-libraries check RENDERER`, a checkout of the fork; any system, under a second, no build.
  - Build them: `kit/patches/rune/metal-libraries make RENDERER PATCH`, on a Mac with Xcode or a hosted macos-15 runner, 3 to 4 minutes. Apply the patch as the last commit on the fork, then pin it.
  - Then check the first start on macOS: 226 to 262 ms with new libraries on the hosted runner, 540 to 756 with stale ones.
  - The patch for the pin 24870d5b is on kit/t465-libraries-proposed (cbf9171d2). It is good for those shaders only: after the move, build it again.
- 2026-12-24T01:30Z The emoji picker prototype's full catalog, repaired on kit/t465-emoji-catalog at 47971eeab, to land: it asked the engine about every pair of emoji, about four million times, each time a canvas loaded its entries; now about 95,000 times.
  - 10.5 s to 0.30 s with Node 22, 0.47 s to 0.06 s with Node 26, and the same 3,813 emoji in the same order with both (hosted run gh-51482757165; its unit tests and the type check pass).
  - No line of kit.yml chooses the macOS job's Node: it is the one on the runner's image, Node 22.
- 2026-12-24T01:30Z blocked: queued behind T385 (the renderer's next move to upstream), the coordinator's decision
- 2026-12-24T01:40Z The coordinator wants the macOS jobs of kit.yml on the Node we ship, 26.15.0, in place of the image's 22. One step after the checkout, pinned by version and sha256, on kit/t465-node-mac.
  - A trial runs both macOS jobs' checks with it (kit/t465-node-mac-trial, never lands), on the module that run 51473038232 built and checked with Node 22.
- 2026-12-24T02:03Z The macOS jobs' Node: kit/t465-node-mac at 4f636862c, to land after the OS coordinator has read its lines in kit.yml.
  - Both jobs' checks are green with Node 26.15.0 on macOS 15 and 27 (trial run 51484563128); the step takes 5 s. The images' own are 22 and 24.
  - One check, os.mac.present, took 118 s against 79 there. By turns, eight times (51486172687), it takes 76 to 92 s with Node 22 and 76 to 95 s with 26: not Node.
  - This task then waits for T385 only.
- 2026-12-24T02:04Z The OS coordinator has read 4f636862c and has no objection. Told both coordinators that the macOS jobs download Node in every run, where the container does so only when its image is made.
- 2026-12-24T05:05Z checked: Checked by the coordinator and on main.
- 2026-12-24T05:05Z The check of a first start and the Node we ship on the macOS jobs are on main in 8a88c71bd and a861e74b5. The new libraries come with the renderer's move (T385).
- 2026-12-27T21:33Z done

## Result

Measured, and written into the steps of the renderer's move (kit/patches/rune/README.md): the libraries are made anew with it in January (T385).
