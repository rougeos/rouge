---
id: T577
title: Menu bar: the first pill of a session appears half a second late
status: queued
owner: bar agent
area: kit
created: 2026-12-22
updated: 2026-12-22T20:47Z
---

## Goal

The first time in a session that the bar shows its center pill (Caps Lock), the pill is black on screen about 0.75 to 0.8 s after the key, where every later time takes about 0.2 s (measured on the remote machine with the CPU painter, 2 and 4 CPUs, twenty rounds and one more job, 2026-12-22). A read of the bar's inspect tree during that first appearance took 0.63 s, so the bar's thread was busy.

A person would see it: the first press of Caps Lock answers late.

The cause is not known. The agent's guess, not checked: the session's first shaping or font use for the pill's words.

## Done when

- [ ] The first appearance's time is broken down from a trace (the feed line received, the commit, layout and text, the first frame), and the cause named
- [ ] The first appearance is within a frame or two of the later ones, by warming what is cold at the bar's start or by removing the cost; a check holds it, with its bound argued
- [ ] Checked by the coordinator and on main
