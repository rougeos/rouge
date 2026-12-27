---
id: T1881
title: Compositor: a very slow finger scroll is not partly lost in wxWidgets apps
status: queued
owner: kit-coordinator
area: kit
created: 2026-12-27
updated: 2026-12-27T00:54Z
---

## Goal

Found while T1844 was tried: in the widgets that wxWidgets draws itself, a very slow scroll with two fingers is partly lost. These widgets take whole steps only, and what is less than a step is dropped each time.

An idea to try first: where the compositor sends the finger's movement, it sends whole steps too and carries the rest over to the next movement.

Small, and after the pieces that people wait for.

## Done when

- [ ] The cause is read in the code and shown with a recorded slow scroll
- [ ] A slow scroll over a list in a wxWidgets app moves it by as much as the fingers moved, and other apps scroll as before
