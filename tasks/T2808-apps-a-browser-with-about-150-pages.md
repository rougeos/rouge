---
id: T2808
title: Apps: a browser with about 150 pages reaches our limit of processes
status: queued
owner: os-coordinator
area: os
created: 2026-12-30
updated: 2026-12-30T20:21Z
parent: T2780
---

## Goal

A browser with many pages open does not stop at our own limit.

Measured on the test PC on 2026-12-30: with about 146 pages open, each in a process of its own, a browser reached the 4,096 processes and threads an app may have. Every page opened after that failed at once, with memory and swap still free. The figure was chosen and not measured, as its file says.

With compressed memory only, another end came first: at 144 open the system's memory watcher ended all of the browser's pages together, not one of them.

## Done when

- [ ] The limit for an app is measured and raised, and a fork bomb in an app still stops at it while the session can start programs
- [ ] It holds on a computer with 8 GB of memory and on one with 4 GB
- [ ] It is decided what the memory watcher ends first when a browser fills the memory: one page, or all of them
