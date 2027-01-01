---
id: D581
title: Cosmos has two layouts, tabs on top with an address bar or tabs on the left with a palette
status: decided
date: 2027-01-01
decided_by: owner
supersedes: [D555]
superseded_by: []
refined_by: [D582]
refines: [D92]
specs:
  - specs/17-first-party-apps.md
---

# Cosmos has two layouts, tabs on top with an address bar or tabs on the left with a palette

The browser has two layouts. With tabs across the top, it has an address bar. With tabs on the left, it has a command palette, the address stands in the sidebar as a pill, and the page takes the full height of the window. A person chooses between the two when they first set up the browser, and later in settings. The browser's window has no switch for it.

**Status** — Decided on 1 January 2027 by the owner in T2058.

## Context

[D555](D555-cosmos-window.md) made the place of the tabs and the kind of address control two separate choices. The first prototype showed all four combinations, with two switches inside the browser's own window to compare them.

## Options considered

- Four combinations, as in D555.
- Two layouts, each with its own way to enter an address.
- Switches for the layout inside the browser's window, or a choice at first setup and in settings.

## Why

After the first prototype the owner said: “Top will have address, and left will have palette, these are not two different choices.” On the switches: “We won't provide left/top and address/palette toggles in the app. These will be during onboarding and then in settings.” On the left layout: “display the URL pill in the sidebar, the content needs to be full height.” No further reason was given. The owner named the browser [Ardia](https://ardia.dev/) as the reference for how the whole should work.

## Consequences

Someone who wants tabs on top with a palette, or tabs on the left with an address bar that is always open, does not get that combination. There are two layouts to design, build and test instead of four.

The browser uses the standard tab control of our component library. First setup and the browser's settings each need the choice. Changing it keeps the profile, the tabs and their history.

Which of the two a new person starts with is not decided. [D582](D582-pinned-tabs-and-bookmarks-in-cosmos.md) says how pinned tabs and bookmarks work in each. Whether several sets of tabs may share one profile remains open in Q543.

## Relationship to earlier decisions

Supersedes [D555](D555-cosmos-window.md). Two parts of it are kept: a swipe across the left sidebar switches profiles, with another way for people who cannot swipe, and Easels are left out. This refines the browser's entry in [D92](D092-the-starting-set-of-first-party-apps.md).

See [Cosmos](../specs/17-first-party-apps.md#cosmos).
