---
id: T3161
title: Terminal engine: tell the app whether a command runs or a program works
status: queued
owner: kit-coordinator
area: kit
created: 2027-01-02
updated: 2027-01-02T00:40Z
parent: T3159
---

## Goal

Terminal is to show on a tab that something works in it: a command in progress, or an agent that thinks (T3159, the owner, 2027-01-01).

The engine's wrapper reads what programs say of themselves and passes it on as one piece of news:

- a command began or ended (the shell's marks, OSC 133 C and D)
- a program works, or has stopped (OSC 9;4, progress)

Apps draws the mark and decides what it shows. What our shells and the agents' tools send is looked at first, in T3159.

For Desktop 97.

## Done when

- [ ] A terminal tells its app when a command in it begins and ends, and when a program says that it works, with no clock and no polling
- [ ] It ends by itself when the session ends or the program goes, and hostile or cut sequences change nothing (tests/hostile.rs)
- [ ] kit/docs/terminal.md says what a shell or a program sends for it

## Log

- 2027-01-02T00:26Z OS's order for the mark, with which Kit agrees: a program's own progress first (OSC 9;4); then the shell's marks of a command (OSC 133, which OS gives the shells of environments); and for a program that stays open, output that no key press caused, with one timer a tab only while output comes. Apps measures what the agents' tools send and then asks for what it needs
- 2027-01-02T00:26Z The engine has an event for each at our version: progress (OSC 9;4), the shell's marks (OSC 133) and a program's own status. The wrapper passes none of them on today. Waits for Apps' finding of what Terminal wants to be told
- 2027-01-02T00:40Z What is wanted stands in T3159's log of 2027-01-02T00:33Z: a program's own status first (OSC 7501, answered when it asks, never while history is replayed), then progress, then the shell's marks, then output without a key press. Kit adds 'waiting' as a state of its own. Begins tomorrow morning for Desktop 97; Terminal shows nothing of it before the owner has approved the look
