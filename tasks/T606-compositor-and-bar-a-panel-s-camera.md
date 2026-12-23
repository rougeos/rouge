---
id: T606
title: Compositor and bar: a panel's camera housing and the kernel's capture indicator
status: in-progress
owner: t656-app-package
area: kit
created: 2026-12-23
updated: 2026-12-23T23:11Z
blocked: Building waits for T455, T972 and T1068, which change the same files, then for the coordinator's word. The bar's place beside or below a housing waits for the design round.
---

## Goal

The Mac coordinator's handoff, 2026-12-23 (its task T598): the kernel of the Apple Silicon variant reports, through standard Linux interfaces, two things the desktop must take into account, and a third is coming.

1. A built-in panel with a camera housing has a connector property that says whether the full panel is exposed (the housing cutting into the top edge) or only the area below it. The compositor chooses; the menu bar and the rounded desktop are laid out for the choice.

2. Built-in cameras and microphones say whether the kernel itself draws the capture indicator on the built-in panel. Where it does, the desktop draws no second indicator on that panel, and still draws its own on other displays.

3. A wide-gamut mode of the built-in panel, with the next kernel update (the desktop's color work: T529, T531).

Nothing here is specific to one maker in the compositor: it reads the standard properties, and a machine without them behaves as today.

Not started: placed after the menu bar's first version on the laptop. How the bar sits with a camera housing (beside it, or below it) is a design question for the owner, as a design round.

## Done when

- [x] The short design, read by the coordinator: what the compositor reads, what it chooses by default, and what the bar and the rounded desktop are told
- [ ] The owner has settled how the bar sits with a camera housing, in a design round
- [ ] The compositor reads the housing property and the shell pieces lay out for it; a machine without it is unchanged; a check with a stand-in
- [ ] The capture indicator: none of ours on a panel where the kernel draws one, ours elsewhere; a check with a stand-in

## Log

- 2026-12-23T23:01Z assigned: t656-app-package
- 2026-12-23T23:01Z started
- 2026-12-23T23:05Z The short design is written and waits for the coordinator's reading: desktop/compositor/docs/proposals/camera-housing.md on kit/t606-housing. Nothing is built
  - Until the bar is laid out for a housing, the compositor asks for the area below it only; then for the whole panel, with the bar beside the housing. No window is ever under it.
  - Our capture indicator is left out only where the kernel says it draws its own, for that device and on that screen, and shows it. In every other case ours is drawn.
  - The interface was read in the kernel's public documentation. Nothing was tried on a panel with a housing.
  - The owner's question, beside the housing or below it, is in the page with a pick; it is not in the inbox.
- 2026-12-23T23:10Z checked: The short design, read by the coordinator: what the compositor reads, what it chooses by default, and what the bar and the rounded desktop are told
- 2026-12-23T23:10Z The coordinator has read and accepted the design (c136aa859); it goes into the sixth tree
  - The OS coordinator is asked what its monitor can pass on for each capture. Nothing waits for the answer yet.
  - The owner's question becomes a design round with pictures, drawn by the menu bar's agent.
  - Steps 1 and 2 of the page wait for T455, T972 and T1068, and for the coordinator's word.
- 2026-12-23T23:10Z blocked: Building waits for T455, T972 and T1068, which change the same files, then for the coordinator's word. The bar's place beside or below a housing waits for the design round.
- 2026-12-23T23:11Z The page is read and accepted by the coordinator (c136aa859), and goes in with the desktop's sixth joint tree. How the bar sits with the housing is drawn as a design round next, on kit/t606-bar.
- 2026-12-23T23:11Z checked: The short design, read by the coordinator: what the compositor reads, what it chooses by default, and what the bar and the rounded desktop are told
- 2026-12-23T23:11Z The design round on how the bar sits with a camera housing is started: kit/t606-bar, from main at f5c756ef4. Pictures go to the coordinator first.
