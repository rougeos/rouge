---
id: T2719
title: A question when an app waits for other devices at home, and its switch in Settings
status: in-progress
owner: kit-coordinator
area: kit
created: 2026-12-30
updated: 2026-12-30T23:54Z
blocked: Waiting for T2725: the base has to tell the desktop that an app waits for another device.
---

## Goal

When an app seems to wait for another device at home, the person is asked once for that app, and the answer is kept. Example: a phone that joins a game hosted on the computer.

The base side is T2334, with the word "reached" in the interface of the answers. Until the desktop asks, nothing at home reaches an app.

With UDP, which many games use, the service cannot tell that an app waits. There the switch in Settings is the way, so the switch is part of this.

## Done when

- [ ] The owner has seen the question and the switch, and said they are right
- [ ] An app is asked about once, a no is kept, and nothing is reachable while the question is open
- [ ] The answer can be changed in Settings, in the app's own page

## Log

- 2026-12-30T05:04Z started
- 2026-12-30T05:08Z Settings can now read and save the answer about devices at home (commit 511d66b7d2 on kit/t2719-reached; it applies to main by itself).
  - An app that was never asked reads as unanswered and a first answer is kept, against the stand-in service. Tests seen red without the word; 41 pass with it, and Settings' 26 permission tests.
  - Nothing else draws the new word unasked.
- 2026-12-30T05:08Z The base does not yet tell the desktop that an app waits, so the question cannot be built.
  - The service for devices at home looks only at apps that already have a yes, and ends when there is none.
  - The questions' service can raise a question for one word only from microphone recordings; it has no call for this word.
  - Needed from OS: notice a waiting app with no answer, and have the questions' service put a question of the kind alone for reached, and take it back when the app stops waiting.
- 2026-12-30T05:08Z blocked: Needs OS: a way for the base to tell the desktop that an app waits for devices at home. The word for Settings is pushed.
- 2026-12-30T05:09Z The word 'reached' has joined the 79th build. The question waits for T2725 (the base notices an app that waits). The switch in Settings goes ahead alone (T498).
- 2026-12-30T05:09Z blocked: Waiting for T2725: the base has to tell the desktop that an app waits for another device.
- 2026-12-30T05:13Z Looked at the switch on a game's page in Settings, drawn by Apps (T498), in light and dark. Its words change before the owner sees it: a yes holds on every network that the computer joins, not only at home.
- 2026-12-30T06:52Z The first step is on main with the 79th build (1aee2b5fa9): Settings can read and save the answer. Left: the question, and the owner's look at both.
- 2026-12-30T23:54Z Correction from the base (T2820): a yes covers TCP only, ports 1024 and up. A game hosted over UDP is NOT reached, also with a yes, and other devices do not find it by name.
  - So the goal's sentence that the switch in Settings is the way for UDP games does not hold. Neither the question nor Settings may speak of such games or promise them.
  - True words for Settings today: "Apps that use the internet can find and connect to devices on your network." There is no switch for that direction.
