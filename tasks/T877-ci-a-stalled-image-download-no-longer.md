---
id: T877
title: CI: a stalled image download no longer costs a run
status: queued
owner: os-artifacts
area: os
created: 2026-12-23
updated: 2026-12-23T14:58Z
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
