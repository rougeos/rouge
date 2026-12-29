---
id: T2511
title: Typing: an app started on a busy computer is offered Chinese and Korean too
status: done
owner: t1922-typing-build
area: kit
created: 2026-12-29
updated: 2026-12-29T06:03Z
parent: T1922
---

## Goal

For a person who has added a typing method, the desktop reads what an app is built with as the app connects, and only then offers it text input. It waits 100 ms for that at most.

On a busy computer the reading can take longer. The app then gets no typing method for as long as it runs, and a person who writes Chinese or Korean has to start it again without being told why.

Seen once on a hosted runner (T1394, `kit/t1394-slices`), and again with every reading held up for 300 ms.

Only the app itself waits, before it is let in, so a longer limit costs nobody else anything. The coordinator's lean: one second for this first reading alone; the window's first configure keeps its 100 ms.

## Done when

- [x] An app that connects while its reading takes up to one second is offered text input all the same, with a check that is red with today's limit
- [x] An app whose reading never ends still starts, after the limit, and holds up nobody but itself
- [x] What the longer wait costs an app's start is measured, on an idle computer and on a busy one

## Log

- 2026-12-29T02:01Z The first runs are going: arm64 gh-52429725756, x86_64 gh-52429746734.
  - Each has the unit tests, clippy twice and five steps.
  - Then it measures an app's start on an idle computer and with 4 and 16 busy programs a core, and puts back two faults: today's limit, and no end to the wait.
- 2026-12-29T02:01Z started
- 2026-12-29T02:01Z The wait for an app's first reading is one second now, on `kit/t2511-busy-start` 30c5f16a88. The window's first configure keeps its 100 ms.
- 2026-12-29T02:32Z The x86_64 job (gh-52429746734) waited 20 minutes for a machine, from 02:01Z to 02:22Z. It runs now.
- 2026-12-29T02:35Z checked: An app that connects while its reading takes up to one second is offered text input all the same, with a check that is red with today's limit
- 2026-12-29T02:35Z checked: An app whose reading never ends still starts, after the limit, and holds up nobody but itself
- 2026-12-29T02:35Z checked: What the longer wait costs an app's start is measured, on an idle computer and on a busy one
- 2026-12-29T02:35Z Ready to land: `kit/t2511-busy-start` a5cfaca4e1.
  - Green on arm64 (gh-52429725756) and x86_64 (gh-52429746734), at 30c5f16a88: 666 unit tests, clippy twice, and the steps text_offer, text_input, typing, switching and pinyin. What came after is a comment and the step's measured time.
  - Both faults put back were seen on both: today's limit, and a wait with no end.
  - What it costs an app's start, 60 starts each time, by its first answer:
  - Idle: 3 ms without a method added and 4 with one on arm64, 2 and 3 on x86_64.
  - 16 busy programs a core: 62 and 54 ms on arm64, 39 and 61 on x86_64. The runs differ by more than the reading takes.
  - The reading itself took 0.18 ms at most in all of them. So busy processors alone did not bring the fault about here. Only a reading that is held up waits longer, a second at most.
- 2026-12-29T02:36Z Read whole by the coordinator, right (branch head a5cfaca4e1). For the desktop's 69th build.
- 2026-12-29T02:36Z What held the reading up on the hosted runner, the one time it was seen, is not known. The check brings it about by the test's own order, which makes each reading take longer.
- 2026-12-29T02:51Z A correction: the stop on the hosted runner was not a slow reading of the app.
  - By the code, the step `pinyin` gave its list of methods by a test order, while the compositor also read the list from the home folder of the person who runs the check. When that came later, the list was empty again and the app was offered nothing.
  - The steps `pinyin` and `word_list` have their list in a folder of their own now: `kit/t2511-own-list` e6773dc841.
  - Both are green with the list read 0.7 s late, and their old form is red with it (gh-52434649366, arm64).
  - The very stop that was seen is not brought about yet. A closer look is running (gh-52436069263).
  - The longer wait on `kit/t2511-busy-start` stays right by itself. No case of it is known but the one that the test brings about.
- 2026-12-29T02:54Z The very stop is shown: with the list read 41 to 44 ms late the step as it was stops at the same line, four times of four (gh-52436069263).
  - With 40 ms and less it is green, and with more it fails elsewhere. The steps' own lists, which take this away, are in the 69th's joint tree.
  - That this was the cause on the two hosted runs is an inference.
- 2026-12-29T03:15Z Confirmed on a hosted runner: in the very stop the compositor's log says that the app was let in with no method added (gh-52434389969, a trial of T1394's agent).
  - So the empty list was the cause there, and the steps' own lists are the repair.
- 2026-12-29T04:31Z In the desktop's 69th build (kit/joint-69), which is being tested whole. It waits for that landing.
- 2026-12-29T06:03Z done

## Result

An app that is started on a busy computer is offered Chinese and Korean too. On main in 74d797e860.
