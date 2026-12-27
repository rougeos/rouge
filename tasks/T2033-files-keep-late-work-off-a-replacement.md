---
id: T2033
title: Files — Keep late work off a replacement disk
status: in-progress
owner: apps-disk-lifetime
area: apps
created: 2026-12-27
updated: 2026-12-27T11:43Z
parent: T2031
---

## Goal

Check how Files distinguishes a mounted volume from a different one that takes its place. Trace the current cache, window, preview and transfer state. Try the smallest independent model on generated data before wiring any controls.

Include a reused label and mount location, separate volumes of one device, interrupted work and an old reply after reconnect. Keep this independent of the choice of when to mount.

## Done when

- [ ] Identify places that currently assume Home and show how the wrong listing or action could reach a replacement. Test a private alternative on generated data, including two windows and a late transfer reply.
- [ ] Distinguish safe eject, loss, busy and partial failure. Keep the original on interruption and require a fresh choice before sending work to another attachment. Report the replay and limits.

## Log

- 2026-12-27T11:42Z started: Tracing window state, cache, previews and transfers before replaying disk changes with generated data.
- 2026-12-27T11:43Z Files opens one Home cache. History, saved windows, chooser replies and both transfer endpoints use relative paths.
  - A disk clone can share the lasting identities the chooser and transfer queue check. FAT and exFAT cannot supply them (Kit fs README).
  - The trial will separate each attachment, volume and period of access while keeping Home and a single queue available.
