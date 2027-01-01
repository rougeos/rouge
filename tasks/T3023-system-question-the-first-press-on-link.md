---
id: T3023
title: System question: the first press on Link does nothing, the second works
status: done
owner: kit-coordinator
area: kit
created: 2027-01-01
updated: 2027-01-01T17:53Z
parent: T2726
---

## Goal

Seen on image 38, installed, x86_64, in three runs of three. An app whose link to an environment was taken away runs a command, and the system asks “Link to an Environment?”. The first press on Link changes nothing. The same press again links the app.

What is known:

- The card had been in sight for about 8 seconds, and the pointer had rested on the button for 2 seconds. So it is not only the half second in which a new question takes no press.
- Nothing was said on the card, and the shell’s log had no line of the link question.
- The presses came from a virtual machine’s pointer, with no graphics card. Nobody has tried it by hand yet.

What is not known: whether the shell dropped the press (isArmed in linkFlow.ts), or the compositor judged that it does not count. Neither writes a line. Other questions of the system have rules of the same form (questionFlow.ts and others), so the same may hold for them.

The steps are in i38s/editors.py, function b5, on the branch kit/i38-settings.

## Done when

- [x] The cause is known: which side drops the first press, and why
- [x] One press on Link links the app, on both processors; a check holds it
- [x] The system’s other questions are looked at for the same fault

## Log

- 2027-01-01T10:13Z started
- 2027-01-01T10:13Z Started on branch kit/t3023-first-press. First step: make it happen under our compositor, with the shell saying why it drops a press.
- 2027-01-01T10:16Z Read so far: each question of the shell numbers its presses from 1 on its own, the compositor keeps its last word on a press by that number, and shell-feed tells a change of that word by the number alone (the question about a web link already starts at a random number for this reason). So the link question's first press can carry the number of another question's last one, and the word on it is never heard. Being proved on a hosted runner: a press on another question, then one on Link.
- 2027-01-01T10:17Z Wrote the repair while the proof runs (not pushed): one count of press numbers for all the shell's questions, starting at a number of its own at each run; a press that is not taken or does not count writes a line with the reason in every flow. Flow tests pass here. A check for the link question was added: another question's press first, then one press on Link.
- 2027-01-01T10:28Z i38-settings: no journal of the x86_64 runs on 38 was kept, so the compositor's reason is not known from them. The arm64 pass was paused before the link card; it reads the compositor's line at the first press when it goes on.
- 2027-01-01T10:52Z First hosted trials did not reach the press (a missing part of the run's own build: no card was drawn). Fourth trial running, with the code as it was and the new check.
- 2027-01-01T11:05Z The link question's own check with the card of a stalled window could not be brought up in that desktop; the new check uses the question whether an app may open (the one an installed system asks when an app is first opened), then presses Link once. Running over the code as it was, expected red.
- 2027-01-01T11:19Z Cause proved (hosted x86_64, run 53129612313, the code as it was): after the question whether an app may open was answered with one press, the first press on Link was sent and got no word (no refusal line of the compositor's), was taken as a no after 1.0 s, and the second was judged at once. Repair pushed at 7a67b69e52: one count of press numbers for all questions; a line for every press not taken or not counted; checks in each flow and under the compositor.
- 2027-01-01T11:24Z i38-settings, arm64 on image 39, real installed desktop, synthetic pointer.
  - Card A, left alone: seen at 11:18:26Z; Link pressed once at 11:18:59Z (pointer at rest 1 s first, button held 100 ms). Nothing happened and nothing was saved. The journal from 2 s before the press has no 'a press on a question does not count' line, and no line of the compositor or the shell at that time, so the shell seems to have dropped the press (or the compositor counted it, which writes nothing).
  - A second press on Link 9 s later linked the app. The first press on Start Again worked.
  - Card B, asked for again later: the first press on Close closed it, same kind of press.
  - A third card did not come after Close, so Don't Link was not tried.
  - No journal of the x86_64 runs on 38 was kept; there the first press on Link also did nothing, in 3 runs of 3.
- 2027-01-01T11:24Z Seen on arm64 too, image 39, in a virtual Mac:
  - The first press on Link, 33 seconds after the card came and held for 100 ms, did nothing. The second press linked.
  - The compositor wrote no line that a press does not count. So it did not refuse the press; what is left is the shell, or the press not reaching it.
  - On another card the first press on Close worked.
- 2027-01-01T11:28Z First kit run of the repair (53131062496, arm64): one red in unit-first, a fault of the base (a check of Settings not yet in the list of readers of apps/), repaired on kit/joint-90 by its newest commit; merged in. New run 53131922668 at de1b8f5de4 with x86_64 at once.
- 2027-01-01T11:41Z i38-settings, two answers for Kit.
  - 1. Before the first link card, one other question of the shell was answered with exactly one press in the same session (the editor's first-start question, Open) in all four runs: x86_64 53113312351 yes, 53115767278 yes, 53119210439 yes; arm64 on image 39 yes. In all four the first press on Link did nothing.
  - 2. arm64, image 39: signed out and in, so the shell started anew. No question was up, none came when the editor opened, and nothing was pressed in the shell before. The link card came (a command from the editor with no link). One press on Link linked at once. As Kit expects.
- 2027-01-01T11:41Z The cause is confirmed on installed images by Apps. In all four runs another question had been answered with one press before the link card. After a fresh sign-in, with no question before it, one press on Link linked at once.
- 2027-01-01T11:55Z Read whole by the coordinator, accepted and joined into desktop 91 (a625ad0d43). Left: 91's whole runs on both processors.
- 2027-01-01T12:10Z checked: The cause is known: which side drops the first press, and why
- 2027-01-01T12:10Z checked: One press on Link links the app, on both processors; a check holds it
- 2027-01-01T12:10Z checked: The system’s other questions are looked at for the same fault
- 2027-01-01T12:10Z Done, for the coordinator to check and land: kit/t3023-first-press at de1b8f5de4. Kit run 53131922668 is green in every job on arm64 and x86_64, with link.one-press-after-another-question passing on both.
  - The other questions: the open-an-app question, the did-not-open dialog and the stalled-window card numbered their presses from one too, and use the shared count now (a check each); the web link question already started at a number of its own; the disk dialog asks the compositor about no press; the memory question is judged by the compositor with no number (read, not changed).
  - Not seen: the installed system (needs an image with this).
- 2027-01-01T13:10Z On main with desktop 91 (761176395b). Left: seen once on an installed system, with image 41
- 2027-01-01T14:50Z On main since desktop 91. Nobody works on it now: it waits for image 41, to be seen once there, and is then closed
- 2027-01-01T14:50Z assigned: kit-coordinator
- 2027-01-01T15:36Z Seen on image 41, x86_64 hosted (run 53157970333): right. After the editor's first-start question was answered with one press, the first press on Link in 'Link to an Environment?' linked the app.
- 2027-01-01T16:33Z done
- 2027-01-01T17:53Z Image 42, x86_64 hosted (run 53174756811): the first press on Link links, again.

## Result

Seen on image 41: the first press on Link works.
