---
id: T2179
title: Files — Keep an ejected volume closed when its neighbor stays busy
status: in-progress
owner: apps-disk-queue
area: apps
created: 2026-12-27
updated: 2026-12-27T19:48Z
parent: T2031
---

## Goal

The new T2034 examples include a two-volume drive that ejects only partly, and a successful eject where power stays on. Check what Files should still show and which folders can accept requests, using the examples at d37dda6d6.

Compare the current T2032 sample with the behavior in a private, nonvisual trial based on T2033. Describe the smallest public information Files needs from Kit in T2035. Kit owns the system reader. Do not add one to Files or change the owner’s preview.

## Done when

- [ ] Trace the closing of one volume before the other returns busy. Keep the closed volume unavailable, retire old selections and reject late answers. Show how Files gets a current opening for the remaining volume.
- [ ] Contrast a completed eject with power still on, a busy or failed eject, and a disconnect. Check the surviving drive in the matching-name examples and report any mismatch without proposing a new design.

## Log

- 2026-12-27T19:48Z started
