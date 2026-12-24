---
id: T877
title: CI: a stalled image download no longer costs a run
status: done
owner: os-artifacts
area: os
created: 2026-12-23
updated: 2026-12-24T01:24Z
---

## Goal

A stalled download of a build's own image no longer costs a whole run.

Measured on 2026-12-23: in run 51336447614 on main, one test job waited 100 minutes for a 3.5 GB download that had stopped, until the job's own limit ended it. Another took 44 minutes for its download and was cut off a minute later. Every test that ran had passed.

In the last five finished runs a download took 54 s in the middle, and up to 8 minutes. Each run makes 10 to 30 of them, over one connection, with no limit and no second try.

What is wanted: one small tool of ours in place of the ready-made download step.
- It fetches in several parts at once, and goes on where a part stopped.
- It gives up on a silent connection after half a minute and tries again.
- It checks the file against the checksum GitHub gives for it.
- It says how long it took and how often it had to try again.

## Done when

- [x] A tool under os/tools with a self-test that needs no network: a stalled part, a cut part, a wrong checksum, a missing file
- [x] The base system's workflows use it for every image and disk they fetch, and a full run is green
- [x] The download times before and after are written here and in os/docs/ci.md
- [x] Kit is told, with what it would change in its own workflows

## Log

- 2026-12-23T14:58Z started
- 2026-12-23T15:02Z Read how the ready-made step fetches (its pinned source): it already gives up after 30 s with no data and tries five times, from the start each time.
  - Two waits it does not bound: a storage server that takes the request and never answers, and a connection that trickles (each byte restarts its 30 s).
  - So the 100 and 44 minutes fit a very slow connection better than a silent one: the new tool needs a floor on speed, not only a limit on silence.
  - Every artifact of ours is uploaded as a zip archive; none is kept as a single file. The step keeps no file modes (files 644, folders 755).
- 2026-12-23T15:04Z The tool is written, its self-test passes (19 cases, 3 s). Pushed to base/ci-get-artifact with a workflow of that branch only, which builds nothing and times the ready-made step against 1, 4, 8 and 16 connections on the newest green image.
- 2026-12-23T15:15Z Measured on the newest green image (run 51363753618, nothing built), seconds until the files are in place:
  - x86_64, 3,512 MB: ready-made 112 and 140; the tool over 1 connection 147, 4: 38 and 26, 8: 19 and 19, 16: 18 and 18.
  - aarch64, 3,658 MB: ready-made 53 and 82; over 1: 68, 4: 25 and 23, 8: 17 and 17, 16: 20 and 18.
  - 8 connections it is. No part was started again.
  - The floor stays at 2 MB/s for a connection: the slowest download that ended well made about 7 MB/s, the two that cost the run under 0.8.
  - Next: every fetch of an image or disk in the base workflows, then one full run.
- 2026-12-23T15:16Z All eight base workflows fetch their images and disks with the tool; the reports stay on the ready-made step, with ten minutes at most. The run's plan job runs the self-test.
  - One permission added: the last job of layers-series may read Actions.
  - Main merged, and the full run is pushed with the dev image's rehearsal, so that the job that took 44 minutes is in it.
- 2026-12-23T15:33Z Bottleneck seen tonight, for the weekly performance review: the owner's Mac had a load of 87 on ten cores at 15:32Z and its swap was nearly full.
  - Eight short jobs of all areas waited for the one short slot, one of them 11 minutes.
  - Downloads no longer take a slot. The desktop's short jobs move to hosted runners (T886).
- 2026-12-23T16:17Z OS coordinator: the full run 51366433931 is green, and the change is read whole and accepted. It lands as soon as its text is written.
  - Every image and disk that a test job fetches now comes over eight connections. One that stalls or trickles is left after 30 seconds and goes on from its last byte over a new one, and the file is checked before it is unpacked.
- 2026-12-23T16:18Z checked: A tool under os/tools with a self-test that needs no network: a stalled part, a cut part, a wrong checksum, a missing file
- 2026-12-23T16:18Z checked: The base system's workflows use it for every image and disk they fetch, and a full run is green
- 2026-12-23T16:18Z checked: The download times before and after are written here and in os/docs/ci.md
- 2026-12-23T16:18Z Before and after, from the full run 51366433931 against the two green runs of main before it, same jobs:
  - The x86_64 TEST image, median of 19 jobs: 146 and 127 s before, 21 s now; the longest 376 and 401 s before, 41 s now.
  - All images and disks of the 24 shared jobs, added up: 68 and 59 minutes before, 10 now.
  - No part was started again in 36 fetches, 101 GB: the way out of a slow connection is shown by the self-test only.
  - Not run on the branch: the fetch steps of lab, repro and layers-series.
  - The text is in os/docs/ci.md, committed on the branch and not pushed. The note for Kit is drafted.
- 2026-12-23T16:20Z OS coordinator: on main as 7519854a0. The reproducibility check's own workflow is left out: a change to it starts a check that cannot finish. It changes with T264.
  - The note for Kit is sent. The first run on main that uses it decides whether this task is done.
- 2026-12-24T01:24Z checked: Kit is told, with what it would change in its own workflows
- 2026-12-24T01:24Z done
