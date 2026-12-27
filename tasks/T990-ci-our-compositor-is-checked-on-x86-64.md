---
id: T990
title: CI: our compositor is checked on x86_64 too
status: done
owner: ci-hosted-jobs
area: kit
created: 2026-12-23
updated: 2026-12-24T03:29Z
---

## Goal

Our compositor's checks run on arm64 only. The lab machine, and most computers this system is for, are x86_64: there the compositor is compiled for the image and never checked by us.

Found on 2026-12-23 by the agent of T858: a part of the framework's checks that needs our compositor says UNJUDGED on x86_64, and the desktop workflow has no x86_64 job.

## Done when

- [x] The desktop workflow's four parts run on x86_64 after each landing on main (not on every branch push), and by hand on a branch; their time and what they cost in runners measured
- [x] The framework's parts that need our compositor are judged on x86_64 in the runs of main, or it is written why not
- [x] A red x86_64 part is seen: it is in what `ci status` prints, and the coordinator's landing steps name it

## Log

- 2026-12-23T19:22Z started
- 2026-12-23T19:22Z Plan: the same four parts as a second job of desktop.yml on x86_64 runners, with the same steps (a YAML anchor, as kit.yml has). First on kit/t990-desktop-x86_64, started by hand with a tick box, to measure each part; the workflow goes to main only after the coordinators have heard of it.
- 2026-12-23T19:23Z Started: the desktop workflow by hand on kit/t990-desktop-x86_64 (9213829c7), its four parts on arm64 and on x86_64 in one run, 51417908541. And a hosted x86_64 job, gh-51418068816, that builds our compositor and runs the 25 parts of the framework's checks that need it; on x86_64 they are skipped as UNJUDGED today.
- 2026-12-23T19:38Z Measured, nothing red. The desktop workflow's four parts on both architectures on one commit (run 51417908541): 677 to 683 s a job on x86_64, 608 to 699 s on arm64, the same 142 steps and 4,107 PASS. It costs four runners for 11 and a half minutes a run.
  - The framework's 25 parts that need our compositor pass on x86_64 (gh-51418068816): 555 PASS, none unjudged, 589 s.
  - Written on kit/t990-desktop-x86_64, 22110c451: the x86_64 jobs in both workflows, 'ci status' that shows the desktop run by architecture, 'ci desktop' that starts it.
  - Found: of 40 commits on main today that touch the compositor 34 say [skip ci], and the workflow ran there twice. So the rule in agents/ci.md names a step after such a landing.
  - Both coordinators have the figures; the workflow files wait for their word. A full kit run with x86_64 is started to prove the kit.yml part.
- 2026-12-23T19:39Z The kit coordinator says yes to 22110c451, once the full run 51421014369 is green and the OS coordinator has read both workflow files. No fifth part for the desktop check; the step after a landing goes into the coordinator's landing steps.
  - Asked for in addition: the document says which parts make the second x86_64 shard longer. By the hosted job they take 560 s together: lifetime 126, compositor-gone 76, content-size 66, material 47, overlay-surfaces 32, the other twenty 213. It is written when the full run has given the shard's real time.
- 2026-12-23T20:39Z The full run 51421014369, one job still going (behaviour-2 on x86_64, the one that matters here): every arm64 job and macOS passed; compositor (x86_64) built in 1 min 30 s. unit-pictures (x86_64) is red with five lines of the installed apps' check, all known and repaired in T937, which this branch does not hold yet.
- 2026-12-23T20:41Z The full run 51421014369 passed and proves the change: behaviour-2 on x86_64 ran all 25 parts under our compositor, 998 PASS, the same four lines unjudged as on arm64. Its one red line, launches.copies.living-file, is t486's; unit-pictures' five are T937's, repaired on main.
  - The shard took 24m48s and not 15; kit/docs/ci.md says which parts do that.
  - The kit coordinator lands it when the OS coordinator has read the two workflow files; main is merged into the branch then.
- 2026-12-23T20:41Z checked: The desktop workflow's four parts run on x86_64 after each landing on main (not on every branch push), and by hand on a branch; their time and what they cost in runners measured
- 2026-12-23T20:41Z checked: The framework's parts that need our compositor are judged on x86_64 in the runs of main, or it is written why not
- 2026-12-23T20:41Z unchecked: The desktop workflow's four parts run on x86_64 after each landing on main (not on every branch push), and by hand on a branch; their time and what they cost in runners measured
- 2026-12-23T20:41Z unchecked: The framework's parts that need our compositor are judged on x86_64 in the runs of main, or it is written why not
- 2026-12-23T21:02Z launches.copies.living-file is settled by t486-app-lifetime: a broken line in our own trace, on unchanged code (repair on kit/t661-whole-lines). Not of our compositor.
- 2026-12-23T22:21Z The OS coordinator is asked again in one message, which replaces #7921: 9e563d9ce.
- 2026-12-23T23:28Z The OS coordinator has read the workflow files and said yes. Joined on today's main as kit/ci-three, e7891e37b, for the kit coordinator to land.
- 2026-12-24T01:08Z Waits for the sixth tree (kit/ci-three, e7891e37b, is in it): its first run on `main` is read for this task then. Not on `main` at 01:08Z.
- 2026-12-24T02:10Z Still waits for the sixth tree. Its third run, 51486420154, began at 01:53Z on the head that is to land.
- 2026-12-24T02:26Z The desktop's x86_64 parts are on main in 262c41f82. The items are ticked when main's first run has them.
- 2026-12-24T02:55Z Main's first run of the desktop workflow with x86_64 is green on both architectures (51491335189, at b6fe0bf4e): the four parts pass 1665, 1249, 883 and 1083 checks on each.
  - A job took 691 to 756 s on x86_64 and 710 to 783 s on arm64, all begun within 5 s. The x86_64 half costs four runners for about 12 minutes, 48 runner-minutes a landing.
  - `ci status main` prints the x86_64 parts, and agents/ci.md names the step after a landing (`ci desktop main`).
  - The second item waits for `behaviour-2 (x86_64)` of main's kit run 51491335384.
- 2026-12-24T02:55Z checked: The desktop workflow's four parts run on x86_64 after each landing on main (not on every branch push), and by hand on a branch; their time and what they cost in runners measured
- 2026-12-24T02:55Z checked: A red x86_64 part is seen: it is in what `ci status` prints, and the coordinator's landing steps name it
- 2026-12-24T03:07Z Main's kit run 51491335384 judged the framework's parts under our compositor on x86_64: all four shards are green there, 3481 passes. The four lines not judged are `launches.*`, for a right the runner's kernel refuses, the same as on arm64; none is for want of the compositor.
  - `behaviour-2 (x86_64)` took 28m43s. With the five even shards of T1127 that time is shared out.
- 2026-12-24T03:07Z checked: The framework's parts that need our compositor are judged on x86_64 in the runs of main, or it is written why not
- 2026-12-24T03:29Z done

## Result

Our compositor is checked on x86_64 too: on main after each landing (51491335189, green), by hand on a branch, and in the framework's parts that need it. A red part is seen in ci status.
