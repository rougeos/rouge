---
id: T2422
title: Desktop: say why an app was not opened when its first question could not be asked, and ask only after a press
status: in-progress
owner: kit-coordinator
area: kit
created: 2026-12-28
updated: 2026-12-29T06:12Z
parent: T1733
---

## Goal

At its first start an app from a store asks what it may do (T1733). Three ends of that start are not told to the person today: the app just does not open.

`flatpak run` says which it was by its exit status, and only before the app's first window. After that the status is the app's own.

- 193: the person closed the question. They know, so nothing is shown.
- 194: nobody could be asked. No question came on the screen within 10 seconds, or the desktop's program ended meanwhile.
- 195: the app was removed, updated or installed anew while its question stood.

Proposed words, for Kit's design to settle:

- 194: "NAME could not ask what it may do, so it was not opened. Open it again.", with an Open Again button. Nothing for a start without a press.
- 195: "NAME changed while you were asked about it, so it was not opened. Open it again."

A start without a press needs nothing here. The desktop starts every Flatpak app by its `flatpak run` line and never over the message bus, and that line already says not to ask.

The base's side is on its way (test G38). Nothing here holds the switch for the development image.

## Done when

- [x] After the desktop's program ends while an app's question stands, the question stands again with the next program
- [x] An app that changed while its question stood says so
- [x] Closing the question shows nothing more
- [ ] An app that comes back at a session's return shows no question by itself (the base's test G38 shows it on an image)

## Log

- 2026-12-28T15:38Z Taken by Kit. The second half (no question without a press) is written by the agent of T1733 and read here; the first (what the person is told) goes with T2414, once the 63rd build is on main.
- 2026-12-28T15:40Z assigned: t2414-reader-press
- 2026-12-28T15:41Z started
- 2026-12-28T15:43Z Read how a failed start is told today (the dock's mark and its menu). Where the two sentences are read is proposed to the coordinator; nothing is built yet.
- 2026-12-28T15:44Z reworded the goal; it was:
  - At its first start an app from a store asks what it may do (T1733). Three ends of that start are not told to the person today: the app just does not open.
  - `flatpak run` says which it was by its exit status, and only before the app's first window. After that the status is the app's own.
  - 193: the person closed the question. They know, so nothing is shown.
  - 194: nobody could be asked. No question came on the screen within 10 seconds, or the desktop's program ended meanwhile.
  - 195: the app was removed, updated or installed anew while its question stood.
  - Proposed words, for Kit's design to settle:
  - 194: "NAME could not ask what it may do, so it was not opened. Open it again.", with an Open Again button. Nothing for a start without a press.
  - 195: "NAME changed while you were asked about it, so it was not opened. Open it again."
  - The second part is a start without a press. When a session comes back, its apps are told not to ask. An app that is started by the message bus gets no such word, so its question can come up by itself.
  - The smallest repair found is in `kit/crates/core/src/apps.rs`, in `reach`: a start without a press, of an app that is not running and whose line is `flatpak run`, goes by that line and not by the bus.
  - The base's side is on its way (test G38). Nothing here holds the switch for the development image.
- 2026-12-28T15:44Z reworded item 4 of 'Done when'; it was: An app that comes back at a session's return shows no question by itself, also when the bus could start it
- 2026-12-28T15:45Z The second half needs no code: the desktop has never started a Flatpak app over the message bus since 1ce391b4a, so a start without a press goes by the line that says not to ask. The base's test on an image (G38) checks it.
- 2026-12-28T15:48Z Built on kit/t2414-reader-press (acfae587f): the dock says why an app was not opened when nobody could be asked (194) or the app was changed meanwhile (195), and nothing where the person closed the question (193).
  - Node tests pass, and four faults put back each turned their test red. A hosted job (gh-52329603705) runs the dock's check with four faults.
  - Where the desktop's program ends while a question stands, the start goes on waiting and the question is drawn again, so nothing has to be told then (agreed with the coordinator).
- 2026-12-28T16:01Z Job gh-52329603705: types, node tests, catalogs and both builds pass, and 42 checks of the dock; one new check was red, dock.nobody-could-be-asked. The check's own fault: it used the press of the check before it, whose launch is over 1.2 s after it there. Each case now has a press of its own (c50d9f1ac); the same job runs again with its four faults, gh-52331945418.
- 2026-12-28T16:21Z gh-52331945418: clean 43 of 43 in the dock's part, and each of the four faults had its one red line. One of them was red for another reason, though: the check had pressed just as the launch before it ended, and no start came of it. So the check is written anew (each app is marked or at rest before its press), a fault now counts only where the app was opening, and the job runs again: gh-52335773886.
- 2026-12-28T16:38Z gh-52335773886 on e2da35475: passed, last line PASS: 0 failed.
  - Clean: 13, 20 and 16 node tests; dock 43 of 43, system-menu-key 12 of 12.
  - Four faults, each with only its own line red, and each with the app seen opening first: closed-is-told, nobody-asked-says-less, changed-says-less, no-mark. Clean again 43 of 43.
  - Not verified: a real flatpak run on an image. The translations are drafts.
- 2026-12-28T16:39Z Kit coordinator: the first half is accepted and in the 64th build.
- 2026-12-28T17:17Z On main with the 64th build (642944739). The first half. Left: what is said when the desktop's program ends while a question stands.
- 2026-12-28T18:57Z The second half goes with T2414's landing branch, in the 66th build.
- 2026-12-28T19:00Z Begun: a check that a question stands again when the desktop's program ends under it, and that the next program takes the answer (kit/t2414-heard a5ef7aa60). It runs with its fault.
- 2026-12-28T19:26Z The check that a question stands again with the desktop's next program is proven: run 20261228-191245-0c4a on 79898c620, 40 of 40 clean, red as named with its rule out, 40 of 40 again.
- 2026-12-28T19:52Z The check that a question stands again with the desktop's next program is in kit/t2414-landing d778daca58, handed in for the 66th with T2414. Passed on both processors: gh-52369381039, gh-52369408202.
- 2026-12-28T21:32Z In the 66th's joint tree with T2414 (kit/joint-66). Nothing is left to do here from my side until it is on main.
- 2026-12-28T22:49Z On main with the desktop's sixty-sixth build (a936014a4), 2026-12-28. What is left is what an image shows.
- 2026-12-28T22:53Z checked: An app that changed while its question stood says so
- 2026-12-28T22:53Z checked: Closing the question shows nothing more
- 2026-12-28T22:53Z The second and third items are ticked: dock.one-that-changed-meanwhile and dock.closed-by-the-person pass on the 66th's sources on both processors (gh-52396877366, gh-52396886453). The status comes from a stand-in for the service manager there, not from a real flatpak run.
  - The first item is not ticked. As agreed with the coordinator, the question stands again with the desktop's next program, so nothing is told then; the item says otherwise.
  - The fourth is the image's (G38).
  - Open: dock.nobody-could-be-asked has been red now and then on x86_64 (gh-52387792161, gh-52388380423, gh-52392817574). Two trials look for the cause: gh-52402587886, gh-52402612480.
- 2026-12-28T23:00Z reworded item 1 of 'Done when'; it was: After the desktop's program ends while an app's question stands, the person is told that the app was not opened and can open it again
- 2026-12-28T23:00Z Item 1 now says what was agreed and built: the question stands again with the next program, in place of a word that the app was not opened.
- 2026-12-28T23:00Z checked: After the desktop's program ends while an app's question stands, the question stands again with the next program
- 2026-12-28T23:00Z The first item is ticked as it is worded now: questions.stands-again-with-the-next-program passes on both processors (gh-52396877366, gh-52396886453), and was red with its rule out (20261228-191245-0c4a).
  - A real flatpak run, for items 2 and 3 too, waits for the image.
- 2026-12-28T23:16Z Found by reading while looking for the red line: an app that ended before the desktop heard of its launch was told of by nobody. The two come from two programs, in either order, and an end was judged once.
  - Repaired on kit/t2422-late-opening, with a unit test that was red before it (14 of 14 now). Whether this is what made dock.nobody-could-be-asked red is not known yet: three trials run (gh-52406461331, gh-52406473264, gh-52406484698).
- 2026-12-29T01:04Z Found why the dock's line `nobody-could-be-asked` is red now and then: it is the check, not the dock (gh-52417492710).
  - In the check an app has 1.2 s to open, and its start was told only once the check had read that it opens. Where that reading waits, the launch is over before the start is told, and then nothing is said.
  - Held for 1.3 s at that place, the old check gives exactly the values of the red runs; with the start told first and the real 10 s it is green. A first form of the repair could take the launch before for the new one, so the start is now told once it was asked for (kit/t2422-dock-start). Runs on both processors go on: gh-52422038411, gh-52422057833.
- 2026-12-29T02:20Z The dock's check is repaired, for the sixty-eighth: kit/t2422-dock-start, 02a8bbdd83. The start is told once the stand-in was asked for it, and the launch has the real 10 s; the check of the dock's folders had the same order and has the same repair.
  - Green on that head: gh-52426857064 (x86_64), gh-52426873732 (arm64): dock 65, folders 20, the stand-in's own check 57, and the lint.
  - Held for 1.3 and 4 s, and with three faults put back, each red as named: gh-52422038411, gh-52422057833.
  - Not explained: one older run (gh-52363070509) where the words came after more than 5 s.
- 2026-12-29T02:22Z The repair of the dock's check is in the desktop's 68th build (kit/joint-68 33659f6c09): read by the coordinator, right.
- 2026-12-29T02:34Z The joint branch's whole run on the commit before this repair (52430226518, arm64) had this line red once more, dock.one-that-changed-meanwhile, and nothing else. The next whole run has the repair.
- 2026-12-29T04:17Z What this waits for: the base's test G38 on an image, for the fourth item (an app that comes back at a session's return shows no question by itself). Nothing is left to write or to run on the desktop's side.
  - A real flatpak run for items 2 and 3 waits for the same image.
- 2026-12-29T04:31Z Nobody works on it at the moment: what is left waits for the owner, an image or a later build, and the coordinator holds it.
- 2026-12-29T06:12Z assigned: kit-coordinator
- 2026-12-29T06:12Z Nobody works on it now; the coordinator holds it.
