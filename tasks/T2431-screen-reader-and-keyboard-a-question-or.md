---
id: T2431
title: Screen reader and keyboard: a question or a notification that comes by itself can be heard and reached
status: in-progress
owner: t2414-reader-press
area: kit
created: 2026-12-28
updated: 2026-12-29T04:31Z
blocked: Built; it reaches main with the desktop's 68th build. Item 1 waits for the owner's word on the words that are said and on the key, Control-Command-N; it comes with the day's report.
parent: T2414
---

## Goal

A question that nobody pressed for, and a notification in the corner, never take the keyboard, so that nobody answers one by accident.

A person who cannot see the screen hears nothing of them today, and no key leads to them. The same holds for a person who works by the keyboard alone.

It is a design for the owner, for later: no new round while the inbox is as full as it is.

## Done when

- [ ] A design put to the owner: what is said as such a question or notification comes, and the key that goes to it
- [x] Built and checked over the accessibility bus and by the keyboard alone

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
- 2026-12-28T20:04Z The key, its first round with the whole desktop (gh-52370415232, arm64): the question's five lines, the banners' three and the column's pass; questions 48, notices 49, column 35, launcher 56, shell-menus 30.
  - One line was red, questions.heard.once, as expected: the check pressed the card and not the window. With the check repaired it passes on kit/t2431-said (20261228-194251-fed0, still running its faults).
  - Running on the head 99b77adca6: arm64 and x86_64 gh-52374970764 gh-52375004127 , and with Orca gh-52375033025.
- 2026-12-28T20:08Z Point 1 with Orca (gh-52372988024, kit/t2431-said 0da0c66b81) passes. Orca says 'A question is waiting.' for a question that nobody asked for and for the microphone's notice, and 'Mail: Mia', then 'Mail: Ben', for two notifications. The keyboard stays with the window each time.
- 2026-12-28T20:31Z Point 1 handed in: the renderer's commit 82d648949 on our fork (kit/t2431-surface-says-live) for the next pin, the kit's half on kit/t2431-said 0da0c66b81.
  - arm64 gh-52371241816 and x86_64 gh-52371256717 pass, eight parts each. Faults 20261228-194251-fed0: 13 put in, all caught; 12 as named. The 13th turned one line more red than I had named, and runs again with both names (20261228-203042-bff5).
  - The commit's unit test is not compiled or run.
- 2026-12-28T20:31Z The key on kit/t2431-key 99b77adca6 passes on arm64 (gh-52374970764) and x86_64 (gh-52375004127): questions 49, notices 49, column 35, launcher 56, shell-menus 30.
  - With Orca (gh-52375033025): the key goes to the question, to the newest banner and to the column, each is read, and the key again or Escape gives the keyboard back.
  - Its 21 faults run as 20261228-203044-8701.
- 2026-12-28T21:05Z Point 1's last fault, only-what-comes-later, is red as named now, and the clean build green after it: 20261228-203042-bff5. With it all 13 are proven.
  - The key's faults so far (20261228-203044-8701): 17 of 21 read, 15 of them red as named.
  - behind-the-lock was not red: two things keep the key from doing anything while the screen is locked, and the fault took out one. It runs again with both out.
  - the-notice-takes-no-focus turned one line more red than named, since the notice then stays unanswered and the key goes to it again. It runs again with both lines named: 20261228-210523-fba2.
- 2026-12-28T21:16Z The key's faults, 20261228-203044-8701, read to the end. The entry before this one miscounted.
  - See the counts in the next lines: 21 put in, 19 red as they should be, and the two named there again in 20261228-210523-fba2.
  - The new pin (pin-2026-12-28f) has point 1. The key is merged with it on kit/t2431-key-pin 4686a2de4c, with a line for a surface that is off the screen before its second is over. Its last round runs: gh-52387172268, gh-52387205327, gh-52387236723, gh-52387267611, gh-52387297951, and two faults in 20261228-211621-7675.
- 2026-12-28T21:17Z What is said of a question that comes by itself is on the joint tree of the 66th build (0da0c66b81, pin-2026-12-28f). The key comes with the 67th.
- 2026-12-28T21:19Z The key's faults, counted right this time (the two entries before this one are wrong in it). 21 were put in; 18 were red as they should be in 20261228-203044-8701.
  - behind-the-lock and the-notice-takes-no-focus are red as named in 20261228-210523-fba2, and the clean build after them is green.
  - the-next-has-no-focus stayed green: the code it broke did nothing. As a banner is closed with the keyboard, the renderer moves the focus to its neighbor by itself. That code is taken out; the check stays, and other faults turn it red.
  - The key is merged with the 66th's joint tree and its pin (593ecf1bf9): kit/t2431-key 6fbdc1944b. The final round runs on it: gh-52387687295, gh-52387716472, gh-52387743153, gh-52387770337, gh-52387792161. The faults for a surface off the screen: 20261228-211621-7675.
- 2026-12-28T21:56Z The notices check with a screen reader took the accessibility bus from the parts after it in the same shard. The check's own buses have their files in a folder of their own now: kit/t2431-own-bus aab01c0363, a check alone. Proof runs: gh-52393938802 (arm64), gh-52393952686 (x86_64).
- 2026-12-28T22:16Z The first two proof runs of kit/t2431-own-bus tested nothing: my script stopped at its first step. Started again: gh-52396877366 (arm64), gh-52396886453 (x86_64).
- 2026-12-28T22:49Z On main with the desktop's sixty-sixth build (a936014a4), 2026-12-28.
- 2026-12-28T22:53Z The notices check's bus is proven on both processors: gh-52396877366 (arm64), gh-52396886453 (x86_64). The parts notices, dock, questions and section, after one another in one session.
  - With the check as it was: three red, the dock's, the questions' and the section's, as in the workflow. With the repair, twice: 164 passed, none red.
  - It is on main with the 66th.
- 2026-12-28T23:22Z The key Control-Command-N is in the 68th's joint tree (kit/t2431-key 83e154eb3e).
  - It gives the keyboard to the system's question or to the newest banner, opens the column where neither is there, and gives the keyboard back when pressed again.
  - Passed on it: types and node tests gh-52405578011, the compositor gh-52405604753 (arm64) and gh-52405628868 (x86_64). The desktop's eight parts run on the head before the last merge (gh-52403591016, gh-52403616858).
  - The words that name the key, and whether a question shows it in small text, are with the coordinator for the owner.
- 2026-12-28T23:24Z Read by the coordinator and in the 68th's joint tree (kit/joint-68).
- 2026-12-28T23:33Z checked: Built and checked over the accessibility bus and by the keyboard alone
- 2026-12-28T23:33Z The second item is ticked: the desktop's eight parts pass with the key on both processors, 325 checks each (gh-52403591016 arm64, gh-52403616858 x86_64, on 941a3fa7b2, the head before the last merge). Not tried on an image, nor on macOS.
- 2026-12-29T01:13Z Nothing is left to build here: the key is in the sixty-eighth's branch (kit/joint-68). Item 1 waits for the owner's word on the words and the small text, which kit-coordinator has. I work on T2422 (a check of the dock) meanwhile.
- 2026-12-29T02:53Z blocked: Built, and on main with the desktop's 68th build. Item 1 waits for the owner's word on the words that are said and on the key, Control-Command-N; it comes with the day's report.
- 2026-12-29T02:53Z blocked: Built; it reaches main with the desktop's 68th build. Item 1 waits for the owner's word on the words that are said and on the key, Control-Command-N; it comes with the day's report.
- 2026-12-29T04:31Z Nobody works on it at the moment: what is left waits for the owner, an image or a later build, and the coordinator holds it.
