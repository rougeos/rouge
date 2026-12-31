---
id: T2857
title: Desktop: a press on a window that does not answer asks Wait or Force Quit
status: queued
owner: kit-coordinator
area: kit
created: 2026-12-31
updated: 2026-12-31T03:47Z
parent: T662
---

## Goal

A press on a window whose app does not answer brings a message with Wait and Force Quit.

The owner, 2026-12-26, on T662: "The message on click of a stuck app: yes."

The design is drawn in T662's preview. The compositor already knows that the window does not answer and draws the spinner over it; a press there only writes a line in the log.

What it needs: the compositor tells the desktop's program of such a press, and the program shows the message over the window. Force Quit goes the way that the dock's does.

## Done when

- [ ] A press on a stuck window brings the message as drawn, one at a time, and never over the locked screen
- [ ] Wait closes it, and it goes by itself when the app answers again or ends
- [ ] Force Quit ends that app only; used by the keyboard alone and heard with the screen reader
- [ ] Each rule has a check that is red without it, on both processors
