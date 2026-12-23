---
id: T877
title: CI: a stalled image download no longer costs a run
status: in-progress
owner: os-artifacts
area: os
created: 2026-12-23
updated: 2026-12-23T15:04Z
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

- [ ] A tool under os/tools with a self-test that needs no network: a stalled part, a cut part, a wrong checksum, a missing file
- [ ] The base system's workflows use it for every image and disk they fetch, and a full run is green
- [ ] The download times before and after are written here and in os/docs/ci.md
- [ ] Kit is told, with what it would change in its own workflows

## Log

- 2026-12-23T14:58Z started
- 2026-12-23T15:02Z Read how the ready-made step fetches (its pinned source): it already gives up after 30 s with no data and tries five times, from the start each time.
  - Two waits it does not bound: a storage server that takes the request and never answers, and a connection that trickles (each byte restarts its 30 s).
  - So the 100 and 44 minutes fit a very slow connection better than a silent one: the new tool needs a floor on speed, not only a limit on silence.
  - Every artifact of ours is uploaded as a zip archive; none is kept as a single file. The step keeps no file modes (files 644, folders 755).
- 2026-12-23T15:04Z The tool is written, its self-test passes (19 cases, 3 s). Pushed to base/ci-get-artifact with a workflow of that branch only, which builds nothing and times the ready-made step against 1, 4, 8 and 16 connections on the newest green image.
