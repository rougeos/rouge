---
id: T764
title: Compositor: tell the session when nobody is using the machine
status: in-progress
owner: t451-window-align
area: kit
created: 2026-12-23
updated: 2026-12-23T11:38Z
---

## Goal

Our compositor tells no client when nobody has used the machine for a while. The automatic brightness (T601) needs it to dim the screen and the keyboard's light, and to bring them back at the first touch; the automatic lock and sleep will need the same.

The compositor offers the standard protocol for it, ext-idle-notify-v1, to the session's own programs. How long a person has been away is private, so by default no app gets it (D184).

## Done when

- [ ] The session's programs are told after the time they ask for, and again at the first input; input from every device counts
- [ ] A program that keeps the screen awake is respected, and what may do so is written down
- [ ] Not offered to apps; a check for it (T609's table)
- [ ] Checks, the README, a run read, both outside readers, landed; the OS coordinator told of the new global

## Log

- 2026-12-23T11:36Z assigned: t451-window-align
- 2026-12-23T11:36Z started
- 2026-12-23T11:38Z Read first, nothing written yet.
  - Keeping awake today: we offer zwp_idle_inhibit_manager_v1 to nobody, and ext-idle-notify-v1 to nobody. Neither name is in the compositor.
  - A finding for T601: kit-system is not a client of the compositor. Apps start it, so by T609's table it would be refused. The part that dims must be started by the compositor as one of the shell's pieces, which gives it the private connection the table asks for.
