---
id: T2815
title: TerminalView — Draw black panels in a light or dark window
status: in-progress
owner: kit-coordinator
area: kit
created: 2026-12-30
updated: 2026-12-31T03:47Z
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

## Log

- 2026-12-30T22:33Z assigned: Kit agent (black terminal)
- 2026-12-30T22:33Z started
- 2026-12-30T22:33Z A small piece of its own on kit/t2815-black-terminal, from the head of desktop 82: the terminal's ground becomes the content panel's black, in a light window too, with the text and the program colors read against it.
- 2026-12-30T22:36Z On kit/t2815-black-terminal: the ground is the content panel's color (#040404 in dark, was #16171b). A panel is black in a light window too with isBlack on WindowContent or on a SplitView pane; TerminalView needs no new prop. Checks and pictures next, on a hosted runner.
- 2026-12-30T22:41Z The owner corrected the wish in T507, 2026-12-30T22:37Z: "Also, the terminal panel background should be the standard panel background in both light and dark mode (the text color should change based on theme)."
  - So the ground is the content panel's own color, white in light and #040404 in dark, and the text follows the theme. Nothing forces black, and TerminalView gets no new prop. This replaces the goal's black panel in both appearances.
- 2026-12-30T22:41Z The owner in T507 at 22:37Z: the panel background is the standard panel background in light and dark, and the text color follows the theme.
  - The black panel in a light window is taken out (isBlack): the terminal's ground is the window-content color in both appearances, its colors follow the window's appearance.
  - Checks and pictures run on a hosted runner; the branch's macOS module is being made.
- 2026-12-30T22:59Z Apps drew its Terminal preview with this branch (061b80ceed): three panes are white in light and #040404 in dark with readable text, and the window's material shows between them.
- 2026-12-30T23:06Z Ready for review on kit/t2815-black-terminal, head e1945f7cce.
  - For Apps: no new call. TerminalView in a WindowContent, or in a SplitView pane, has the panel's color as its ground: white in light, #040404 in dark.
  - Ground check seen red without the change and green with it (hosted gh-52855126242, last head gh-52858125352 with clippy). tsc clean and pictures of one panel and a split pair, light and dark (gh-52856887962). Core tests 0 failed.
  - macOS module of this branch kept (run 52858132829). A preview on another branch needs its own: after merging, kit/tests/tools/ci module --branch kit/t507-terminal --features terminal-engine.
  - The first Done when item says black in both appearances: the owner's later message replaced that.
- 2026-12-30T23:06Z Accepted by the coordinator for the 83rd build: kit/t2815-black-terminal at e1945f7cce. Its pictures were looked at in light and dark, one panel and a split.
  - The ground is the content panel's color in each appearance (white, #040404), after the owner's word on T507 of 22:37Z; the first "Done when" item, black in both, is replaced by it.
  - No prop was added; an app changes nothing.
  - Not checked yet: the whole workflow, a real window, a selection and a filled cursor, and the real engine on the new ground. These follow with the build.
- 2026-12-31T00:46Z In the 83rd build (kit/joint-83). Nothing is left for its author; it waits for that build's whole runs.
- 2026-12-31T00:46Z assigned: kit-coordinator
- 2026-12-31T03:47Z On main with the 83rd build of the desktop (6d5310e686). Left: a real window with a selection and a filled cursor, and Apps' split panes (T507)
