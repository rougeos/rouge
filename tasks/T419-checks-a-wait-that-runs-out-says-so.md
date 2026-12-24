---
id: T419
title: Checks: a wait that runs out says so
status: done
owner: t298-bar-pictures
area: kit
created: 2026-12-22
updated: 2026-12-24T02:26Z
---

## Goal

A wait in a check or in the canvas's control server that runs out says so.

From the weekly performance review (T389): a wait that polls, gives up silently and goes on hid a regression for a day (T410: 33 s a run, green). The review lists five more of that shape: the scale change, settle, the sync's slow field, the wait for sockets, and three idle timeouts that are swallowed.

Each prints a line when it runs out, or fails where running out is always a fault, and the job's summary counts them.

## Done when

- [x] Each wait listed in the review either fails or prints a counted line when it runs out; a run's summary shows the count, zero on main.
- [x] A new wait of that shape has one helper to use, in the control server and in the tests' library, named in kit/docs/ci.md.
- [x] Checked by the coordinator and on main.

## Log

- 2026-12-22T04:58Z assigned: unassigned
- 2026-12-23T20:21Z assigned: t298-bar-pictures
- 2026-12-23T20:21Z started
- 2026-12-23T20:27Z Built on kit/t419-waits-say-so (5d36b8d9d), a trial running on a hosted runner.
  - The slow second save of canvas-control.hot-update (3,040 ms on every run) has a cause: Vite's watcher drops a change of a file within 50 ms of the last one it reported, and never reports it. The control server waited its full 3 s for it. Now it tells Vite itself after 100 ms.
  - Fails when it runs out: the device scale (an error, as the window's size since T410), an app's sockets (wait_sockets).
  - Prints a WAIT line: commits that do not stop, a window not at rest, a save the watcher did not report, an update that did not reach the app; and nine places in the checks that dropped a failed idle.
  - One of the review's places is no longer of that shape: demo_checks.py judges its idle.
  - Left as it is, with its reason in a comment: the switching bench, which visits entries that move for ever.
  - The job summary and the shards' sum have a WAIT column and list the lines.
  - Tests: 7 of the server's helper and waits over stand-ins, 4 of the tests' helper and the summary, pass on the Mac.
- 2026-12-23T21:13Z First trial read (hosted run gh-51430721804, 5d36b8d9d, arm64): conformance, worker, restart, switches, cap centring and 17 behaviour parts.
  - The hot-update check's three saves take 41, 139 and 38 ms; the second took 3,040 on every run before.
  - No app's socket was missing anywhere, and no update or save ran out.
  - Three FAIL lines, all of the trial's own making: scroll-replay, mac-list and pan-both need the scroll tool, which the trial replaced with a stand-in.
  - Two WAIT lines, both waits that could not end in time:
  - the worker check waited for rest in a window whose loader never stops turning. That wait is gone.
  - the motion set's slow panel moves for about 3 s, as long as the wait. A request can now say how long its motion may take (rest, in seconds).
  - Second trial running at b715e6296 (gh-51439377060): the worker, the motion set, the Tasks app's checks and the behaviour parts not run yet.
  - Not judged in a trial, for want of our compositor: focus-dismiss and overlay-surfaces, two of the scripts this changes. The joint tree's run judges them.
- 2026-12-23T22:00Z Second trial read (hosted run gh-51439377060, b715e6296, arm64, with our compositor this time): the worker, the motion set, the Tasks app's checks and 30 behaviour parts, no FAIL. It was stopped at the job's limit of 45 minutes, in first-content.
  - focus-dismiss, one of the changed scripts, ran in our compositor: 10 pass, no wait ran out.
  - The worker and the motion set count no WAIT any more.
  - Three WAIT lines in the windows part: its three motions played ten times slower last longer than the 3 s a request waits. They now say so (31c3c514e).
  - Third trial running (gh-51448080297): windows, overlay-surfaces, the parts the second did not reach, and the three conformance groups that need the scroll tool.
- 2026-12-23T22:00Z Correction to the entry before: 36 behaviour parts, not 30, and a 37th (image-fonts) not judged, as the image's fonts are not on a trial's runner.
- 2026-12-23T22:47Z Third trial read (hosted run gh-51448080297, 31c3c514e, arm64, with our compositor): 49 behaviour parts, windows and overlay-surfaces among them: no FAIL and no WAIT line. It was stopped at the job's limit in table-open.
  - Main (the fifth build) is merged in, 8a59c9378. One conflict, in focus_at_start.py's imports. Nothing the build brought has the shape: a scan finds only the two places left on purpose.
  - A last trial runs on that head (gh-51456741520): the parts not reached, the ones new on main, every changed script again, and the three conformance groups that need the scroll tool.
- 2026-12-23T22:47Z Correction: the third trial finished 50 behaviour parts, not 49.
- 2026-12-23T22:47Z checked: A new wait of that shape has one helper to use, in the control server and in the tests' library, named in kit/docs/ci.md.
- 2026-12-23T23:07Z Last trial read (hosted run gh-51456741520, 8a59c9378, arm64): no FAIL and no WAIT line in the worker, table-open, table-edit, focus-at-start (sway), surface-gap, input-at-once, motion-set, windows, several-surfaces (sway), older-bundle, list-ends, label-selection and soft-hyphens.
  - This runner had neither our compositor nor the scroll tool, unlike the two before. So these have not been judged on this branch:
  - desktop-look, shell-menus, pinch, and the halves in our compositor of desktop-program, several-surfaces and focus-at-start;
  - the conformance groups scroll-replay, mac-list and pan-both, and canvas-control again on this head;
  - overlay_surfaces_mac.py, which runs on macOS only.
  - The sixth tree's run judges them, with the WAIT count.
- 2026-12-24T00:47Z In the sixth tree (kit/joint-f0, 7da40353c); its full run 51473038232 is going. I read its lines and the WAIT column when it ends.
- 2026-12-24T01:02Z Read in the sixth tree's full run (51473038232, kit/joint-f0 at 7da40353c), arm64 and macOS:
  - The WAIT column is there in every job's summary, and it is 0 in every stage: conformance, the four behaviour shards, the worker, the Tasks app, the pictures' three.
  - All that my trials could not judge passes: the scroll groups with their tool, desktop-look, shell-menus, pinch, the halves in our compositor, and os.mac on macOS.
  - canvas-control.hot-update: 38, 138 and 37 ms.
  - Not covered: x86_64, which did not start because one arm64 part failed (the launcher's, stopped by its timeout; not this task's). What that part prints after that point is not counted either.
- 2026-12-24T02:25Z checked: Each wait listed in the review either fails or prints a counted line when it runs out; a run's summary shows the count, zero on main.
- 2026-12-24T02:25Z checked: Checked by the coordinator and on main.
- 2026-12-24T02:26Z done

## Result

On main in 4b493d74a: a wait that runs out says so, and each job's summary counts them; kit run 51486420154 and desktop run 51480052883, read job by job (Linux arm64 and macOS).
