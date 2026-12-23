---
id: T762
title: An app can read its window's display scale
status: queued
owner: t258-painter
area: kit
created: 2026-12-23
updated: 2026-12-23T11:22Z
---

## Goal

An app cannot read its window's display scale today. Every app that shows pictures needs it: a thumbnail asked at scale 1 is soft on a sharp screen, and one always asked at 2 costs four times the memory.

A hook, useDisplayScale, gives the scale of the window a component is in and changes when the window moves to another display. Quick Look, Files' thumbnails and Preview use it with readPicture (T681).

## Done when

- [ ] useDisplayScale gives the window's scale, 1.5 included, and renders again when it changes
- [ ] The same in Rust, and on macOS
- [ ] A check on a window that changes scale; the docs and changes.md; a run read; landed
