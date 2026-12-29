---
id: T2574
title: Services: one that cannot start waits before the next try
status: in-progress
owner: os-coordinator
area: os
created: 2026-12-29
updated: 2026-12-29T12:01Z
---

## Goal

A service of ours that cannot start does not keep the processor busy, and is there again as soon as it can.

Our services start when they are first needed. If a start fails each time, for instance because the disk area that they need is not there, the next try should come after a short wait.

They also must not stay off until the computer starts again. That is what the usual limit would do, and why we do not use it.

The trials and the choice between the ways are with the coordinator.

## Done when

- [ ] A service whose start fails each time costs next to nothing, measured on an image; and it comes back by itself when its reason has gone
- [x] One form for all our services with a socket, in os/docs/service.md, and a check that each has it

## Log

- 2026-12-29T10:32Z started
- 2026-12-29T10:32Z Trials in a throwaway systemd of the image's version begin.
- 2026-12-29T11:59Z Six ways tried in a throwaway systemd of the image's version; one form chosen and measured, and applied to our services with a socket. Committed locally for the coordinator to read.
- 2026-12-29T11:59Z Source checks and the unit checker's own test pass, the new rows seen red without the change. Not yet run: an image, and the guest tests.
- 2026-12-29T12:01Z checked: One form for all our services with a socket, in os/docs/service.md, and a check that each has it
- 2026-12-29T12:01Z Read, and right. All our services with a socket have one form, and a check holds them to it. It goes with image 27.
  - A start that fails now costs one try for each caller: about 1 second of processor time a minute, where a service that cannot start took a whole core. The service is back at the next call once the reason has gone.
  - Measured in a container so far; the same on an image is still to do.
