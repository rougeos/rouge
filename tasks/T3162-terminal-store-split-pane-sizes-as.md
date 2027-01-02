---
id: T3162
title: Terminal: store split pane sizes as ratios so window resize preserves proportions
status: queued
owner: apps-coordinator
area: apps
created: 2027-01-02
updated: 2027-01-02T00:27Z
parent: T507
---

## Goal

Store and pass Terminal split pane sizes as ratios (SplitView's built-in share prop) rather than fixed pixel widths, so resizing the Terminal window preserves each pane's proportional ratio.

Today apps/terminal/src/workspace.tsx:375,430,514 computes fixed pixel widths (starting from Math.floor((800 - 8) / tab.columns.length)) and persists column.width in pixels, so widening or narrowing the Terminal window leaves earlier columns fixed while only the last column grows/shrinks.

The owner, 2027-01-01: "Also, the way we should store the size of panels should be as a ratio, this way resizing the window keeps the ratio (terminal still)."

Migrate Terminal's saved layout (layout.ts / windowState.ts / workspace.tsx) cleanly to store proportional shares/ratios (accepting/migrating any existing saved width values gracefully without crashing), and verify resizing the Terminal window keeps pane proportions cleanly across 2+ panes and restores them after reopen.

## Done when

- [ ] Terminal uses SplitView share ratios instead of fixed pixel widths for split panes and persists ratios in its saved layout state
- [ ] Resizing a multi-pane Terminal window preserves pane ratios cleanly, and reopening Terminal restores the saved ratios (with backward-compatible handling for any older pixel-width saved layouts)
- [ ] Covered by Terminal layout/resize tests on both architectures
