---
id: T2874
title: Compositor: once, a window's outer columns were wrong under its title at the 1.75 scale
status: in-progress
owner: kit-coordinator
area: kit
created: 2026-12-31
updated: 2026-12-31T06:02Z
---

## Goal

A window's bar is whole from its first column to its last in every frame shown, at every scale.

In the whole desktop run 52911558414, on arm64 with the graphics renderer, the first and last pixel columns of a window's bar had another color than the rest, in the one row above its content. The same check had passed in every run whose log we keep, several hundred times, and nothing the compositor is built from had changed since the last of them.

The check waits only for the title's line and then judges that same picture, so it may have looked at a frame that was still on its way.

## Done when

- [ ] The cause is known: a frame shown before it was finished, or the check looking too early
- [ ] It is repaired where it is, and many rounds on both processors show it gone

## Log

- 2026-12-31T06:02Z Looking for it with many rounds that print the pixels and look again a moment later: gh-52912720955 (arm64), gh-52912742402 (x86_64).
