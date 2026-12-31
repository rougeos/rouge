---
id: T2800
title: Checks — Account for GTK drag and app launches missed in five runs
status: done
owner: kit-coordinator
area: kit
created: 2026-12-30
updated: 2026-12-31T03:47Z
parent: T2600
---

## Goal

The summary of Kit run 52785374414 on main reported six checks on each processor with no verdict in five consecutive runs. T2668 already covers the external disk case. Track the other five here.

Files relies on drag-out.gtk. The job skipped it because GTK was unavailable. T1627 recorded a working GTK 4 trial on arm64.

The hosted machine also skipped launches.private-tmp.real, launches.serving.chroot, launches.serving.chroot-sandbox and launches.serving.own-namespace. Check what the existing image and framework runs already cover before scheduling anything new.

## Done when

- [x] For each check on both architectures, link a current run that exercises it or identify what prevents a verdict and who owns the remaining work.
- [x] Show where the next change to Files drag or app launching will exercise each case. Keep missing coverage visible in the workflow report.

## Log

- 2026-12-30T18:54Z assigned: kit-coordinator
- 2026-12-30T21:56Z started
- 2026-12-30T22:25Z All five checks ran and passed on arm64 and x86_64 in hosted trials.
  - drag-out.gtk, box as it is, with the toolkits fetched: gh-52850172903 (arm64), gh-52850200461 (x86_64).
  - launches.private-tmp.real and launches.serving.chroot, .chroot-sandbox, .own-namespace, in a box that lets a process make a user namespace (a temporary change on kit/t2795-steady-checks): gh-52850123916 (arm64), gh-52850156080 (x86_64).
  - Kit runs themselves still leave all five unjudged; the job 'judged' names them. On the image, integrity G10 covers a sandboxed caller only (x86_64).
- 2026-12-30T22:46Z checked: For each check on both architectures, link a current run that exercises it or identify what prevents a verdict and who owns the remaining work.
- 2026-12-30T22:46Z The next change to Files' drag or to app launching runs the kit parts drag-out and launches, which as they stand leave all five unjudged; the job 'judged' keeps naming them, so no change to the report. Making those parts judge them is a proposal to the coordinator: GTK for part drag-out, and a behaviour box that allows a user namespace for part launches.
- 2026-12-30T22:47Z All five checks passed on both processors in trial jobs that had what they need: GTK for the drag, and a test box in which a process may make a namespace of its own. The ordinary runs still leave them undecided.
  - Decided by the coordinator: both are made part of the ordinary run, the box for the launch checks alone and with no more freedom than they need.
- 2026-12-30T22:49Z The coordinator asked for the five to be judged in every kit run: on kit/t2800-judged, from joint-82. Written: a second box for the four launch checks, GTK for drag-out. Now taking the box's flags out one by one on hosted runners.
- 2026-12-30T23:08Z Flags found: of the box's settings only Docker's seccomp filter has to go for the four launch checks (tried one by one, both processors, run 52858152566). Now a run of behaviour shards 3 and 5 alone, on both processors.
- 2026-12-30T23:38Z First limited run (52859218762): the four launch checks passed in their own box on both processors, about 10 s added. drag-out was red: a GTK typelib was missing from the small fetch, and the shard check named drag-out.gtk as not decided. Fixed, run again (52863569374).
- 2026-12-31T00:09Z Run 52863569374 on both processors: drag-out.gtk and the four launch checks all passed. Added: GTK's fetch 14 s (6.8 MB, not cached), the second box about 10 s. Now one launch check red with its rule taken out.
- 2026-12-31T00:36Z The fault (a caller's /.flatpak-info not seen) turned launches.serving.chroot-sandbox red in the second box on both processors, the other checks there passing (run 52867959285). Temporary edits are out of kit/t2800-judged; ready for review.
- 2026-12-31T00:36Z checked: Show where the next change to Files drag or app launching will exercise each case. Keep missing coverage visible in the workflow report.
- 2026-12-31T00:42Z The five checks that no run could decide are decided in every run on GitHub now, joined into the 83rd build: four launch checks in a box of their own (10 to 12 s), and a GTK window for the drag check (9 to 14 s). One left without a result turns the run red.
- 2026-12-31T03:47Z done

## Result

On main with the 83rd build of the desktop (6d5310e686): each check says which run decides it, and both decided on both processors in this build.
