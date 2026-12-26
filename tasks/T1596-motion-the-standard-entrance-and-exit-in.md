---
id: T1596
title: Motion: the standard entrance and exit in the library, with and without a blur
status: queued
owner: kit-coordinator
area: kit
created: 2026-12-26
updated: 2026-12-26T08:32Z
---

## Goal

What appears and leaves on the desktop moves in one standard way. Whether it also blurs as it fades is put together by hand today, so an app cannot simply take it.

The owner, 2026-12-26, approving T203's design: "let's actually expand the standard animation library to have entrance/exit standard animations with and without blur so that other apps can benefit."

The movement is settled (T291, D229) and does not change. The blur's size is the one of `blur-fade`: an eighth of the smaller side, 2 to 12 pt.

T203 lands on today's classes and takes the names when they are there.

## Done when

- [ ] The standard entrance and exit each have a name in the library, without a blur and with one, for TSX and for Rust, on the settled values (0.25 s in, 0.2 s out, 4% of its size)
- [ ] Every part of the library and the desktop that appears or leaves takes one of the two by its name, not by classes put together by hand; a check says so
- [ ] Reduced motion: neither moves nor blurs, both fade
- [ ] The canvas shows the two side by side on a small, a middle and a large panel, on plain ground and on the blurred material
- [ ] kit/docs/motion.md says when to take which; an entry in kit/docs/changes.md; the apps coordinator is told
