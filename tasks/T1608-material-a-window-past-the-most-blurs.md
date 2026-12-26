---
id: T1608
title: Material: a window past the most blurs shows the desktop through it
status: queued
owner: kit-coordinator
area: kit
created: 2026-12-26
updated: 2026-12-26T10:47Z
parent: T828
---

## Goal

At most 32 materials are blurred in one picture. A window of ours past that shows the desktop sharp through its see-through color, on both renderers. Seen in T828's trial.

The bar over other makers' apps has the cure already: an opaque color in a picture without its blur. A window's own color has none to fall back on, because the app tells only one.

Either the app tells a second, opaque color, or the compositor makes one. The colors are being picked again in T1604, so this waits for them.

## Done when

- [ ] It is decided where the opaque color comes from, after T1604
- [ ] A window past the cap is drawn opaque, in the tone of a window without a blur, on both renderers
- [ ] A check with more windows than the cap, seen to fail without the repair
