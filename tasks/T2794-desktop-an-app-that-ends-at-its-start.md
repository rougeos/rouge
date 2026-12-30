---
id: T2794
title: Desktop: an app that ends at its start tells the person so
status: in-progress
owner: Kit design agent (failed start)
area: kit
created: 2026-12-30
updated: 2026-12-30T19:12Z
waiting: the owner
parent: T780
preview: canvas kit/t2794-start-fails: App that ends at its start: compare
---

## Goal

Seen on the test computer with image 31: an app of another maker (Minecraft, without what it needs to draw) ended six seconds after it was opened, with a fault. Its icon left the dock and nothing else happened.

A person then does not know whether to wait, to press again, or that something is wrong. T714 answers this for our own apps only.

## Thread

- 2026-12-30T14:52Z agent, iteration 1: When an app closes before it shows a window, how should the desktop tell you?
  - A: a notification, which stays in the list behind the clock. My pick: it matches "quit unexpectedly" and does not get in the way. Its buttons show only under the pointer.
  - B: a dialog in the middle of the screen, until you answer it.
  - C: a card over the app's icon in the dock.
  - "Details" would show what the app itself reported, for someone who helps you. It is extra work and can come later.
  - Your turn: A, B or C, and whether you want "Details".

## Done when

- [ ] An app of any maker that ends with a fault soon after it was opened, with no window shown, is told to the person once, with its name
- [ ] An app that ends by itself without a fault, a helper that hands its launch to a running copy, and an app that the person quit say nothing
- [ ] What it says and where is seen by the owner before it is built
- [ ] Checked on both processors, red without the change

## Log

- 2026-12-30T14:39Z assigned: Kit design agent (failed start)
- 2026-12-30T14:39Z started
- 2026-12-30T14:39Z Branch kit/t2794-start-fails made. First round: facts from the code and a compare entry; no product change.
- 2026-12-30T14:41Z Compare entry "App that ends at its start: compare" written and pushed (172dbf627). Waiting for the branch's macOS module (run 52772502261) to make pictures.
  - Found: a fault already posts "quit unexpectedly" and the dock already has a "could not open" mark. Gaps: a start that ends with a non-zero status posts no notice, and an end with status 0 and no window is wrongly marked as a failed start.
- 2026-12-30T14:51Z Compare entry drawn and looked at in light and dark, at the branch's head.
  - A: a notification with Try Again and Details (recommended). B: a dialog. C: the dock's red mark with a card. Also drawn: what Details would open, which needs a new piece.
  - Not yet shown to the owner; the coordinator looks first.
  - Not known: why the game on the test computer was told nothing. The code suggests a non-zero end with no notice, and a sandbox still listed being taken for a running copy. To be read from that computer's journal.
- 2026-12-30T14:52Z preview: canvas kit/t2794-start-fails: App that ends at its start: compare
- 2026-12-30T14:53Z Why the game said nothing, from the test computer's journal: its service ended with status 1 (Result exit-code), which today counts as an ordinary end, so no notice.
  - The app ran six seconds; the permission question had held its start for six more. The time counts from the sandbox's start, not from the unit's.
  - An app ended by force looks nearly the same (status 137, also exit-code). So three things decide together: the exit status, whether the person or the system asked for the end, and whether a window was ever shown.
  - Three scopes of the app were started, and the end of one only is in the journal. Whether the others stay listed, and hide the end, is looked at on the next visit.
- 2026-12-30T19:12Z From the base system's visit to the test computer, image 31: an app that ends at its start, even with status 0 after 25 ms, does get a red mark on its icon in the Dock, which stays until the next press. No words come with it.
