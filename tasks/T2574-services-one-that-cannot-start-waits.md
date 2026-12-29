---
id: T2574
title: Services: one that cannot start waits before the next try
status: in-progress
owner: os-coordinator
area: os
created: 2026-12-29
updated: 2026-12-29T10:32Z
---

## Goal

A service of ours that cannot start does not keep the processor busy, and is there again as soon as it can.

Our services start when they are first needed. If a start fails each time, for instance because the disk area that they need is not there, the next try should come after a short wait.

They also must not stay off until the computer starts again. That is what the usual limit would do, and why we do not use it.

The trials and the choice between the ways are with the coordinator.

## Done when

- [ ] A service whose start fails each time costs next to nothing, measured on an image; and it comes back by itself when its reason has gone
- [ ] One form for all our services with a socket, in os/docs/service.md, and a check that each has it

## Log

- 2026-12-29T10:32Z started
- 2026-12-29T10:32Z Trials in a throwaway systemd of the image's version begin.
