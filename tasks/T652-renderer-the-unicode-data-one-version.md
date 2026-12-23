---
id: T652
title: Renderer: the Unicode data one version behind, so new emoji draw as boxes
status: queued
owner: unassigned
area: kit
created: 2026-12-23
updated: 2026-12-23T06:37Z
---

## Goal

Found in the emoji round (T131), 2026-12-23: characters added in Emoji 18.0 draw as empty boxes even when the font has them, because the renderer's Unicode data is one version behind.

It goes with the next move of the renderer's pin (T385), unless a patch of its own is smaller.

## Done when

- [ ] A single character new in Emoji 18.0 draws from a font that has it, in a check that fails before the change
