---
id: T2061
title: Kit — Swipe between pages of the browser sidebar
status: queued
owner: kit-coordinator
area: kit
created: 2026-12-27
updated: 2026-12-27T12:55Z
parent: T2058
---

## Goal

In the first Cosmos window (T2058), a horizontal swipe over the sidebar switches between Personal and Work. Swiping over web content belongs to page scrolling and history (T973).

The current scroll offset alone does not tell an app whether the gesture ended or was canceled. Which Kit control can own the gesture, including cancellation, without relying on a timer in the app?

## Done when

- [ ] Demonstrate a horizontal gesture that settles or cancels between two sidebar pages. A vertical scroll still moves through the tab list.
- [ ] One completed swipe changes profile once. Check reversed motion, release, momentum and the boundary with browser Back and Forward. Tell Apps which supported interface to use.
