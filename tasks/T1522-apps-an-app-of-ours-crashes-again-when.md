---
id: T1522
title: Apps: an app of ours crashes again when its compositor goes away under it
status: done
owner: kit-coordinator
area: kit
created: 2026-12-25
updated: 2026-12-25T10:25Z
parent: T426
---

## Goal

An app that loses its display ends by itself, and says why.

Seen on the test PC by the OS side, 2026-12-24: as a session was stopped with Tasks open, Tasks ended with a segmentation fault right after "Wayland display read error: Broken pipe". Another app without a named window ended with status 1, as it should.

This was repaired once (T623), for the window's shape and its material. The names of windows, which came later with the apps that come back (T426), keep objects on the same connection. Read in the code, not shown yet: they are let go of as the thread ends, when the display is already closed.

A crash costs a core dump at each sign-out, so time and memory for a moment.

## Done when

- [x] The compositor ended under an app of ours with a named window, 20 times by each signal on both painters: the app ends with a status of its own and says why, never by a signal
- [x] The same check, seen to fail with today's code
- [x] Every module that keeps objects of its own on the window's connection is looked at, and says how it lets go of them

## Log

- 2026-12-25T05:19Z assigned: t1522-display-gone
- 2026-12-25T05:19Z started
- 2026-12-25T05:21Z Cause shown by reading: window_names.rs kept the Session (queue, connection) and each window's Named in thread-locals that drop at thread end, on the renderer's closed display. The check stayed green because its app has no id and no data folder, so no window had a name. Check added (variant 'named', commit 7ec26017e), repair committed after it. A hosted job counts both.
- 2026-12-25T05:22Z How shape.rs lets go: Shaped is in Held, destroyed as its window is released (and a shape object as its controls leave); what is left at the thread's end is forgotten.
- 2026-12-25T05:22Z How material.rs lets go: Link and each surface's Marked are in Held, destroyed as the surface is released; its reading thread forgets its queue when the connection is lost. The narrow race left by T623 (that thread reading as the renderer closes the display) is unchanged.
- 2026-12-25T05:22Z How popup_exit.rs lets go: Told is in Held, destroyed as any window is released; forgotten at the thread's end.
- 2026-12-25T05:22Z How window_names.rs lets go (repaired): Named is in Held, destroyed as its window is released; the Session is never dropped (ManuallyDrop), so its queue and objects are not destroyed at the thread's end.
- 2026-12-25T05:22Z restore.rs (on kit/t1509-restore-launch): its question uses a connection of its own, not the renderer's display, so no such fault. Its one use of the windows' connection is a clone for one roundtrip on kit-restore; never the last clone, so nothing is destroyed. Read, not run: a compositor that dies during that roundtrip could race the renderer closing the display.
- 2026-12-25T05:22Z Jobs out: gh-51731270150 (check after and before the repair), gh-51731317921 (the repair compiled on T1509's kit/), and the whole kit run of 7d1d0fa3d.
- 2026-12-25T05:32Z The coordinator has read the diff: what is kept for the thread's life is no longer dropped at its end, and the check has a window with a name. Waiting for the count with today's code (it must fail there) and the whole run.
- 2026-12-25T05:35Z Job 51731270150 (arm64, gpu and cpu, 20 rounds by SIGTERM and SIGKILL), 7d1d0fa3d: with the repair 12 of 12 cases pass (240 of 240 rounds status 1 with the renderer's line). With window_names.rs as before: the 4 'named' cases fail, SIGSEGV in 80 of 80 rounds; the 8 others pass. The repair also compiles on kit/t1509-restore-launch's kit/, no warnings (job 51731761221).
- 2026-12-25T05:35Z checked: The compositor ended under an app of ours with a named window, 20 times by each signal on both painters: the app ends with a status of its own and says why, never by a signal
- 2026-12-25T05:35Z checked: The same check, seen to fail with today's code
- 2026-12-25T05:35Z checked: Every module that keeps objects of its own on the window's connection is looked at, and says how it lets go of them
- 2026-12-25T05:48Z Kit run 51731332668 (7d1d0fa3d): red in behaviour-1, window-names (names.at-once and after: 'the GPU adapter can't present to this window'), in the check of the module I changed. All other arm64 jobs and macOS passed; x86_64 did not run. Taken as ours until shown otherwise: a job now runs window_names.py 15 times with the repaired file and 15 with main's.
- 2026-12-25T06:05Z Job 51734609145, window_names.py 15 rounds a side in turn: with 7d1d0fa3d's window_names.rs 15 of 15 red, with main's 15 of 15 green (21 PASS each). The fault was mine. The compositor answered 'the session has a toplevel of that name' and ended the connection; the GPU lines came after.
- 2026-12-25T06:05Z Why: for a further window, windows.rs gone() calls forget before the release hook (or without it). window_names.rs relied on dropping the entry to destroy the name; with Held that drop forgets it. Fixed in 292d3382b: forget releases first, as material.rs does.
- 2026-12-25T06:05Z Correction to the shape.rs line above: a further window's shape object is not destroyed when it closes (shape::forget drops into Held before the release; rouge_window_shape_v1#69, #83, #72 have no destroy in the job's log, the material ones have). Since T623, on main. No crash and no check red from it; not changed here.
- 2026-12-25T06:05Z Out: job 51736723741 (window_names.py 15 rounds, then compositor_gone.py, on 292d3382b) and a new whole kit run.
- 2026-12-25T06:07Z How shape.rs lets go (correcting the lines above): a window's Shaped is in Held; it is destroyed as the window is released, and, since 4392879a6, by shape::forget as a further window goes (the renderer may say 'released' only later). material.rs did that already, window_names.rs since 292d3382b. popup_exit.rs cannot leave one behind: it has one object for the whole app, in no window's entry, taken out as any window is released.
  - 4392879a6 also adds names.let-go-of to window_names.py (a further window opened and closed: every shape, material and name object destroyed before the window) and gives compositor-gone's named case a further window.
  - Out: job 51736965206 (the head, then each of the three releases taken out, then main's window_names.rs on the named case) and the whole kit run.
- 2026-12-25T06:50Z Done on 4392879a6. Kit run 51736953380: all jobs green, arm64, macOS and x86_64; compositor-gone 12 PASS and names 22 PASS on each architecture (the UNJUDGED lines are four launches ones on each, not of this change).
  - Job 51736965206: names 5 of 5 rounds 22 PASS; compositor-gone 12 of 12. Each release taken out turns names.let-go-of red (name, shape, material objects kept); main's window_names.rs turns the four named cases of compositor-gone red (SIGSEGV).
  - Job 51736723741 (292d3382b): window_names.py 15 of 15 green.
  - Waits for the coordinator to land.
- 2026-12-25T06:50Z assigned: kit-coordinator
- 2026-12-25T06:50Z Accepted by the coordinator at 4392879a6: each diff read, the whole kit run 51736953380 read job by job (green on both processor types and on macOS), and the fault job 51736965206.
  - With the code of main put back, the app ends by a crash in 80 of 80 rounds. With the repair, in none.
  - Each of the three releases taken out alone turns `names.let-go-of` red, and it names the object that stayed.
  - It is in the next joint build (kit/joint-q).
- 2026-12-25T07:51Z done
- 2026-12-25T10:25Z Looked at on the test PC by the OS side, on main's own image (b270bda2b), with the compositor killed while Tasks, Demo, Files, Calculator and Chromium were open. The three of ours end with status 1 and one line that says why. No core dump and no failed unit is left, and the session is back by itself with Tasks, Demo and Files.

## Result

On main in 3608a7625: an app of ours ends with a status of its own and says why when its compositor goes away, also with windows that the desktop knows by name; kit run 51744978387 and desktop run 51740838218, read job by job.
With the code before, it crashed in 80 of 80 rounds. A closed window's name and its shape are let go of with it now, which the shape was not since T623.
Read in the code and not run: two threads that could still be reading as the renderer closes its display (written on T1509).
