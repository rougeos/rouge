---
id: T2815
title: TerminalView — Draw black panels in a light or dark window
status: queued
owner: unassigned
area: kit
created: 2026-12-30
updated: 2026-12-30T22:33Z
parent: T507
---

## Goal

The owner in Terminal T507, 2026-12-30
“The actual content of the window should be black content panels, like Files. When splitting, a new black panel appears (with the window material in between.”

In Apps/Terminal/Restored session, place TerminalView in a dark WindowContent. The terminal paints over the panel with its own opaque background. The dark palette is #16171b. The panel behind it is #040404. Light mode normally draws a white terminal.

Let Terminal use the black content panel and matching text in either appearance. Keep the surrounding toolbar and space between panels in the window’s appearance. Coordinate with T2721 and tell Apps how to try it.

## Done when

- [ ] Show a black terminal surface with legible text, cursor, selection and program colors in both window appearances. Verify that explicit program colors still work.
- [ ] Give Apps the supported call and the branch to use for the split pane review in T507.
