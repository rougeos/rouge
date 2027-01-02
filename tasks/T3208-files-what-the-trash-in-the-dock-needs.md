---
id: T3208
title: Files: what the Trash in the dock needs, its state, opening, emptying and a drop
status: in-progress
owner: apps-coordinator
area: apps
created: 2027-01-02
updated: 2027-01-02T11:24Z
blocked: Waiting for Kit's page on how the dock and Files talk (T2884)
parent: T2884
---

## Goal

Give the Trash in the dock what it needs from Files (T2884).

The drawing and the dock's half are Kit's. Files knows what is in the Trash, asks before emptying it, and moves the files.

In this order:

- Files says whether the Trash is empty, full, not known or not reachable, with a count and never a name.
- The dock can open the Trash, and ask Files to empty it. Files puts its own question.
- Files dragged from Files to the dock's Trash are moved there. A file from another app is not taken, and neither is one from an external disk.

The form is in the Files spec, under "Proposed desktop interface". It waits for Kit's channel.

## Done when

- [ ] The dock shows empty, full, and not known or not reachable as they are, with no Files window open
- [ ] Opening the Trash and asking to empty it from the dock lead to Files, and nothing is removed without Files' own question
- [ ] Files dropped on the Trash are moved once, with Undo, and only those that Files offered in that drag
- [ ] No sandboxed app reaches the channel, and both outside reviews are read
- [ ] Seen on an installed image on both processors

## Log

- 2027-01-02T08:12Z blocked: Waiting for Kit's channel between the dock and Files (T2884)
- 2027-01-02T08:12Z Agreed with Kit as far as it goes: Files publishes the state, the dock sends two requests, and a drop is taken only when Files offered it in that drag.
  - Proposed to Kit, not answered yet: Files also says whether the drag going on may go to the Trash, so that the dock's Trash opens for no other.
- 2027-01-02T08:12Z Kit agreed to the whole form, the word about the drag included. When the state is not known or the Trash not reachable, the dock keeps the last picture, gives no count and offers no Empty Trash.
  - Opening and emptying come first, dropping after. Kit sends its branch when the channel is on it.
- 2027-01-02T09:02Z From Kit: the owner settled on 2027-01-02 that the Trash has no open drawing. Under a held file only the gray square lights up. What was agreed for Files stays as it is; the channel's branch follows when the drawing is right.
- 2027-01-02T09:16Z The owner approved the Trash's drawing (T2884, 2027-01-02). Kit writes a page on how Files and the dock talk; sent to Kit what Files needs in it.
  - Files runs without a window already, but watching the Trash and the question before emptying belong to a window today. The watching moves to the process.
  - Emptying from the dock opens the Trash in a window and asks there. Two presses give one question.
  - Proposed: opening and emptying are launches of Files, and the channel carries the state alone. Less to review, and it works when Files has just crashed.
- 2027-01-02T09:16Z blocked: Waiting for Kit's page on how the dock and Files talk (T2884)
- 2027-01-02T09:16Z Kit agreed to all of it: opening and emptying are launch actions of Files, and the channel carries the state alone. The state is settled as unknown, unavailable, empty or full, with a count up to 1000.
  - Files' half starts now: the watching in its process, and the two actions. Sending the state waits for Kit's page.
- 2027-01-02T09:17Z started
- 2027-01-02T09:17Z Started: Files' half without the channel (state of Trash, open-trash and empty-trash actions), branch kit/t3208-trash-state
- 2027-01-02T09:25Z Kit's page on how Files and the dock talk is read and agreed: Files connects to the dock's own socket and reports the state alone; each checks by the system who the other is. A question that came from the dock has no default button, so that Return answers nothing. Until Files has reported once, the dock shows no Trash. Both outside reviews read the two halves together before it lands.
- 2027-01-02T09:25Z Settled with Kit: if the dock is an older one that does not know the report, Files stops asking until Files itself starts again. When kit/t3208-trash-state is complete, Kit gets the commit and starts both outside readings on the two halves joined.
- 2027-01-02T09:34Z Kit's two parts exist (kit/t2884-dock-trash, not yet proven on Linux): the check of who is at the other end, and the dock's way to ask Files for an action. The reporting to the dock is built on them as the third step.
- 2027-01-02T09:36Z State of Trash and the two launch actions committed on kit/t3208-trash-state; hosted checks started. Next: the sender, on Kit's branch (T2884)
- 2027-01-02T10:02Z Sender written on Kit's branch (merged twice, its last 26f28b9f93); Files unit tests and types pass hosted on arm64 and x86_64; real-window checks running
- 2027-01-02T10:27Z Emptying 10,000 items takes 13.9 s with and without a follower. The first window check (Show in Files) fails after merging Kit's branch, and on Kit's branch alone too; window checks of the state and actions are being run without that merge
- 2027-01-02T11:24Z Handover. Head kit/t3208-trash-state 913189146a, Kit's c9eb8d4049 merged in. Runs started, results not read:
  - gh-53290516450 arm64 and gh-53290543154 x86_64, each: types, Files unit tests, the watch test 20 times, a probe of lost watch events on Linux (expect 0 missed), files-home and files-drag with test hooks and the compositor. Last line says which failed.
  - gh-53290552278 arm64: tests/ci/suite.sh unit-first.
  - Earlier on 49c4ed3e91 (before this merge): files-home and files-drag passed on arm64 (gh-53287210106) and x86_64 (gh-53287240787); files-drag.gtk unjudged, no GTK.
  - Watch test failing on the Mac: macOS loses a change made just after a watch is set (probe: 13 of 300, 0 after a pause); the test now pauses on macOS only; 0 failures of 120 after.
  - On the Mac fileDialog tests time out under load, also without this change.
  - Not run: anything against the real dock or a real image; Kit's peer check is not relied on.
  - Next: kit/tests/tools/remote log <run>, then the coordinator reviews and lands.
