---
id: T684
title: Gradients: a full-screen one with several stops costs too much
status: queued
owner: coordinator
area: kit
created: 2026-12-23
updated: 2026-12-23T07:56Z
---

## Goal

A gradient over a whole screen costs 6 to 7 ms of a frame's 16.7 on the development Mac's graphics chip.

Found in the lock screen's gold (T310, 2026-12-23): the dark veil over the scene, a gradient with a middle stop, cost more than the scene itself. By the agent's reading, each part between two stops is drawn as a quad over the whole box, so every pixel is worked on several times.

Any app or wallpaper with a large gradient pays it, and an older laptop pays more.

## Done when

- [ ] Measured on its own: one full-screen gradient with two, three and four stops, on the GPU painter, before and after
- [ ] Each pixel is worked on once, or the reason it cannot be is written down; the pictures do not change
