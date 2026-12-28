---
id: T2414
title: First start of an app: the dialog can be answered with a screen reader
status: in-progress
owner: t2414-reader-press
area: kit
created: 2026-12-28
updated: 2026-12-28T17:31Z
parent: T1733
---

## Goal

When an app starts for the first time, one dialog says what it asks for, and the person allows it or not (T1734). A press on it counts only when our compositor saw it begin: the pointer or a key.

A person who uses a screen reader or another aid presses through that aid. Such a press never passes the compositor, so today it does not count, and that person could not open any app from the store.

What has to be found is a way that counts such a press and still lets no program answer in the person's place. A plan of one page first, with what the base has to give; then the build, and both outside readings before it lands.

It holds up an image for people, not tonight's development image.

## Done when

- [ ] With the screen reader on, a person hears the dialog, changes a switch, and opens or does not open the app
- [ ] A program that is not the person's aid cannot answer the dialog, shown by a check that is red with the rule taken out
- [ ] The base's coordinator has agreed to what the image needs for it

## Log

- 2026-12-28T15:40Z assigned: t2414-reader-press
- 2026-12-28T15:41Z started
- 2026-12-28T15:42Z Taken over from T2379: a person with a screen reader or a switch answers with no pointer and no keyboard of their own; an app's own press cannot answer, shown by a check; tried with a real screen reader on an image.
- 2026-12-28T15:43Z Reading for the plan: the question's rules, how a key reaches a program, and what the image has for a screen reader.
- 2026-12-28T16:08Z The keyboard and the dialog, second trial on a hosted runner (gh-52333391931): what a screen reader is told and says as the dialog comes and at each key, and which keys it asks for in each of its modes. A repair of the presses' time is in the 64th.
- 2026-12-28T16:20Z Kit coordinator: a repair of the presses' time is in the 64th build.
- 2026-12-28T16:25Z The second trial (gh-52333391931, all its checks pass): with a screen reader on, the dialog is answered with Tab, Space and Return in each of six modes of the reader.
  - To be heard, the dialog needs its surface to tell that it has the keyboard, and the app's name in what is read. The plan is with the coordinator.
- 2026-12-28T16:26Z Kit coordinator: the plan is accepted. With a screen reader the dialog is answered by its ordinary keys; what is built now is that it is heard (T2430 for all of the desktop's surfaces).
- 2026-12-28T16:51Z The dialog is written on kit/t2414-heard (f621e7cd7), and its proof runs.
  - A screen reader is told whose question it is, what there is to warn of first, and each control as it gets the keyboard. A press of the reader's own answers nothing and says: Go to it with Tab, then press Space.
  - Heard with Orca 50.3 in a trial on the private machine; what it left out then (the warnings) is in the description now.
- 2026-12-28T17:17Z On main with the 64th build (642944739). A repair of the presses' time. Left: hearing and reaching the dialog with a screen reader.
- 2026-12-28T17:31Z Main (the 64th) is merged, and the coordinator's first reading is answered on kit/t2414-heard (3d49ceea1).
  - What is heard now, a sentence each: what there is to warn of, what is known of the app, then "The app calls itself NAME.", and the note about files.
  - Heard with Orca 50.3 (gh-52345590126, on the head before this order): whose question it is, the warnings, each control at Tab, and which key to press. Running on the new head: the check on both architectures, its faults, and Orca again.
