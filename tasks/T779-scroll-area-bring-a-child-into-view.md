---
id: T779
title: Scroll area: bring a child into view, sideways too
status: done
owner: t674-canvas-zoom
area: kit
created: 2026-12-23
updated: 2026-12-23T16:32Z
---

## Goal

A scroll area can bring one of its children into view, sideways as well as up and down.

Files' columns view (T776) needs it: a folder opened in the last column adds a column at the right, and the keyboard moves to a column that may be out of sight.

Today a scroll area can be shown at its start or its end only from top to bottom, and only a list can bring one of its rows into view.

## Done when

- [x] In a scroll area that scrolls sideways, start and end mean its left and right ends
- [x] A child named by its key is brought into view by the smallest move, along both axes, in the frame that draws the change that added it
- [x] Moving the keyboard's focus into a child that is out of sight brings it into view, or it is written why an app does that itself
- [x] Checked on both architectures and on macOS; protocol.md and changes.md say it; Files' columns sample uses it

## Log

- 2026-12-23T11:58Z started
- 2026-12-23T12:00Z The design is sent to the coordinator. No renderer patch is needed: it already brings an element into view along both axes.
  - Planned: start and end of a sideways area, native.reveal(ref), and native.focusFirst(ref), which also brings the element into view.
  - Read, not run: a plain focus by code does not bring its target into view; Tab does.
- 2026-12-23T12:07Z Built on kit/t779-scroll-into-view (02a1337e4): start and end of a sideways area, native.reveal, native.focusFirst, their tests and docs, and the part scroll-into-view, which the workflow's macOS job runs too.
  - Nothing has run yet but the type check. One remote job is queued: the new check against main's code, then with the change.
- 2026-12-23T12:37Z First remote job (20261223-120712-8acf): with the change the new check passes 3 runs of 3, 9 results each, and the core's tests, lists, menu-ring, commands, assistive and table-in-view pass. The focus check under our compositor was not judged (no compositor binary there).
  - The job itself ended failed, both times by the job's script:
  - pan-both was given no scroll tracer, so it is not judged yet; and on main's code the app stopped at the first missing call, so the two sideways ends were not measured there.
  - A short second job does those two.
- 2026-12-23T13:14Z checked: In a scroll area that scrolls sideways, start and end mean its left and right ends
- 2026-12-23T13:14Z checked: A child named by its key is brought into view by the smallest move, along both axes, in the frame that draws the change that added it
- 2026-12-23T13:14Z checked: Moving the keyboard's focus into a child that is out of sight brings it into view, or it is written why an app does that itself
- 2026-12-23T13:14Z Second remote job (20261223-123735-1f36, arm64) passed: scroll-into-view 3 runs of 3 with the change, the react package's 54 tests, list-place and pan-both.
  - On main's code the end of a sideways area, the smallest move, both axes and the added column fail, as they should. The start passed there without proof, since the strip never left it: the check now asks that it was at its end first (509e9caf1).
  - main is merged in (7fc3b8c5f): two docs conflicted, both sides kept. The merged code is type-checked only.
  - Left: the workflow run, for the merged head, x86_64, macOS and the focus check under our compositor; and Files' columns sample (T776).
- 2026-12-23T13:26Z The workflow run 51341314209 failed, for two reasons:
  - arm64: the code built, then GitHub's runner gave up after 120 s on hashFiles in the step 'Hand cargo's sources to the unit job'. No arm64 or x86_64 test ran.
  - macOS: this task's new step. The app started on the software painter and reported no first frame in 20 s. It was the only macOS check that forces that painter; it now leaves the choice to the renderer, as the check before it does, which drew. Likely the cause, not proven until a macOS run.
  - main is merged in again (5d1174bb8). It needs a new run.
- 2026-12-23T13:53Z Workflow run 51343786880: two failures, both in this task's own files.
  - macOS: the window draws now, and the first two results pass. Then the check stopped, waiting for a frame after a press that changes nothing. It now reads the places at rest, and asks a frame only of a press that must draw one.
  - unit-pictures (arm64): the check's app had two classes in one className, which the structure test refuses. Fixed; that test was missing from the remote jobs.
  - main merged in (dbeec5a31). A remote job runs the rewritten check before and after, with the packages' unit tests.
- 2026-12-23T14:32Z Hosted run 51351674651 on dbeec5a31: every arm64 job and the macOS job passed; x86_64 was still running when read.
  - scroll-into-view on macOS: 8 results, all PASS. The ninth, the focus ring, needs real keys and is Linux's.
  - Not run: the rewritten check on main's code, with 10 repeats on the change. The build machine refused the job (13 GB free, 15 needed). The version before it did fail on main (20261223-123735-1f36), and the ways it judges a move are the same.
- 2026-12-23T14:34Z Taken by the coordinator for the joint run at dbeec5a31. The proof on main's code may follow the landing.
- 2026-12-23T14:49Z The short job is on the build machine (20261223-144950-4565): the check on main's code, which must fail, and ten repeats with the change.
- 2026-12-23T14:57Z The missing proof is there (remote job 20261223-144950-4565, on dbeec5a31):
  - on main's code the check fails at each of the five cases it reaches: end, start, smallest move, both axes, added column. It stops there, as main has no focusFirst, so the four focus checks were not run on main.
  - With the change: ten repeats, 9 results each, 90 PASS, no FAIL.
- 2026-12-23T16:32Z checked: Checked on both architectures and on macOS; protocol.md and changes.md say it; Files' columns sample uses it
- 2026-12-23T16:32Z done

## Result

A child can be brought into view, sideways too: native.reveal and native.focusFirst. On main with the renderer's pin; checked on arm64, macOS and x86_64 (run 51367326535).
