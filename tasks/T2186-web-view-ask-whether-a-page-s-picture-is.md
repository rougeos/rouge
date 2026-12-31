---
id: T2186
title: Web view: ask whether a page's picture is finished before it is drawn
status: queued
owner: kit-coordinator
area: kit
created: 2026-12-27
updated: 2026-12-27T20:09Z
parent: T2054
---

## Goal

A web page's picture is taken as finished because the engine says so. Where a graphics card is still drawing it, our own drawing may have to wait for it.

Ask the buffer itself, with a limit, and decide what is shown past the limit. It belongs with explicit sync, which asks the same question for the windows of other apps.

## Done when

- [ ] A picture that the card is still drawing never holds up the window's own drawing, with a check
- [ ] What it costs a page in motion is measured
