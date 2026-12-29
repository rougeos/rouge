---
id: T2488
title: Checks: two steps of the unit job need the prepared image, and are red without one
status: done
owner: t061-frost
area: kit
created: 2026-12-28
updated: 2026-12-29T00:03Z
---

## Goal

The first run after the checks' own machine changes has no prepared image for it, and installs everything into the running container.

Two steps of the unit job (`state-room.sh`, `kept-app.sh`) start a second container from the image alone. Without a prepared one it has no Node and no systemd, and both are red. The run builds the image itself, so the next one is green.

Seen on x86_64 on 2026-12-28 (run 52393886715), after the set-up had changed.

`box.sh` says that a missing image "costs a minute, never a failed job". One way: where the image has no Node, the two take a copy of the running container in its place.

## Done when

- [x] Both steps pass in a run that finds no prepared image, seen on a branch with a changed set-up

## Log

- 2026-12-28T22:32Z assigned: t061-frost
- 2026-12-28T22:34Z started
- 2026-12-28T22:36Z Both steps, and disks-mounts.sh which had it already, ask one new script (kit/tests/ci/box-image.sh) for their image. Where the box has no prepared one it is a copy of the box, made once a job, so both steps are judged in that run too. On kit/t2488-image, 48902a8d93.
  - The trial is on kit/t2488-trial, never to be merged: there kit-job.yml runs the steps beside the box, with a set-up that no prepared image has.
- 2026-12-28T22:41Z The compositor's check refuses a name after --only that no step has, with the nearest names, before it starts anything. Until now such a run left the step out, and one with no other name ran nothing and said PASS.
  - A line of its own tests holds that, seen red three times of three with the old code (plain Python, on the Mac). The check has no other list of names.
  - The kit's part runner had no such hole; a line in shards_test.py now holds it to that.
- 2026-12-28T22:43Z The coordinator asked for two more things on this branch, both in 20d07718a1.
  - frame-cost.py, scanout-check.py and early-check.py refuse an unknown --only as well, with the function of headless-check.py that all three load already.
  - A run of the compositor's check in which no check was made ends with FAIL and exit 1, whatever the reason.
- 2026-12-28T22:44Z Both refusals seen on a hosted runner: green, and the part runner's line red with its refusal taken out, as it went on to build (gh-52401375967).
- 2026-12-28T22:47Z checked: Both steps pass in a run that finds no prepared image, seen on a branch with a changed set-up
- 2026-12-28T22:47Z Seen with a set-up that no prepared image has, on both processor types (the trial branch, never to be merged).
  - With the old image line both steps end with exit 127. With the copy of the box: state-room 34 PASS, kept-app 21, disks-mounts 10, none red, the same counts as with a prepared image. arm64: gh-52400491670; x86_64: gh-52400500920.
  - The copy takes 18 to 20 s, once a job.
  - Beside it: on arm64 state-room took 418 s of the 480 s its step may take, where a prepared run took 103 s. The check itself took 84 s and the copy 18 s; the rest can only be the packages it installs first, whose download has no limit of its own.
- 2026-12-28T22:48Z state-room.sh installs its tools within limits now, as the coordinator asked: the options of setup-fedora.sh, 150 s an attempt and two at most, so that the check has its time within the step's 480 s. Its log says how long it took. e7a89619c5; tried in gh-52402336495 (arm64) and gh-52402343802 (x86_64), with an attempt that is stopped too.
- 2026-12-28T22:56Z Everything asked is on kit/t2488-image, head e7a89619c5, and handed in.
  - The bounded install: 9 s on arm64 (gh-52402336495) and 10 s on x86_64 (gh-52402343802), 34 PASS each; with a first attempt that is stopped the second one does it, and with both stopped the step ends red and says why.
  - The guard: on a real compositor a run whose one step makes no check ends with FAIL and exit 1, and a part of 46 steps is green with the new line in it (gh-52401584053, arm64).
- 2026-12-28T23:00Z Joined to the desktop's sixty-seventh (87720ddd09).
  - Left for the sixty-eighth, by the coordinator's word: disks-mounts.sh gets the same limits for its install (dosfstools).
- 2026-12-28T23:07Z For the 68th: the step of the disks installs its tool within limits too, as the coordinator asked.
  - Both steps now share one script, kit/tests/ci/install-tools.sh: 150 s an attempt for small state, 80 s for the disks, one more attempt, and the seconds said in the log.
  - Tried with no prepared image on arm64 (gh-52404619542) and x86_64 (gh-52404629379): disks 10 checks, small state 34; the installs took 6 to 11 s.
  - A first attempt that is stopped: the second one installs and the step is green. Both stopped: both steps are red and name what could not be installed.
- 2026-12-28T23:09Z In the 67th's joint tree (kit/joint-67), whose whole runs are going; closed once it is on main.
- 2026-12-29T00:03Z done

## Result

On main with the sixty-seventh build (d3b0f05777). Both steps run without a prepared image, and a run that judged nothing is no pass.
