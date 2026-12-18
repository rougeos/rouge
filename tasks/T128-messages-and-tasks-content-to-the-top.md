---
id: T128
title: Messages and Tasks: content to the top under a translucent header, the scroll bar's top, the Tasks app in the new style
status: in-progress
owner: apps agent
area: kit
created: 2026-12-18
updated: 2026-12-18T02:16Z
---

## Goal

The owner, 2026-12-18: "In the messages app, the scroll bar at the top is not aligned with the first item in the list. I'm not sure why, but this is kind of weird." "Also for the Messages app, let's have the content go all the way to the top, and then let's have a translucent header in the content that has the name of the currently selected contacts, and that's it for now." "Let's also update the Task app to support the new style that we have for the other apps."

## Done when

- [ ] Each point made, with a check or a picture that holds it
- [ ] Shown in the canvas; the workflow run read by the coordinator; landed on main

## Log

- 2026-12-18T02:04Z started
- 2026-12-18T02:16Z Point 1, cause measured (Messages test app, Linux, scale 1): the conversation list's top is at y 106 and its first row's top at 106 (List rows start at the scrolling element's edge, no content inset), while the scroll bar's track keeps its own 3 pt gap (--scroll-bar-inset) from the element's edge: the knob's top is at 109 at position 0, 3 pt below the selected row's fill. Nothing let a content inset move the bar: padding on a list does move its rows (checked: pt 3 puts the first row at 109; pt 44 on the thread puts it at 108) but the bar stayed at 3 (thread: 4.5, its 1.5 corner inset). General rule, changed in kit-backend-rune scroll_bar::insets: the track's room at each end is at least the element's padding there less the bar's own 3 pt, so the knob's tip is level with the first row at rest, as AppKit's scroller follows content insets. Rust change: macOS type-check needed when landing.
