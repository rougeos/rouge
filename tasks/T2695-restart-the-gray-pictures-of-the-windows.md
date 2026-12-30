---
id: T2695
title: Restart: the gray pictures of the windows, deleted at once and seen by no app
status: in-progress
owner: kit-coordinator
area: kit
created: 2026-12-30
updated: 2026-12-30T06:13Z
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
- 2026-12-30T04:22Z Measured on a hosted arm64 runner (software drawing, gh-52677358377), windows of 2976x1956 kept at 1488x978:
  - 1 window: drawn and asked 9-12 ms, waited and copied 0.2-2 ms, packed 3 ms (PNG), 31 KB.
  - 20 windows: drawn and asked 183-214 ms, waited and copied 37-43 ms, packed 64 ms, 0.6 MB, written 1 ms (no sync).
  - Test windows are flat color, so packed size is a floor. A real card is still to be measured: control command kept_cost.
- 2026-12-30T04:30Z Head of kit/t2695-kept-pictures pushed; gh-52675892281 green on pixman and gles, deletion rules seen red (one mutant did not compile). Full desktop workflow not run yet. Handoff note in build/handoff-kit/.
- 2026-12-30T04:30Z The coordinator takes the recommendation for who can read the kept pictures, and has asked the base for its part.
  - The compositor encrypts them. The key is kept by the account service, only for the session's compositor, and is deleted as it is read at the next sign-in.
  - Until that is there, builds for people take no pictures.
- 2026-12-30T04:32Z Agreed with the base; its half is T2724 and waits behind the M1 path.
  - The key is deleted on the disk before it is answered, and one that nobody took is gone after the first sign-in or the next start.
  - The pictures are encrypted so that no other program can put its own in their place.
- 2026-12-30T06:13Z The mark for hidden windows (T2694) that this needs is ready. The next half waits behind the M1 laptop's list, as the base's part of it does (T2724).
