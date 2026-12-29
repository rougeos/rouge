---
id: T2414
title: First start of an app: the dialog can be answered with a screen reader
status: in-progress
owner: t2414-reader-press
area: kit
created: 2026-12-28
updated: 2026-12-28T23:18Z
parent: T1733
---

## Goal

When an app starts for the first time, one dialog says what it asks for, and the person allows it or not (T1734). A press on it counts only when our compositor saw it begin: the pointer or a key.

A person who uses a screen reader or another aid presses through that aid. Such a press never passes the compositor, so today it does not count, and that person could not open any app from the store.

What has to be found is a way that counts such a press and still lets no program answer in the person's place. A plan of one page first, with what the base has to give; then the build, and both outside readings before it lands.

It holds up an image for people, not tonight's development image.

## Done when

- [ ] With the screen reader on, a person hears the dialog, changes a switch, and opens or does not open the app
- [x] A program that is not the person's aid cannot answer the dialog, shown by a check that is red with the rule taken out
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
- 2026-12-28T17:58Z The question's check passes on kit/t2414-heard (3d49ceea1) on both architectures: 34 lines, gh-52347709536 (arm64) and gh-52347738450 (x86_64). Each of six faults put back is red in the lines named for it, and in no other.
  - Both outside readings have started. It lands with or after the pin that has T2430.
- 2026-12-28T18:18Z What is heard on the card and the notice, after both readings: pushed as 0f2b8d1a5 and f2bb18529. Another sentence where no key leads to the question, the app's own words last, the notice with its own description, an answer that was not saved and the note are heard. The proof is running.
- 2026-12-28T18:56Z Handed in for the build after next: kit/t2414-heard at 34382fe59. What is heard on the card and the notice, and the keyboard's check on a card that nobody has pressed.
  - Clean on both architectures: gh-52360166231 (arm64), gh-52360188176 (x86_64), questions 39, shell-menus 30, description 11. Types: gh-52359087338.
  - With Orca 50.3: gh-52359105294 passes.
- 2026-12-28T18:57Z The words of T2414 for the owner to hear, in English. Only the last row's old sentence is drawn too; the others are heard only.
  - "Go to it with Tab, then press Space." On the question, when a screen reader's own command presses a button or moves the focus, and the question has the keyboard.
  - "Only a click answers this." The same, on a question that nobody asked for and on the notice, before it is clicked.
  - "This app can use your files the next time you open it." On the question about an app that is open already, while its files are on. Drawn there as "Mail can use your files the next time you open it."
  - "The app calls itself Mail." The last sentence on the question, and on a notice for which the app gave no reason.
  - "Allow the Microphone?" The notice's name. Drawn there as "Mail wants to record sound with the microphone".
  - "An app wants to record sound with the microphone." On the notice, after what there is to warn of.
  - "The app's own words, its name and its reason: Mail. For calls" The last sentence on a notice for which the app gave a reason.
  - Now "Not saved. Try again.", drawn and heard first on the question and the notice when an answer was not saved. Proposed beside it: "It may not have been saved. Try again.", since it is not always known.
- 2026-12-28T19:52Z Handed in for the 66th: kit/t2414-landing d778daca58, on the 65th's joint branch (1c167502b).
  - Questions 40, shell-menus 30 and description 11 passed on arm64 (gh-52369381039) and x86_64 (gh-52369408202); types, node tests and catalogs in gh-52369437883. The faults ran on the branch before the merge, not again on it.
- 2026-12-28T21:32Z On the 66th's joint tree (kit/joint-66) since 19:52Z, accepted by the coordinator. Nothing is left to do here from my side until it is on main. The way to the question by a key is T2431, whose final round is running.
- 2026-12-28T22:49Z On main with the desktop's sixty-sixth build (a936014a4), 2026-12-28. What is left is what an image shows.
- 2026-12-28T22:53Z Nothing is ticked yet.
  - Hearing the dialog and answering it is shown with Orca 50.3 on a hosted runner (gh-52333391931, gh-52359105294), with a stand-in for the start: a person on an image is still to come.
  - That a press of an aid answers nothing is checked (questions.what-an-aid-asks-answers-nothing), but I have no run where that line is red with the rule out. It goes with the key's next faults.
  - What the image needs is with the base's coordinator; I know of no agreement yet.
- 2026-12-28T23:18Z checked: A program that is not the person's aid cannot answer the dialog, shown by a check that is red with the rule taken out
- 2026-12-28T23:18Z The second item is ticked: questions.what-an-aid-asks-answers-nothing passes on both processors and is red with its rule out, on the private machine (20261228-230103-366c: 49 passed, the named line red with five others of an aid's, 49 again).
