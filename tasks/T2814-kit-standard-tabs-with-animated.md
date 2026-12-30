---
id: T2814
title: Kit — Standard tabs with animated insertion for Terminal
status: in-progress
owner: Kit agent (tabs)
area: kit
created: 2026-12-30
updated: 2026-12-30T22:32Z
parent: T507
---

## Goal

The owner in Terminal T507, 2026-12-30
“We should have a standard tabs control, animated on new tab. Get an agent to work on that (we'll adopt here when ready).”

Terminal opens with one Shell tab. A press on New Tab should add a tab, select it and animate the change. Switching sessions restores each session’s tabs and current selection. The app owns the terminal panes inside each tab.

See the sample toolbar in Apps/Terminal/Restored session on kit/t507-terminal at 549f2ca213. Its local tab buttons are placeholders until Kit supplies the shared control.

## Done when

- [ ] Show the owner the shared control with one and several tabs. Add a tab and show the new selection, including with reduced motion.
- [ ] Check the narrow toolbar, keyboard focus and screen reader selection. Give Apps the interface and adoption example for T507.

## Log

- 2026-12-30T22:32Z assigned: Kit agent (tabs)
- 2026-12-30T22:32Z started
- 2026-12-30T22:32Z A design agent has it, on kit/t2814-tabs. First comes a live version for the owner to try; the checks and Apps' adoption example follow once the owner says the design is right.
