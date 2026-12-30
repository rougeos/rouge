---
id: T2725
title: Apps: the desktop is told that an app waits for another device at home, so that it can ask
status: queued
owner: os-coordinator
area: os
created: 2026-12-30
updated: 2026-12-30T05:09Z
parent: T2334
---

## Goal

When an app waits for another device at home, for example a phone that joins a game, the desktop asks the person once for that app (T2719). Today the desktop cannot know when to ask.

What image 30 has: the kept answer 'reached', and a way in for apps that already have a yes (T2334).

What is missing:

- Something notices an app that waits for other devices and has no answer yet. Today the program that watches acts only for apps with a yes.
- The questions service gets a call that raises a question of one word for it. Today only the microphone's recordings raise one, and only one caller is taken at a time.
- The word 'reached' is in the questions service's own list.
- The question is taken back when the app stops waiting.

Until then the switch in Settings is the only way. For most games it stays the main one, because with UDP nothing can tell that an app waits.

This comes after what daily work on an M1 laptop needs.

## Done when

- [ ] An app that waits for other devices, and has no answer yet for 'reached', leads to one question for that app; one that was answered never does
- [ ] The question stands beside the microphone's and takes nothing from its rule
- [ ] The question goes away when the app stops waiting, and nothing at home reaches the app while it is open

## Log

- 2026-12-30T05:09Z Seen by the OS coordinator. It comes after what the M1 laptop needs; the switch in Settings goes first, as the desktop's coordinator says.
