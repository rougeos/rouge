---
id: T1775
title: Computer: the list of answers also says what was kept
status: in-progress
owner: t863-first-account
area: os
created: 2026-12-26
updated: 2026-12-26T20:20Z
parent: T863
---

## Goal

The setup screen and Settings can tell that an answer was kept, also when the same question is answered a second time.

The computer keeps its language, keyboard, time zone and name, and publishes a list of the questions that were answered. A second answer to the same question does not change that list, and the service that takes a new keyboard says yes even when it could not write it.

So the list also says what is kept: the values as they were checked and written to the disk, the keyboard's variant included. Asked by Apps and Kit for the first setup (T1757) and for Settings.

## Done when

- [ ] The published file has the kept value of each answered question, the keyboard with its layout and variant
- [ ] It follows a second answer, and stays as it was when the new one could not be kept
- [ ] The document says how a program tells that its choice was kept

## Log

- 2026-12-26T20:20Z started
