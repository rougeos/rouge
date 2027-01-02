---
id: T3159
title: Terminal: show active/busy indicator under close button on tabs
status: queued
owner: apps-coordinator
area: apps
created: 2027-01-02
updated: 2027-01-02T00:26Z
parent: T507
---

## Goal

Show an activity indicator on the right side of a Terminal tab (under the close button — shown at rest when busy, revealing the close button on hover) whenever a command is running or an agent is actively thinking/working in that tab.

The owner, 2027-01-01: "Also: let's have an indicator in the right side of a tab (under close button) for when a tab is active (command in progress or agent thinking/working)."

Coordinate Apps + Kit + OS:
- Signal detection: investigate the cleanest accurate busy/working signal across (1) OSC 133 shell integration (command start/end) and OSC 9;4 progress/indeterminate state (already emitted by modern CLIs/agents, check libghostty-vt exposure in Kit), (2) PTY foreground process group check (tcgetpgrp != shell pgid in os/services/environments session keeper), and/or (3) recent output/spinner activity for interactive CLIs/agents.
- UI & Tabs integration (coordinate with Kit if Tabs needs an accessory/indicator slot under the close button): show the indicator cleanly on the right side of the tab at rest when busy, swapping to the close button on hover; respect reduced-motion; show the indicator look in Open Preview before landing.

## Done when

- [ ] Reliable busy/active detection wired for Terminal tabs (detecting running commands and active/thinking CLI agents with zero idle wake-ups)
- [ ] Right-side tab indicator (under the close button, swapping to close on hover, reduced-motion safe) approved by the owner in Open Preview
- [ ] Verified end-to-end on both architectures with running commands, idle prompts, and tab hover/close

## Log

- 2027-01-02T00:26Z The library’s tabs have the place for it: `trailing` at a tab’s end, which gives way to the close button under the pointer. The look can be drawn at once; how to know that a tab is busy is being looked into.
