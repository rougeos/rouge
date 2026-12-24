---
id: T1296
title: Activation: an app on GTK 3 that a person starts comes to the front
status: done
owner: t378-toolkit-look
area: kit
created: 2026-12-24
updated: 2026-12-24T08:49Z
parent: T511
---

## Goal

Seen on the test PC by the base system's coordinator: a press on the development strip's "GTK dialog" opened the dialog behind the window in front, with a mark that it asks for attention.

The strip passes its press on, as our launcher does. It gives it under the newer of two names. GTK 3 reads only the older one, by its sources; GTK 4 reads both, and other desktops give both.

So every GTK 3 app started by a press has this fault, from the launcher too. T511 tried GTK 4, Qt and two browsers, and not GTK 3.

## Done when

- [x] GTK 3 is in test/toolkits/activation.py: with the new name alone its window stays behind, with both names it comes to the front, on both processors
- [x] What we start for a press gets the token under both names: from an app's own start, from the launcher, to open a file, and over the bus
- [x] Our own apps take the older name out of their environment at their start, so that nothing they start inherits it; a check fails without it
- [x] It is known whether Flatpak passes the older name into a sandbox, and written down

## Log

- 2026-12-24T07:00Z started
- 2026-12-24T07:04Z Branch kit/t1296-gtk3-token (1acd47878): the toolkit check starts GTK 3 too, and every toolkit with the token by both names, by the new one, and by none
  - a call over the bus is tried the same three ways, for GTK 4 and GTK 3
  - a first job runs on arm64 (gh-51532421875): also GTK apps typed in a real terminal that was itself started with both names, and a GTK 3 app of the store's in its sandbox
  - no code of the framework yet: the measurement comes first
- 2026-12-24T07:14Z Measured on arm64 (gh-51532421875): GTK 3.24.52 reads only the older name, as its source says
  - started, started again, and called over the bus: with the new name alone its window opens behind with the mark, with both it opens in front, before its first picture
  - GTK 4, Qt, Firefox and Chromium with both names: as with the new one alone. Each uses the token once, and a second use of it brought nothing forward
  - Flatpak passes both names into a sandbox: a GTK 3 app of the store's opens behind with the new one alone, and in front with both
  - a real terminal started with both leaves neither to its shell, and GTK 3 and GTK 4 apps typed in it open in front
  - the same runs on x86_64 now (gh-51533859775), with one more case: a program that does leave the older name, used, to what it starts
- 2026-12-24T07:15Z The image's side: the development strip's script passes the second name on when it is set. It is written and goes to main with the next landing of the base; it does nothing before the pin that brings Kit's part.
- 2026-12-24T07:22Z The framework's change compiles and its own tests pass (gh-51533903932, arm64): 383 of kit-core's units, 67 of the backend's, the interface's list written again
  - 0dcf04490: the list, and the compositor's page with what was measured
  - the full checks run on it (51535123707, arm64 and macOS)
  - the base system's side of it, one line in rouge-dev-app, is written by its coordinator (#9628)
- 2026-12-24T07:34Z x86_64 (gh-51533859775): a GTK 3 app of the store's in its sandbox behaves as on arm64, in front with both names and behind with the new one alone
  - the other toolkits were not there: the check's fetch.sh took 32-bit packages too, which do not resolve. It had never run on x86_64. Repaired in the job, and run again (gh-51537113896); the same line goes into the branch when its full run has ended
- 2026-12-24T07:43Z x86_64 (gh-51537113896): every figure as on arm64. GTK 3 behind with the new name alone, in front with both; the others unchanged by the second name
  - a used token left behind under the older name does no harm: GTK 3 and GTK 4 apps typed in a terminal that leaves one open in front, as without it
  - GTK 3's window in the scroll check moves as before (6.3 times)
  - the checks are now broken on purpose, one piece at a time (gh-51538549233)
- 2026-12-24T07:49Z The full run 51535123707 on 0dcf04490: every arm64 job on Linux is green
  - macOS is red at one step, os.mac.several, which stops after its early line. That is the fault of the check that 7ecf14c7d repairs in the tree, after my base; the tree's run before it failed at the same step, and its present one passes
  - x86_64 and macOS 27 still run
- 2026-12-24T07:50Z Looked at by the coordinator while its last jobs run: merges onto the eighth build without a conflict; the macOS job's red is the check repaired in that build. It is first in the ninth.
- 2026-12-24T07:50Z Broken on purpose, one piece at a time (gh-51538549233, arm64); as it is, all green
  - our launcher leaves the older name in the app's environment: launch-token.start-only fails, and nothing else
  - the client drops the older name: launch-token.log fails, and nothing else (17 starts with names that differ)
  - starts and calls give the new name alone: both tests of openFile that look at what an app is given fail
  - the branch merges with the tree as it is now without a conflict
  - waiting for the x86_64 and macOS 27 jobs, then the last commit goes up (4d4fe02bc: the toolkit check on x86_64, and the page)
- 2026-12-24T07:50Z checked: GTK 3 is in test/toolkits/activation.py: with the new name alone its window stays behind, with both names it comes to the front, on both processors
- 2026-12-24T07:50Z checked: What we start for a press gets the token under both names: from an app's own start, from the launcher, to open a file, and over the bus
- 2026-12-24T07:50Z checked: Our own apps take the older name out of their environment at their start, so that nothing they start inherits it; a check fails without it
- 2026-12-24T07:50Z checked: It is known whether Flatpak passes the older name into a sandbox, and written down
- 2026-12-24T07:51Z Read whole by the coordinator and accepted: the token's two names stand in one place, our own apps read the new one alone, and what a process was left is never handed on. The three deliberate breaks each fail their check (gh-51538549233). It lands with the ninth build, after its last commit (the measurements) is pushed.
- 2026-12-24T08:15Z Ready to read: kit/t1296-gtk3-token at 4d4fe02bc (pushed)
  - the full run 51535123707 on 0dcf04490 has ended: every Linux job is green, on arm64 and x86_64
  - both macOS jobs fail at one step, os.mac.several, on the same line of the check itself (KeyError 'd1'). 7ecf14c7d rewrites that line; it is in the tree and not in my base
  - not run with this change: the rest of that one step on macOS. Every other macOS check ran and passed
  - 4d4fe02bc came after that run: the toolkit check's fetch script and a page, nothing the full run builds
  - it merges with the tree at 39eec92f5 without a conflict
- 2026-12-24T08:17Z Read whole and accepted at 4d4fe02bc, and merged into the ninth build. Run 51535123707: every Linux job green on both processors. Both macOS jobs stop at one check that main has repaired since, so the build's own run judges that step.
- 2026-12-24T08:49Z done

## Result

On main in be5fac32e: the press's token goes out under both of its names, so an app of GTK 3 opens in front; kit run 51544126181 (arm64 and macOS) and desktop run 51544130785 (both processors), read job by job.
