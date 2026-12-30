---
id: T2684
title: Desktop: a notice when the battery is low, and before the computer turns off
status: in-progress
owner: kit-coordinator
area: kit
created: 2026-12-30
updated: 2026-12-30T02:00Z
blocked: waiting for the owner's answer
waiting: the owner
parent: T2671
preview: canvas kit/t2684-battery-notice: Low battery; Low battery, time not known; Battery nearly empty, A: a banner; Battery nearly empty, time not known; Battery nearly empty, B: a question in the middle; Battery nearly empty over a full-screen window; Low battery on the locked screen
---

## Goal

The computer turns itself off cleanly before its battery is empty (T2671). The desktop says so in time: once when the charge is low, at 10 % or 15 minutes, and once more, more urgently, at 5 %.

The charge at which it turns off is read from the base, and is not written into the sentence by hand.

## Choice

When the battery is almost empty, how should the desktop tell you?

The computer will turn itself off cleanly before its battery is empty. You are told twice: a quiet notice when the charge is low (10 %, or 15 minutes left), and this second one at 5 %. Open Preview on this task shows all of them, also over a full-screen window and on the locked screen.

- A is a red banner in the corner. It stays until you close it or connect the charger, and leaves the keyboard to what you are typing.
- B is a dialog in the middle. It is hard to miss, but it interrupts what you type and has to be closed with OK.

Both say: \"Connect the charger now. The computer turns off in about 4 minutes.\"

1. A: a red banner in the corner
2. B: a dialog in the middle

Lean: 1

## Thread

- 2026-12-30T01:56Z agent, iteration 1: the first look at the low battery warnings
  - Low battery: a notice that stays until closed, with a plain battery sign. Nearly empty: in A the same notice in red, in B a question in the middle of the screen.
  - Also: over a full-screen window, on the locked screen (a picture of the look only), and with no time given.
  - your turn: the words, and A or B
- 2026-12-30T01:59Z agent, iteration 2: the words now say when the computer turns off
  - The notices read in how many minutes it turns off, or, where that is not known, how much is left and at which charge it turns off. B's title is in title case like other dialogs, and there is a new picture of the nearly empty notice with no time given.

## Done when

- [ ] One notice when the charge turns low and one at 5 %, each once until the computer was charged again; none on mains power
- [ ] It says when the computer turns itself off, and goes by itself once the charger is in
- [ ] It is heard with the screen reader, and seen over a full-screen window and on the locked screen
- [ ] The owner has seen the words and the look

## Log

- 2026-12-30T01:46Z started
- 2026-12-30T01:56Z preview: canvas kit/t2684-battery-notice: Low battery; Low battery, time not known; Battery nearly empty, A: a banner; Battery nearly empty, B: a question in the middle; Battery nearly empty over a full-screen window; Low battery on the locked screen
- 2026-12-30T01:56Z Design built on kit/t2684-battery-notice: the rule for which notice stands (unit tests), its words in all languages, two looks for the nearly empty battery, canvas entries under Desktop/Battery Warning. Checked: tsc, tests of shell-notices, lock and components, pictures in 8 languages. Not wired to the base's service; no large text setting exists, so no picture of one.
- 2026-12-30T01:57Z Commit 833a095988 (signed) pushed; preview and iteration 1 posted. The iteration ends with a 'your turn' line, so the task is in the owner's inbox.
- 2026-12-30T01:58Z Coordinator: the look is right for A and B. Words change to say when the computer turns off (the base is asked for minutes until off_percent), and B's title goes to title case.
- 2026-12-30T01:59Z preview: canvas kit/t2684-battery-notice: Low battery; Low battery, time not known; Battery nearly empty, A: a banner; Battery nearly empty, time not known; Battery nearly empty, B: a question in the middle; Battery nearly empty over a full-screen window; Low battery on the locked screen
- 2026-12-30T01:59Z Iteration 2 posted: the words say when the computer turns off, in all languages; B's title in title case. All pictures looked at in eight languages, no cut words. The second piece needs the base's minutes to mean minutes until off_percent.
- 2026-12-30T02:00Z asked: When the battery is almost empty, how should the desktop tell you? The computer will turn itself off cleanly before its battery is empty. You are told twice: a quiet notice when the charge is low (10 %, or 15 minutes left), and this second one at 5 %. Open Preview on this task shows all of them, also over a full-screen window and on the locked screen. - A is a red banner in the corner. It stays until you close it or connect the charger, and leaves the keyboard to what you are typing. - B is a dialog in the middle. It is hard to miss, but it interrupts what you type and has to be closed with OK. Both say: \"Connect the charger now. The computer turns off in about 4 minutes.\" (1: A: a red banner in the corner; 2: B: a dialog in the middle)
