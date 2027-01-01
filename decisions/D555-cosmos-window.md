---
id: D555
title: Choose tab placement and the address control independently in Cosmos
status: superseded
date: 2026-12-27
decided_by: owner
supersedes: []
superseded_by: [D581]
refined_by: []
refines: [D92]
specs:
  - specs/17-first-party-apps.md
---

# Choose tab placement and the address control independently in Cosmos

Design the first Cosmos window with tabs on the left or across the top. Pair either layout with a URL bar or a command palette, and let a swipe across the left sidebar switch profiles. Leave out Easels.

**Design direction set by the owner on 27 December 2026** in T2058 and T2059. The prototype, the defaults and the remaining feature choices are open for review.

## Context

The browser is intended to replace both Arc and Chrome. The initial brief described two layouts. That left it unclear whether someone who prefers horizontal tabs could use a palette, or whether a person using the sidebar could keep a visible address field.

## Options and rationale

The earlier brief could have led to two fixed combinations. The owner proposed two independent choices as work began on the shared web view. The goal was to serve users of both browsers. No further reason was given for the particular controls or the exclusion of Easels.

## Consequences

Review all four combinations with the same tabs and sample pages. A layout change should retain the active profile, tab and navigation history. The browser will need another way to select a profile for users without a swipe gesture. The prototype can show those choices before the engine can open a page in the app.

How a Favorite relates to a live tab, and whether several sets of tabs may share one profile, remain open in Q543.

## Related decisions and specifications

Superseded on 1 January 2027 by [D581](D581-two-layouts-for-cosmos.md): two layouts, each with its own way to enter an address. The swipe between profiles and the exclusion of Easels are kept there.

This refines the browser entry in [D92](D092-the-starting-set-of-first-party-apps.md). The shared engine in [D69](D069-a-chromium-web-view-in-the-framework-and-a-browser-built-on-it.md) and the name and distribution in [D544](D544-standalone-apps.md) stand. See [Cosmos](../specs/17-first-party-apps.md#cosmos).
