---
id: T545
title: Windows: a standard header navigation pattern, Settings first
status: in-progress
owner: header navigation agent
area: kit
created: 2026-12-22
updated: 2026-12-22T16:47Z
---

## Goal

The owner, 2026-12-22:

"The settings app is going to need a standard header navigation pattern. Let's have an agent work on that."

Settings has pages that lead to other pages (an area, then a network's details, an app's page, a display). Today nothing in the library says how a window's header shows where you are, how you go back, and what the title does on the way: each app would invent its own.

Wanted: one pattern, in the library, that Settings uses first and any app with pages inside a pane can use after it (Files already has back and forward in its toolbar). Designed with the owner in a design round before anything is verified.

To settle in the round: what the header holds (back alone, back and forward, the parent's name, a path of crumbs, the page's title and where it sits), what the title does when the page changes and when the content scrolls under the header, how it sits with the window's controls and with search, and how one goes back without the pointer (keys, the mouse's back button, a swipe).

For the developer: the fewest pieces to write (a header and a controller hook for where the person is), with the place kept in the app's database so that the window reopens on the same page (D501).

## Done when

- [ ] A short study of how other systems do it, from their public guidelines, with what each gets right and wrong, in the task's log
- [ ] Options shown to the owner in the focused canvas over a Settings-like window, and the owner's choice recorded in their words
- [ ] The pattern in the library after the owner says the design is right: component(s), controller hook, keys, checks, kit/docs/changes.md
- [ ] The Settings design (T372) uses it

## Log

- 2026-12-22T16:47Z started
