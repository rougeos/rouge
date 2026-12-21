---
id: T319
title: CI: a heavy element is compiled once across runs of main
status: queued
owner: coordinator
area: os
created: 2026-12-21
updated: 2026-12-21T10:07Z
---

## Goal

A heavy element is compiled once.

From the weekly review (T259), measured on 2026-12-19: the aarch64 kernel was compiled in four runs of main in a row (87 to 122 minutes each), Node twice and the desktop's module twice, because each run started before the one ahead had saved its cache entry. 27 of 59 runs of main that week took over 70 minutes (median 57).

Two forms: a run of main that finds a heavy entry missing waits, with a limit, for a run already building it; or, at no cost in code, a merge that brings a cold heavy element is pushed alone and nothing else is merged until its entry is saved. The second is the coordinator's rule from today.

## Done when

- [ ] A run of main does not compile the kernel, Node or the desktop's module while another run of main is already compiling the same entry; shown on a real case, with the wait bounded
