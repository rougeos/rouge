---
id: T134
title: Scrolling: a view that scrolls both ways can pan freely (no direction lock), as an option; the canvas uses it
status: in-progress
owner: scrolling agent
area: kit
created: 2026-12-18
updated: 2026-12-18T02:30Z
---

## Goal

The owner, 2026-12-18: "For the canvas: when a view can be scrolling in both directions, we should have an option to not lock the scroll direction after it started so that it's possible to pan with the trackpad in both directions. Unless you think it would be better to have a whole other control for that." The coordinator's answer: an option on the scroll view, not another control, as AppKit and UIKit both have it (a scroll view's predominant-axis or directional-lock property); a separate pan-and-zoom view is a later thing, for when zooming is needed (Preview, Photos, a design canvas). A scroll view that can scroll on both axes gets a property: locked to the gesture's dominant axis (the default, as today and as lists, tables and text want) or free, where a trackpad gesture moves the content along both axes at once, the glide after the lift continues along the gesture's own direction, and each axis stretches and returns at its own edge. The canvas's stage uses free.

## Done when

- [ ] The property exists on the scroll view (TSX and the Rust interface), default locked; nothing that exists changes
- [ ] Free: a diagonal trackpad gesture moves both axes together, the glide keeps the direction, edges stretch per axis; held by conformance checks with recorded or scripted gestures
- [ ] The canvas's stage pans freely; shown in a canvas entry with both settings side by side
- [ ] The workflow run read by the coordinator; landed on main; the owner confirms the feel

## Log

- 2026-12-18T02:30Z started
