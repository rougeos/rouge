---
id: T543
title: Inspect: a shell piece's surfaces describe their content
status: in-progress
owner: shell surfaces agent
area: kit
created: 2026-12-22
updated: 2026-12-22T16:40Z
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
- 2026-12-22T16:39Z Read the code before building; sent the coordinator the plan:
  - Today: shell::inspect_tree is built from our own state (name, level, size, phase) and never asks the renderer, so a surface has no children. act, snapshot, idle and drawn go to the renderer's default window, which a shell app does not have.
  - The renderer at the pin reaches an overlay by its name for 'tree', 'input' and the 'windows' summaries, not for 'action', 'snap' or 'wait'.
  - Stage 1 (our backend only): the tree under each shellSurface; idle from the overlay's summary; press as pointer input at the node's center.
  - Stage 2 (the picture): the coordinator's call, a fork patch or the compositor's capture.
- 2026-12-22T16:40Z The agent's reading: a window's inspect requests go to the renderer's own inspect socket with no window name; a shell app's tree is built from our own state only (one node a surface, no children) and every other request names no window, so it finds none. The renderer reaches an overlay by name for its tree and for input, not for actions, pictures or waits. Stage 1, in our backend with no renderer change: the surface's content hung under its node, idle read from the renderer's summary, a press sent through the renderer's input path. The coordinator: go, the request names the surface from the start; the picture comes from the compositor cut to the surface (no patch on the renderer for it now).
