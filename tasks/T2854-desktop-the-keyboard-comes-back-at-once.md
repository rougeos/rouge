---
id: T2854
title: Desktop: the keyboard comes back at once when a start from the menu bar, a notification or a question fails
status: queued
owner: kit-coordinator
area: kit
created: 2026-12-31
updated: 2026-12-31T03:28Z
parent: T2848
---

## Goal

When something that a piece of the desktop started does not open, the keyboard goes back at once to the window that had it, whatever piece it was.

With T2848 the dock can say that nothing came. The other pieces cannot, so after a failed start from them nobody has the keyboard for up to 5 seconds:

- a notification that opens its app
- the menu bar: Settings in the system menu, an app's status menu, the recording sign
- the controls: the row that opens Settings
- the desktop's questions: a link, an app that did not start, a disk

Found in the code by the agent of T2848; not seen by a person. Best is one way for all of them, in place of one for each.

## Done when

- [ ] Each piece above says that nothing came of its start, by one shared way, and the compositor ends only the wait of that press
- [ ] A start that failed from each piece gives the keyboard back at once, by a check that is red without the repair
- [ ] The launcher uses the same way where it can, or the task says why not
