---
id: T541
title: Apps kept with no window: release the closed window's host and tree
status: queued
owner: unassigned
area: kit
created: 2026-12-22
updated: 2026-12-22T16:27Z
---

## Goal

Found while fixing a check of T486 (an app may outlive its last window): when an app that stays running closes its last window, the renderer keeps that window's host and its last tree.

Measured in T486's step 1: 34.1 MB with the window open, 33.6 MB kept, so the close frees about 0.5 MB.

An app that is kept for hours with no window (Files, by design) should hold what it needs to open its next window fast, and not the whole tree of the last one. What is kept on purpose, and what is only not yet freed, is the first thing to find out.

## Done when

- [ ] What the renderer and the framework keep after the last window closes, by size, read with the memory tools we have
- [ ] What is released, and what the next window's opening time then costs, measured both ways
- [ ] The lifetime check's memory bound lowered to what is measured, with its argument
