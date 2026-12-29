---
id: T2380
title: Desktop: the question that wants an administrator's password
status: in-progress
owner: t1922-typing-build
area: kit
created: 2026-12-28
updated: 2026-12-28T23:54Z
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
- 2026-12-28T22:58Z Piece 1 on hosted machines: 634 unit tests and both clippy runs green; the step `administrator` stopped at its own lock order, which lacked the press on the menu. Repaired (64ca07d666), both jobs run again: gh-52403912716, gh-52403924319. Piece 2 compiles on a hosted machine now (gh-52403224573).
- 2026-12-28T23:17Z Piece 1 (the words, \`kit/t2380-words\` de4d90562a): green, 634 unit tests, both clippy runs, the steps administrator, between_people, greeter and lock_password (gh-52403912716), and each of its ten faults is seen (gh-52403924319).
  - The lock's other steps run on it alone now (gh-52406142205). Then it is handed in.
  - Pieces 2 and 3 (what is typed, and the question over the desktop) and the first draft of piece 4 (its drawing) are on \`kit/t2380-keys\`, and their first whole runs are going.
  - Found while drawing: the compositor looked for the question's surface under a name that the real program does not have. Repaired, and the stand-in in the step now has the real name.
- 2026-12-28T23:29Z Piece 1, the words, is handed in: `kit/t2380-words` a9c33015ce.
  - The lock's other steps found one red, in `lock_check`: it sent an answer of 300 bytes as too long, and a line may have 8 KiB now. The check sends more than that (gh-52407528566, green; red with the limit raised).
  - Pieces 2 to 4 are written, on `kit/t2380-keys`. The drawing's 13 faults are all seen (gh-52408082491). The step for the question on the screen was red in one line, by its own fault, and runs again with 20 faults.
- 2026-12-28T23:31Z The words between the compositor and the account service are read by the coordinator and in the 68th's joint tree. Nothing can show a question yet; one that comes is declined.
- 2026-12-28T23:54Z Pieces 2 and 3 (`kit/t2380-keys`) are joined with the desktop's 68th, and not handed in yet.
  - 650 unit tests, both clippy runs and 25 steps of the headless check are green on arm64 (gh-52409686878, gh-52409707656).
  - The checks with the real program and 21 faults put back are running; both outside readings are under way.
