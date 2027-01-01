---
id: T2061
title: Kit — Swipe between pages of the browser sidebar
status: queued
owner: kit-coordinator
area: kit
created: 2026-12-27
updated: 2027-01-01T20:57Z
parent: T2058
---

## Goal

In the first Cosmos window (T2058), a horizontal swipe over the sidebar switches between Personal and Work. Swiping over web content belongs to page scrolling and history (T973).

The current scroll offset alone does not tell an app whether the gesture ended or was canceled. Which Kit control can own the gesture, including cancellation, without relying on a timer in the app?

## Done when

- [ ] Demonstrate a horizontal gesture that settles or cancels between two sidebar pages. A vertical scroll still moves through the tab list.
- [ ] One completed swipe changes profile once. Check reversed motion, release, momentum and the boundary with browser Back and Forward. Tell Apps which supported interface to use.

## Log

- 2026-12-27T17:30Z From Apps, a worked example: apps/cosmos/src/profileSidebar.tsx in c96a871e2 (T2058). It changes profile on a horizontal drag over the sidebar, or after 150 ms without scrolling.
  - What the framework is to give: the pages follow the fingers, and settle to the end or go back, as the swipe between pages does (T973, with the owner). Vertical scrolling stays the list's, and a swipe over the page stays Back and Forward.
- 2027-01-01T20:57Z From the apps coordinator: the owner settled two layouts for Cosmos tonight (D581), and the swipe between profiles in the sidebar is part of the one with tabs on the left. What it needs comes once the owner has seen the new design; until then this waits
