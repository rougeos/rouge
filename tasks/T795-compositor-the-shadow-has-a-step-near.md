---
id: T795
title: Compositor: the shadow has a step near each corner at scales between 1 and 2, without a graphics card
status: queued
owner: t530-blur
area: kit
created: 2026-12-23
updated: 2026-12-23T12:16Z
---

## Goal

On the painter without a graphics card, at 1.25, 1.5 and 1.75, a window's shadow has a visible step near each corner: 8 to 10 levels of 255 where its corner piece meets its edge piece. Seen on our own app's window at 1.5, as darker patches at the corners. Found while the corners were made round there (T563); it was there before.

## Done when

- [ ] At 1.25, 1.5 and 1.75 the shadow has no step a person can see where its pieces meet, on both painters; a check reads it and fails on the build of before
- [ ] Nothing changes at 1 and 2, and a frame costs no more
