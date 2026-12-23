---
id: T606
title: Compositor and bar: a panel's camera housing and the kernel's capture indicator
status: queued
owner: coordinator
area: kit
created: 2026-12-23
updated: 2026-12-23T03:23Z
---

## Goal

The Mac coordinator's handoff, 2026-12-23 (its task T598): the kernel of the Apple Silicon variant reports, through standard Linux interfaces, two things the desktop must take into account, and a third is coming.

1. A built-in panel with a camera housing has a connector property that says whether the full panel is exposed (the housing cutting into the top edge) or only the area below it. The compositor chooses; the menu bar and the rounded desktop are laid out for the choice.

2. Built-in cameras and microphones say whether the kernel itself draws the capture indicator on the built-in panel. Where it does, the desktop draws no second indicator on that panel, and still draws its own on other displays.

3. A wide-gamut mode of the built-in panel, with the next kernel update (the desktop's color work: T529, T531).

Nothing here is specific to one maker in the compositor: it reads the standard properties, and a machine without them behaves as today.

Not started: placed after the menu bar's first version on the laptop. How the bar sits with a camera housing (beside it, or below it) is a design question for the owner, as a design round.

## Done when

- [ ] The short design, read by the coordinator: what the compositor reads, what it chooses by default, and what the bar and the rounded desktop are told
- [ ] The owner has settled how the bar sits with a camera housing, in a design round
- [ ] The compositor reads the housing property and the shell pieces lay out for it; a machine without it is unchanged; a check with a stand-in
- [ ] The capture indicator: none of ours on a panel where the kernel draws one, ours elsewhere; a check with a stand-in
