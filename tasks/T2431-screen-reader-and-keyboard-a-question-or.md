---
id: T2431
title: Screen reader and keyboard: a question or a notification that comes by itself can be heard and reached
status: in-progress
owner: t2414-reader-press
area: kit
created: 2026-12-28
updated: 2026-12-28T19:56Z
parent: T2414
---

## Goal

A question that nobody pressed for, and a notification in the corner, never take the keyboard, so that nobody answers one by accident.

A person who cannot see the screen hears nothing of them today, and no key leads to them. The same holds for a person who works by the keyboard alone.

It is a design for the owner, for later: no new round while the inbox is as full as it is.

## Done when

- [ ] A design put to the owner: what is said as such a question or notification comes, and the key that goes to it
- [ ] Built and checked over the accessibility bus and by the keyboard alone

## Log

- 2026-12-28T19:00Z started: Taken on the coordinator's word: a plan of one page first, before any code. It is read and tried now what a person with a screen reader hears when a question or a notification comes by itself.
- 2026-12-28T19:13Z Tried with Orca 50.3 what is heard today (gh-52363734968): nothing as a question or the microphone notice comes by itself, and of two notifications in a row only the second. The plan is with the coordinator.
- 2026-12-28T19:13Z Decided by the lead coordinator for tonight: Control-Command-N moves the keyboard to a question of the system's, or else to the newest notification; pressed again it goes back, and with nothing there it opens the notifications' column. The owner hears of it in the morning.
- 2026-12-28T19:14Z Decided by the lead coordinator (2026-12-28), for tonight: the key that goes to a question or a notification is Control-Command-N. The owner hears of it in the morning; it stays one line to change.
  - Why this one: it is of one family with Control-Command-Q, which locks, and nothing in the repository uses it. Command-N alone is New.
  - It goes to the question first, then to the newest notification. Pressed again it gives the keyboard back. With nothing there it opens the notifications' column.
  - Over a full-screen app, and while something holds the keyboard for itself, it does what Control-Escape does. A question that comes within half a second after the key does not take a press meant for a notification.
  - First, for itself: a question that comes is said once, and the first notification is heard as the second is.
- 2026-12-28T19:26Z What a surface comes with is now said once it has stood for a second, and once: one that goes sooner says nothing, and neither does one that goes to another display or a question that loses the keyboard (kit-coordinator, #16961). Pushed as 835e80163; its proof is running.
- 2026-12-28T19:43Z What a surface says as it comes (point 1): on kit/t2431-said, now with the joint branch of the 65th in it. Types, node tests and catalogs pass (gh-52370838026).
  - The first whole round on the new rule had one red line, questions.heard.once: the check pressed the window where the card lay over it. It presses beside the card now (9fresh head of the branch). Both processors and the faults run again.
  - The key (point 2) is written on kit/t2431-key: Control-Command-N in the compositor, the question, the banners and the column. First compositor build: 564 unit tests, 14 of 14 of the new step waiting_key, clippy (gh-52369112054). Types, node tests and catalogs pass (gh-52370815637). The program's own checks of it run now.
- 2026-12-28T19:45Z The key, the compositor's half with the column in it: gh-52370436113 passed (580 unit tests, 16 lines of the new step, clippy; arm64). The same on the head 99b77adca6 on x86_64 runs as gh-52371626425.
  - The head of kit/t2431-said is 0da0c66b81; the entry before this one has it with a word too many.
- 2026-12-28T19:56Z The compositor's half of the key passed on x86_64 as well, on the head 99b77adca6: gh-52371626425 (580 unit tests, 16 lines of the step, clippy).
