---
id: T574
title: Launch files: a kept app's unit follows the graphical session, and survives a compositor that restarts
status: done
owner: t310-lock
area: kit
created: 2026-12-22
updated: 2026-12-26T12:36Z
---

## Goal

Found by the OS side on 2026-12-22, writing Files into the image (T519).

The unit file the framework generates for an app that runs without a window has no After= or PartOf= for the graphical session's target; the image adds both with a drop-in of its own. If the generator wrote them, the drop-in could go.

With PartOf= and the unit's start limit (3 starts in 60 s), a compositor that dies and comes back several times in a minute could leave the app's unit failed at its limit. The launch design says a launch resets it; nobody has verified that.

## Done when

- [x] The generated unit of an app that runs without a window is ordered after the graphical session and stops with it; the image's drop-in for Files is no longer needed (told to the OS coordinator)
- [x] A check: the compositor restarted four times in a minute, then a launch of the app opens its window
- [x] Checked by the coordinator and on main

## Log

- 2026-12-23T19:50Z assigned: t310-lock
- 2026-12-23T19:55Z started: The generator's part first; T796's hosted trial runs meanwhile
- 2026-12-23T19:57Z The generator writes After= and PartOf= the graphical session's target for an app that runs without a window (commit 04bbd3e48, branch kit/d-unit-session).
  - The app's unit has had no start limit since T693, so the goal's fault should be gone already; the check has to show it.
  - A finding on the goal's words: with the session's own compositor unit (three starts in 60 s), a fourth death in a minute ends the session. The check therefore takes that limit away and looks at the app's side only.
  - A trial runs on a hosted job: a real user manager and session bus, our compositor in a unit shaped as spec 34 says, Files with its generated unit, four kills, then a launch. Two cases that must fail go with it: the unit without the two lines, and with the old limit.
- 2026-12-23T20:04Z First trial (gh-51424730550): a user manager with its own bus runs inside a hosted job's container (systemd 259), and the generator's 15 unit tests pass. It stopped before the first case on a mistake of the check's own; repaired, second trial gh-51426275057.
- 2026-12-23T20:27Z Proved on a hosted job (gh-51429224275, arm64) with a real user manager and session bus. With the generated unit: the compositor killed four times within 5 s, Files stopped about 60 ms after each kill and was back after 1.2 s, and a launch then opened its window in 0.16 s. It stops with the session.
  - Two cases that had to fail do: without the two lines the launch after the fourth kill got no answer, and with the start limit of before T693 the unit is refused at its third return.
  - Handed over: kit/d-unit-session, 04bbd3e48.
  - Open, the coordinator's: where the check lives, in the image's test or in kit's workflow (it needs a privileged container). It is a trial on a branch until then.
  - Not run: x86_64, and the image itself.
- 2026-12-23T20:29Z checked: The generated unit of an app that runs without a window is ordered after the graphical session and stops with it; the image's drop-in for Files is no longer needed (told to the OS coordinator)
- 2026-12-23T20:29Z The coordinator decided: the check goes to the image's own test, as an OS task of its own that starts from the trial's script. The change is in the fifth tree (04bbd3e48).
  - The script's two loose lines are tightened: a unit that waits to be started again does not count as stopped, and an app that crashed and was restarted does not count as one that followed the session. Running once more to prove both.
- 2026-12-23T20:37Z The tightened script passes: gh-51431088098, arm64, Fedora's systemd in a container (branch kit/t574-user-manager, 47413d9dd, not for landing).
  - The unit as written: all five lines pass. Four kills in 4.8 s, the app stopped within 0.06 s and back 1.2 s after each; a launch then shows its window in 0.15 s; it ends with the session.
  - Without the two new lines, and with the old start limit: the lines that must fail do, the weak one ("stops with the session") now among them.
  - For the image's own test the compositor's start limit has to be thought of: the script's compositor has none, the image's has 3 starts in 60 s.
- 2026-12-23T22:17Z Nothing left to build on kit's side: the work is in the fifth tree and closes with its landing. The unit's part in the image is T1032.
- 2026-12-23T22:17Z Finished on my side: the change is in the fifth tree, and the check (kit/tests/ci/t574/check.py) and its three points are with the coordinator for the OS task. It waits for the tree to land.
- 2026-12-23T22:44Z checked: Checked by the coordinator and on main
- 2026-12-23T22:44Z On main in 169a6aa28. The second item is a trial on an image, asked of the OS side (T1032).
- 2026-12-24T00:24Z blocked: The OS side's trial on an image (T1032): the second item under Done when. Kit's part is on main.
- 2026-12-26T12:32Z checked: A check: the compositor restarted four times in a minute, then a launch of the app opens its window
- 2026-12-26T12:32Z The second item is met by the image's own test, G8's step on the session (T1032).
  - It kills the compositor four times and judges that this took under 60 s, that Files came back each time, and that a launch then opened its window. Without the unit's two lines the same reading has to fail.
  - I read the test's code on main and one run of it: base run 51504923165, where the job with G8 is green (x86_64). On aarch64 no such job runs on the hosted runners.
  - Nothing is left here on my side: the task is the coordinator's to close.
- 2026-12-26T12:32Z blocked: The coordinator closes it: every item under Done when is met, the last by the image's own test (T1032).
- 2026-12-26T12:36Z done

## Result

An app that runs without a window follows the graphical session: its unit starts after the session, stops with it, and survives a desktop that is restarted.
- Read on the image by the base system's own test: four ends of the desktop in under a minute, Files back each time, then a launch that opens its window (base run 51504923165, x86_64; no such test runs on arm64).
