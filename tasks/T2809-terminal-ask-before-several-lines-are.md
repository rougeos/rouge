---
id: T2809
title: Terminal: ask before several lines are pasted into a program that would run each at once
status: queued
owner: kit-coordinator
area: kit
created: 2026-12-30
updated: 2026-12-30T20:25Z
parent: T2721
---

## Goal

A shell runs each line of a paste at once unless it asked for pastes to be marked. Most shells ask, some programs do not.

The proposal: nothing is sent until the person has said Paste to "These lines may run at once". Cancel is the default. To be settled before Terminal ships.

## Done when

- [ ] The control hands a paste with a line break to the app first, with the number of lines, when the program has not asked for marked pastes
- [ ] The owner has seen the question's look in Terminal
- [ ] A program that marks pastes gets them as today, with no question
