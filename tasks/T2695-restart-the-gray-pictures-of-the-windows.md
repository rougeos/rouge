---
id: T2695
title: Restart: the gray pictures of the windows, deleted at once and seen by no app
status: in-progress
owner: kit-coordinator
area: kit
created: 2026-12-30
updated: 2026-12-30T03:38Z
parent: T426
---

## Goal

After a restart each window comes back behind a gray picture of how it looked. This builds the pictures: step 6 of kit/docs/proposals/restoring-apps.md. Their look comes from a round with the owner.

The owner, 2026-12-30: "I think it's fine as long as we are very strict about deleting these images as soon as they're not needed anymore, and never letting any other app see them."

## Done when

- [ ] Measured first: the copy of twenty windows out of the graphics card fits into the second that the end has
- [ ] Pictures are taken only at a shutdown or restart, never of browsers, password managers, hidden windows or the desktop's own
- [ ] Each picture is deleted from the disk as it is read at the next sign-in, and from memory as its window is there; one that is not needed any more, or that could not be read, is deleted too; each case has a check seen red
- [ ] No other program can read a picture, one of the person's own outside a sandbox included; how is written down and checked
- [ ] Its look is settled with the owner in the canvas

## Log

- 2026-12-30T02:56Z started
- 2026-12-30T03:00Z Read done. Plan for C: src/restart_pictures.rs (rules, pack, storage trait, a thread for the disk, capture), no storage in a product, so nothing is taken there; a control command (test images) measures on real windows.
- 2026-12-30T03:38Z Built on kit/t2695-kept-pictures: compositor compiles on a hosted runner (os/tools/hosted; the kit job's container lacks libudev). Tests, headless step and the cost measure running there.
