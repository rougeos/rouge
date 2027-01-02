---
id: T3161
title: Terminal engine: tell the app whether a command runs or a program works
status: queued
owner: kit-coordinator
area: kit
created: 2027-01-02
updated: 2027-01-02T01:47Z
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
- 2027-01-02T00:56Z The rules, from Apps' 58 recordings (T3159); the first that applies counts:
  - what a program says of itself (OSC 7501); its question is answered, or some agents say nothing
  - progress (OSC 9;4)
  - a plain command, from the shell's switching of bracketed paste or from its marks (OSC 133)
  - a program that stays open, only while it prints by itself: gaps of half a second at most, on after one second, off after two, and nothing within half a second of a key or a new size
  - No timer runs at rest. The check in the engine plays those recordings. The look of the mark is with the owner
- 2027-01-02T00:56Z With the session keeper's half (T3160, image 47): what programs said of themselves stays in a replay at its place, and where old output was cut off the last of it comes first. So the engine hears it during a replay, and tells Terminal one piece of news at the replay's end, the state as it is then. The question for the status is never in a replay
- 2027-01-02T01:47Z The base system's half is done (T3160, for image 47). What the terminal takes from it:
  - Before a replay the state is cleared. During it, reports and ends are applied silently; at its end the state is told once, also when nothing runs
  - Replayed output does not count as activity, and the question for the status is not answered out of a replay
  - One list of what ends a program's own word, the same on both sides: 133;A, 133;C, 133;D, ?2004l after it was on, leaving the full screen for what was said on it, and a full reset (RIS)
  - Where output was cut off, the last of each report, 16 at most, and a command begun before the cut are said again at the replay's start
