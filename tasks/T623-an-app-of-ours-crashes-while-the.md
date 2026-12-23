---
id: T623
title: An app of ours crashes while the compositor goes away under it
status: done
owner: t258-painter
area: kit
created: 2026-12-23
updated: 2026-12-23T08:30Z
---

## Goal

Seen on the laptop's trial by the Mac coordinator, 2026-12-23: when the compositor was restarted, an app of ours (Tasks) ended with a segmentation fault while its connection to the compositor was being torn down. The trace ends in the Wayland client library destroying an object (wl_proxy_destroy, called from our native module) after the connection was gone.

The pieces of the shell and both apps came back in under 600 ms, so nothing was lost that time; but an app that crashes instead of ending is a core dump at every restart of the compositor, and it is in the way of an app surviving one (T574).

The owner's rule (D86): a single app should never be able to crash the desktop; the reverse holds for our own code too.

## Done when

- [x] Reproduced without the laptop: the compositor ended under a running app of ours, on both painters, 20 times; the fault or its absence counted
- [x] The cause named (which object is destroyed after the disconnect, ours or the renderer's) and fixed where it is; if in the renderer, as a patch on the fork
- [x] A check: the compositor ends under an app, the app ends with a clean status and no core, 20 of 20

## Log

- 2026-12-23T05:42Z The Mac coordinator, 2026-12-23: it happens at every restart of the compositor, 5 of 5, in Tasks; and once another app of ours aborted when the service manager's restart limit was met on a fast fourth restart. So it is a reliable fault. Moved up: handed out now.
- 2026-12-23T05:43Z assigned: t258-painter
- 2026-12-23T05:43Z started
- 2026-12-23T05:43Z Handed to the agent that built the shell's surfaces in the framework: reproduce on the build machine (the compositor ended under an app, 20 times, both painters), name which object is destroyed after the disconnect and whose code does it, fix where it is; a hosted run on the coordinator's word.
- 2026-12-23T05:45Z Started on branch kit/t623-compositor-gone, from main.
  - The check: packages/components/test/compositor_gone.py, part compositor-gone, shard 2 (the shard of the parts that run under our compositor). It runs the components' app window under our headless compositor, ends the compositor (SIGTERM, then SIGKILL), 20 rounds each, on the gpu and cpu painters, with the window's shape objects (--title-bar hidden) and without. It counts the app's exit status or signal, and whether it said why.
  - First suspect, from reading the code: backend-rune/src/shape.rs. Its Shaped object lives in a thread-local, holds proxies on the renderer's own wl_display (Backend::from_foreign_display), and destroys them in Drop with no check that the display is still alive.
  - One remote job started (9e4c5fa8, [skip ci]): a build that keeps symbols, the check before any fix, then one round of each kind under gdb.
- 2026-12-23T05:52Z Waiting on the remote build machine: the job has been queued for a slot since 05:46Z (two kit jobs at once, mine fourth in line, now first).
- 2026-12-23T06:01Z Reproduced on the build machine (job 20261223-054548-0374, 9e4c5fa8): 20 rounds of each case, 160 in all.
  - With our shape objects (--title-bar hidden, Tasks' way): SIGSEGV in every round, 80 of 80, on gpu and cpu, by SIGTERM and by SIGKILL. Each app logged the renderer's line 'run: OS windowing error: Wayland display read error: Broken pipe' just before.
  - Without them (the compositor's title bar): status 1 in every round, 80 of 80, with the same line, within 30 ms.
  - So the fault is ours: shape.rs. The renderer ends its loop on the lost connection, closes its display and exits 1 on the window's thread; the C library's exit then runs that thread's destructors, and Shaped's Drop destroys our proxies and our queue on the closed display.
  - gdb could not be installed in the container (no root), so the frames are named from the variant comparison and the code, not from a backtrace.
  - The compositor would not build in the container (libudev missing for smithay's udev); the slot's existing binary was used.
  - Fix pushed as 9f24772c: what is left of Shaped when the thread's destructors run is forgotten, not destroyed. The check now expects status 1 and the renderer's line. The after-fix job runs compositor-gone and shape.
- 2026-12-23T06:01Z checked: Reproduced without the laptop: the compositor ended under a running app of ours, on both painters, 20 times; the fault or its absence counted
- 2026-12-23T06:22Z After the fix (job 20261223-060137-0862, 9f24772c): compositor-gone passes 8 of 8 cases. Every round, 160 of 160, ends with status 1 and the renderer's line, within 0.06 s, with no signal.
  - The shape part also passes in full.
  - Reported to the coordinator with the counts before and after. The branch touches only kit/.
- 2026-12-23T06:22Z checked: The cause named (which object is destroyed after the disconnect, ours or the renderer's) and fixed where it is; if in the renderer, as a patch on the fork
- 2026-12-23T06:22Z checked: A check: the compositor ends under an app, the app ends with a clean status and no core, 20 of 20
- 2026-12-23T06:23Z The coordinator has read the counts. The hosted run waits until the train of four lands on main. Then I merge origin/main into kit/t623-compositor-gone and say whether shape.rs or the shard list conflicted.
- 2026-12-23T06:55Z main is merged into the branch (7b8db662, no conflicts). The merge brought a second place with the same pattern: material.rs (T530) keeps our objects on the renderer's display in a thread-local whose drop uses the display, and a thread of ours reads that display.
  - Read in the code, not run yet. Next: the counts on the merged head before and after a fix there.
- 2026-12-23T06:56Z The same change for the material is on the branch (461ede7f): its objects are forgotten at the thread's end, as the shape's are, and its reading thread forgets its queue when the connection is lost.
  - The check now makes sure in each round that the shaped window has told both its shape and its material.
  - A remote job counts the merged head without and with the change.
- 2026-12-23T07:07Z Counted on the merged head, with the shape's fix but not the material's: the shaped window ends with SIGSEGV in 80 of 80 rounds, the plain one with status 1 in 80 of 80. So the second place is real.
  - The count with the fix did not build (461ede7f missed an import; 9735ba1e has it) and is running again.
- 2026-12-23T07:26Z With both places changed (9735ba1e), on the merged head: the shaped window ends with status 1 and the renderer's line in 80 of 80 rounds, and in 400 of 400 in a longer count. The plain one: 80 of 80. The shape and material parts pass.
  - Left open: a narrow race between the material's reading thread and the renderer closing its display, read in the code and not seen in any round. An open popup in a surface of its own (off by default) was not tried.
  - Reported to the coordinator, who starts the hosted run.
- 2026-12-23T08:30Z done

## Result

When the compositor ends under a running app, the app now ends with a clean status and no crash report.

The fault was ours: two objects were destroyed on a connection that was already gone. They are now forgotten instead.

160 of 160 on arm64, on both painters (run 51276014227); the x86_64 runner does not judge it. On main at 790fc3d2; the apps and the Mac side are told.
