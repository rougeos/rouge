---
id: T2662
title: Title bars: the last title stays until the next one is drawn
status: queued
owner: kit-coordinator
area: kit
created: 2026-12-29
updated: 2026-12-29T22:38Z
---

## Goal

When an app changes its window's title, the bar has no text until the new one is drawn. With a title that changes often, as a player's or a page's, that can be seen as a flicker. The last title should stay until the next one is there.

## Done when

- [ ] It is measured how long the bar is empty at one change a second, on a build with our painter
- [ ] The title before stays until the new one is drawn, and never one of another window; an emptied title goes at once
