---
id: T544
title: Accessibility: an element can have a description beside its name
status: queued
owner: unassigned
area: kit
created: 2026-12-22
updated: 2026-12-22T16:41Z
---

## Goal

Found while fixing the Reports section's checks (T447): what a developer writes has no way to give an element an accessible description, a longer text a screen reader offers after the name. The renderer has one; our interface does not pass it through.

So an element is either named by all of its texts (and the renderer stops a name taken from content at 400 bytes, on a character boundary), or given a short label, with the rest left to be found by reading on.

Wanted: a description beside the label in the interface, named for what it is and not for the renderer or a web attribute's spelling if ours differ, passed to both platforms' assistive interfaces; and a line in the component style's accessibility part on when a name is the title alone.

The library has no empty-state control today: the apps draw their own. Whether it should have one, with this split built in, is part of the question.

## Done when

- [ ] A description in the interface (TSX and Rust), reaching the assistive tree on Linux and macOS, with a check on each
- [ ] The docs say when to label with the title alone and when to describe; the 400-byte stop on a name taken from content is written down
- [ ] A decision on an empty-state control in the library, with the apps coordinator
