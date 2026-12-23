---
id: T764
title: Compositor: tell the session when nobody is using the machine
status: queued
owner: kit-coordinator
area: kit
created: 2026-12-23
updated: 2026-12-23T11:22Z
---

## Goal

Our compositor tells no client when nobody has used the machine for a while. The automatic brightness (T601) needs it to dim the screen and the keyboard's light, and to bring them back at the first touch; the automatic lock and sleep will need the same.

The compositor offers the standard protocol for it, ext-idle-notify-v1, to the session's own programs. How long a person has been away is private, so by default no app gets it (D184).

## Done when

- [ ] The session's programs are told after the time they ask for, and again at the first input; input from every device counts
- [ ] A program that keeps the screen awake is respected, and what may do so is written down
- [ ] Not offered to apps; a check for it (T609's table)
- [ ] Checks, the README, a run read, both outside readers, landed; the OS coordinator told of the new global
