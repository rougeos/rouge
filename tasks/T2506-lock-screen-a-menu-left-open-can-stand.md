---
id: T2506
title: Lock screen: a menu left open can stand in the first picture after a rest
status: done
owner: kit-coordinator
area: kit
created: 2026-12-29
updated: 2026-12-30T05:33Z
parent: T2219
---

## Goal

A menu of the locked screen's bar that is open when nobody sees the screen any more can be in the first picture seen afterwards. A person would see it at a wake.

Seen on a hosted runner in trials of the step alone under load (gh-52418441826, gh-52420517554): the whole Power menu, or a faded one, stood in the first frame after the return in 5 of 40 rounds. It was gone at once afterwards.

The check lock.no-menu-as-it-is-seen-again catches only some of these. It counts near-white pixels and lets up to 20 pass, and the menu's gray counted as 10 with all of it on screen.

Not found yet: why. A likely line of search is that the menu leaves with its exit animation, which gets no frame while the screen is not seen, so that it stays at or near its first frame.

## Done when

- [x] The first picture after a rest never has a menu, over at least 40 rounds under load
- [x] The check fails on such a picture, seen with the fault put back

## Log

- 2026-12-29T01:19Z assigned: t2424-accounts-reset
- 2026-12-29T01:21Z started
- 2026-12-29T01:21Z Cause, read in the code: as the screen rests the compositor first says {"menu":"closed"} and only then that the screen rests. The lock program closes its menu on the first by itself, so with the standard exit, which gets no frame while nobody sees the screen. The bar going away at rest does not take a menu that is already leaving.
- 2026-12-29T01:23Z Repair on kit/T2506-lock-menu (678b2d6ef5): as the screen rests the compositor forgets the menu without the word; the program takes it off with its bar at once. The check now holds the whole first picture against one with nothing opened, and asks the same of the question before a restart. Trial of 40 rounds with and without the repair running (gh-52424698097).
- 2026-12-29T02:02Z If the job is cut off at its limit, the rounds are split into two jobs of 20 each (agreed with the coordinator).
- 2026-12-29T02:25Z gh-52424698097, gh-52430365884, gh-52430386355: comparing the whole first picture pixel by pixel, the whole menu is in it in about half of the rounds, with or without the two repairs tried (no menu-closed word at rest; a state at rest landing without motion). So the cause written above is not the main one. Branch kit/T2506-lock-menu is not to be joined. Not yet known: why the picture handed over at rest still has the menu.
- 2026-12-29T02:26Z The first repair is withdrawn: over the whole screen the menu is in the first picture as often with it as without. The cause is not known yet; one job is to say what the program drew and when. For the desktop's 69th build or later.
- 2026-12-29T02:39Z gh-52433164622: without CPU load the first picture is clean in 20 of 20; the failures need load. A bad first picture shows the screen at rest (no clock) with the whole menu still on it, so the frame handed over at rest holds both. Looks like the renderer (its holder of the pin takes it from here through the coordinator); not proven. The two repairs on kit/T2506-lock-menu do not help and are not to be joined.
- 2026-12-29T02:41Z The diagnosis (gh-52433164622): without load none of 20 rounds is bad, with every processor busy about half are. In a bad one the first picture has the new screen, at rest and without the clock, and the old menu over it. So it is the picture the renderer hands over, and not the program's order of things. Neither trial repair helps; both are given up. The next step is the smallest case without the lock: a shell surface that removes a parent with an open menu and hands over its picture.
- 2026-12-29T02:41Z assigned: t614-notch-title
- 2026-12-29T02:41Z started
- 2026-12-29T02:42Z Given up on the branch kit/T2506-lock-menu; the coordinator gave the task's next step (the smallest case in the renderer) to the holder of the pin.
- 2026-12-29T02:43Z Read in t2424's bad pictures: the menu is not whole in them. It has about 95% of its opacity in each of the five (its gray 201 to 203 where open is 211 and nothing is 35), so it is the first step of its exit, held there. That is not an old picture under a new one: the exit is in the picture that the program hands over.
- 2026-12-29T02:46Z Working on kit/t2506-rest, on the renderer's new pin. Its first commit is the stricter check from the branch that was given up: the whole first picture, and the question's, held against one with nothing opened.
  - One marked trial runs (gh-52435668495): what the program, the backend and the compositor do around a rest, first with an exit of 8 seconds and no load, then with the real exit under load.
  - The slow exit is there because a menu that leaves by its exit then shows each time, and not only under load.
- 2026-12-29T02:47Z From five bad pictures measured: the menu that stays is not a whole one, it stands at about 95% of its opacity. That is the first step of its way out, standing still, and not an old picture used again. Why a way out plays at all, where the menu should go at once with its bar, is being looked for (kit/t2506-rest, gh-52435668495).
- 2026-12-29T03:08Z Cause found (gh-52435668495, what program and backend did around each rest).
  - The menu does go at once with its bar when both come in one batch. That is each round without load, and each good round under load that I read.
  - In the bad rounds read, the menu closes by itself first and the rest comes one frame later. Its exit has begun by then, and what already leaves goes on leaving. The surface gets no further frame, so the exit stands at its first step.
  - So it is no old picture and no fault of the renderer. Anything that still moves as the screen comes to rest would stand half way in the same manner.
  - Repair being made: the state at rest lands all that moves, also what an earlier change set going. The renderer has that already (Tx::settle); the framework offers no way to ask for it.
  - Not known yet: what closes the menu first when the compositor is made not to say so.
- 2026-12-29T03:15Z Repair on kit/t2506-rest, joined with kit/joint-69.
  - New in the framework: atRest(fn). It lands what fn changes and all that moves already, what was leaving gone, in everything the program draws. One new op, rs, so the interface's step moves.
  - The lock sets a state at rest with it, but not while a question for an administrator stands over the open desktop, or goes.
  - New checks: lock.no-closing-menu-as-it-is-seen-again (a menu closed 30, 70 and 110 ms before the rest), unseen-exit.rest, and a unit test of the batch.
  - Proving, with 40 rounds under load and the fault put back: gh-52439513881.
- 2026-12-29T03:22Z The coordinator agreed to `atRest(fn)` (#18066), with conditions, all in the branch's next commit:
  - which of the two to use when stands beside `instantly` in the code and in protocol.md; the change's entry says it is for the desktop's own surfaces that are covered or put to rest; a case that is no menu is checked twice: a plain box on its way out (`unseen-exit.rest`) and the lock's question before a restart (`lock.no-closing-question-as-it-is-seen-again`).
  - Not known, and left so: what closes the menu first under load when the compositor is made not to say that it closed. The repair does not depend on it.
- 2026-12-29T04:17Z The proving job, gh-52439513881 (arm64, on `c238b0d1d9`), read:
  - Under load, the menu open as the screen rests: 40 of 40 rounds with no pixel that differs from the same return with nothing opened.
  - The parts `lock` (42) and `unseen-exit` (6) are green, the core's tests too.
  - With the fault put back: 11 of 14 loaded rounds show the menu, and both new checks are red (`lock.no-closing-menu-as-it-is-seen-again`, about 3,000 of the points compared differ; `unseen-exit.rest`).
  - Without load the older check, `lock.no-menu-as-it-is-seen-again`, stays green with the fault in: the new one is what catches it.
  - The interface's list is written (one operation more, the number stays 1.0). Next: the last head on both processors.
- 2026-12-29T04:17Z checked: The first picture after a rest never has a menu, over at least 40 rounds under load
- 2026-12-29T04:17Z checked: The check fails on such a picture, seen with the fault put back
- 2026-12-29T04:18Z The head to prove is `948565c706`: the interface's list written, and kit/joint-69 of 04:16Z joined, because it changes the lock's field (T2509). No file is changed by both.
  - Four hosted jobs, two on each processor:
  - gh-52447578999 (arm64) and gh-52447612731 (x86_64): the core's and the backend's tests, clippy, the interface, six parts of motion and exits.
  - gh-52447596426 (arm64) and gh-52447627705 (x86_64): nine parts of the lock, questions and surfaces, and 40 rounds under load.
- 2026-12-29T04:24Z The piece is with the coordinator now: its author's session has ended, its runs go on, and the coordinator reads their results.
- 2026-12-29T06:08Z In the desktop's 70th build (kit/joint-70). Nothing is asked of its author; it waits for that build's whole runs.
- 2026-12-29T06:12Z assigned: kit-coordinator
- 2026-12-30T05:33Z done

## Result

The locked screen comes to rest with no menu half closed. On main with the 70th build (46875d7e5d).
