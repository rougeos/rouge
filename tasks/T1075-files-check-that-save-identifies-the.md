---
id: T1075
title: Files — Check that Save identifies the entire destination
status: in-progress
owner: Files dialogs agent
area: apps
created: 2026-12-23
updated: 2026-12-23T22:01Z
parent: T659
---

## Goal

The Save trial needs to show where an app proposes to put a document. Listing labels can depend on sibling names. A suggested path can arrive before any ancestor listing, and a typed backslash can look like the escape for a byte in a Linux name.

Trace the destination shown to the person through to the folder and name sent on confirmation. Use a private trial with generated folders. Keep the current preview unchanged.

## Done when

- [ ] Check deep paths, identically named folders under different parents, byte names, literal escape text, text controls and changed suggestions. Include entry through a folder link and a missing parent listing.
- [ ] Compare a proposed display with the exact names and folder bytes sent by the current adapter for new and existing names. A label must never become the path used for Save.
- [ ] Give T659 reproducible cases and a recommendation that keeps ordinary names readable. Reserve the visual choice for review. Record whether a shared Kit control is needed.

## Log

- 2026-12-23T22:01Z started
