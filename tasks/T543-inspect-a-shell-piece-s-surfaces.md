---
id: T543
title: Inspect: a shell piece's surfaces describe their content
status: in-progress
owner: shell surfaces agent
area: kit
created: 2026-12-22
updated: 2026-12-22T16:36Z
---

## Goal

Found by the menu bar's agent (T430): the inspect tree of a shell app lists its surfaces and nothing inside them, so a check cannot find a test id or read a text in a shell piece.

Smallest example: on the menu bar, looking for the clock's test id in the bar's tree finds nothing.

Until it does, the menu bar's checks read the display's pixels: ink where the mark sits, the width of the ink where the app's name is, two bars in different time zones that must differ. The words themselves, and the battery, are not checked. Every shell piece to come (notifications, overlays, the launcher) would be checked the same weak way.

Wanted: a shell app's inspect tree describes each surface's content as a window's does (roles, test ids, texts, frames), and the other inspect requests that take a window (find, wait for idle, a picture) take a surface.

## Done when

- [ ] A shell piece's tree holds its content; the smallest example finds the clock
- [ ] The requests that take a window take a shell surface, with a check for each
- [ ] The menu bar's checks read the mark, the app's name, the clock's text and the battery as text; the pixel checks that stood in for them are removed
- [ ] kit/docs/changes.md says it, for the authors of shell pieces

## Log

- 2026-12-22T16:36Z started
