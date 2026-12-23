---
id: T679
title: Style: a dark ring color with no width is dropped silently
status: queued
owner: coordinator
area: kit
created: 2026-12-23
updated: 2026-12-23T07:29Z
---

## Goal

Found by the window edge's agent (T622), 2026-12-23: a dark: ring color with no dark: ring width beside it is dropped without a word (kit/packages/style/src/resolve.mjs).

A class that does nothing must be an error, as every other class the library does not know.

## Done when

- [ ] A dark: ring color alone takes the width of the light ring, or is refused with a message that says why; a test for each
