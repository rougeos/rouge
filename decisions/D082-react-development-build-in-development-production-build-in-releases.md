---
id: D82
title: React's development build while developing, its production build in released apps; no mode in between
status: decided
date: 2026-12-17
decided_by: owner
supersedes: []
superseded_by: []
refined_by: []
specs:
  - specs/13-app-framework.md
---

# D82: React's development build while developing, its production build in released apps; no mode in between

An app built with the framework runs on React's development build in dev mode (the canvas, an app opened for development) and on React's production build when it is built for release. There is no third mode that runs dev mode on React's production build.

**Status:** decided on 2026-12-17 by the owner.

## Context

The owner found first visits to heavy screens in the canvas slow (3 to 4 frames). Measured (task T075): on a first visit, React's development build is almost all of what dev mode costs, 8 to 10 ms of about 30 on the toolbar screens on hosted runners, nearly all of it in React's render; our own source positions cost 1 to 2 ms and the rest of dev mode nothing measurable. A switch was then built to try (task T087): dev mode on React's production build, keeping our source positions and updating on save by remounting the edited entry. Measured off screen on the owner's Mac, first visits went from 55.6 to 16.6 ms on the 10,000-row React list, 30.3 to 15.5 ms on the toolbar insets screen, and the median over all 29 canvas entries from 10.0 to 7.6 ms. With it on, state inside an edited entry is lost on each save, React's warnings are gone, and React's error messages are shortened to a code.

## Options considered

- **The development build while developing, the production build in releases** (chosen): what React itself intends, and what the framework already did.
- **A switch for dev mode on React's production build,** off by default, turned on when the owner reviews in the canvas. Built and measured on a branch; not landed.
- **Dev mode on React's production build by default,** with the development build as the switch. Not proposed: agents need React's warnings and readable errors while they work.

## Why this option

The owner: "For react, we'll simply use the dev build when developing, and the prod build when making prod releases of our apps." The word that carries the reason is "simply": one meaning for dev mode and one for a release, and no extra mode to keep working.

## Costs and consequences accepted

- The canvas, which runs in dev mode, is slower on first visits than the same screen in a released app: about 8 to 10 ms on heavy screens on hosted runners, more on the largest lists. A timing seen in the canvas is therefore not the timing of a release; first-visit times are judged on the production bundle (the conformance suite measures both).
- The switch's code (the dev worker loading React's production build, the remount on save, the `react` field of `health`, a conformance group) stays on its branch, `kit/t087`, and is not maintained.

## Links

- [specs/13-app-framework.md](../specs/13-app-framework.md): the framework and its dev mode.
- Tasks T075 (the measurement) and T087 (the switch that was tried).
