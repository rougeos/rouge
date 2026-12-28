---
id: T2380
title: Desktop: the question that wants an administrator's password
status: in-progress
owner: t1922-typing-build
area: kit
created: 2026-12-28
updated: 2026-12-28T22:47Z
parent: T878
---

## Goal

Some things need an administrator: a restart while somebody else is signed in, forgetting another person's Wi-Fi network or Bluetooth device, or showing one's own app data.

The desktop asks for it. An administrator types their password at the screen, the account service checks it, and the program that asked hears yes or no.

The lines between the compositor and the account service are agreed with the base system (T878). This is the desktop's half: the look, with the owner, and the compositor's part.

It is built after the change between two people (T2315), on the same connection. Until then a restart with somebody else signed in stays a notice with one button (T2200).

## Done when

- [ ] The owner has seen the question for a restart, a forgotten network and an app's data, and said that the look is right
- [ ] Built in the compositor against a stand-in for the account service: every answer and every ending of the agreed lines, each seen red once
- [ ] No program of the desktop and no app gets a letter of the password, and none can answer or draw over the question
- [ ] Tried on an image with the real account service

## Log

- 2026-12-28T22:32Z assigned: t1922-typing-build
- 2026-12-28T22:36Z started: Planning. The lines with the account service are final. The plan went to kit-coordinator by message: who draws and who reads the keys, every way it can end, the limits, the stand-in, five pieces. No code yet.
- 2026-12-28T22:37Z The plan is accepted by the coordinator; five pieces, for the 68th build at the earliest.
  - The compositor alone reads the password, as at the lock, and the lock's program draws the question. No new program, and no app and no program of the desktop hears a letter.
  - Until the last piece the account service is told that the desktop does not know the question yet, so each piece can land alone.
- 2026-12-28T22:47Z The plan is accepted. Piece 1 is on kit/t2380-words 327badeec6: the words of the question and what follows from each, nothing shown yet, and the service still told version 1.
  - gh-52401736424: unit tests, clippy, four steps.
  - gh-52401760309: ten faults put back, each to be seen red.
  - Both run now.
