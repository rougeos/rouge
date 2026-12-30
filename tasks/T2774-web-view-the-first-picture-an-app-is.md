---
id: T2774
title: Web view: the first picture an app is told of is one of the page, not a blank one
status: in-progress
owner: apps-coordinator
area: kit
created: 2026-12-30
updated: 2026-12-30T12:24Z
---

## Goal

Found while looking for a lost press (T2686): the engine's first picture of a page can be blank, white or black, some milliseconds before the page has painted anything. The view tells the app of it as the first frame (onFirstFrame), and shows it.

To find out first: whether a person sees a white or black flash as a page opens, above all in the dark appearance. The start times measured with this event may also be a little too good.

## Done when

- [ ] It is known, from pictures frame by frame, what a view shows before the page's first paint, light and dark, on Linux and macOS
- [ ] A page that opens shows no flash of another color; until it has painted, the app's own background stays
- [ ] onFirstFrame tells of the page's own first picture, with a check that is red without it

## Log

- 2026-12-30T12:24Z started: The lead coordinator delegated this temporarily to Apps. Measure the pictures before the page paints on kit/t2774-webview-first-frame, including both appearances. Kit reviews and lands.
