---
id: T2794
title: Desktop: an app that ends at its start tells the person so
status: in-progress
owner: kit-coordinator
area: kit
created: 2026-12-30
updated: 2026-12-31T03:47Z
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
- 2026-12-30T23:00Z owner: Go with B.
- 2026-12-30T23:00Z agent, state: B it is: a dialog in the middle of the screen. Being built now. Details is left for later, unless you want it from the start.

## Done when

- [ ] An app of any maker that ends with a fault soon after it was opened, with no window shown, is told to the person once, with its name
- [x] An app that ends by itself without a fault, a helper that hands its launch to a running copy, and an app that the person quit say nothing
- [x] What it says and where is seen by the owner before it is built
- [x] Checked on both processors, red without the change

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
- 2026-12-30T23:00Z The owner chose, 2026-12-30T23:00Z: "Go with B." A dialog in the middle of the screen, until it is answered. Details was not answered: it is left out of the first version.
- 2026-12-30T23:00Z assigned: Kit agent (failed start)
- 2026-12-30T23:05Z Building B: the decision is in the one place that joins windows, launches and ends; the dialog is put as the system's other questions are. Writing on kit/t2794-dialog.
- 2026-12-30T23:12Z Built on kit/t2794-dialog. Unit checks green, each rule seen red with it taken out. The check of the real dialog under our compositor now runs on hosted runners, both processors.
- 2026-12-30T23:34Z The real dialog is checked under our compositor on both processors (runs gh-52861613438 arm64, gh-52861623249 x86_64): 20 checks passed, pictures seen in light and dark. Runs with each rule taken out are going now.
- 2026-12-30T23:43Z Red proofs: with a rule taken out the checks fail (unit checks for every rule; under the compositor runs gh-52862140312, gh-52862149592, gh-52863918296). Now running the other checks that read how each app is.
- 2026-12-30T23:55Z checked: An app that ends by itself without a fault, a helper that hands its launch to a running copy, and an app that the person quit say nothing
- 2026-12-30T23:56Z checked: What it says and where is seen by the owner before it is built
- 2026-12-30T23:56Z checked: Checked on both processors, red without the change
- 2026-12-30T23:56Z Ready for the coordinator: kit/t2794-dialog at 66719ae1a3, not landed.
  - On hosted runners: the dialog's check passes on both processors, and switcher, launcher, quit, menubar and dock checks pass on arm64.
  - First item of Done when left open: a start that only has a scope (Flatpak's portal) has no exit status, so nothing is said of it; and no real game was tried.
- 2026-12-30T23:57Z Read by the coordinator at 66719ae1a3: the rules are right. Before it lands: the dialog goes back to what the owner chose in drawing B ("Close" and "Try Again", no icon; the brief had said otherwise), and it is made sure that a failed start is told only once.
- 2026-12-30T23:58Z What another app opens through the portal has no exit status and is not told of: its own task, T2824.
- 2026-12-31T00:05Z The coordinator's two corrections are pushed (1a0b3513c1, kit/joint-83 merged): the dialog is the library's as drawn, "Close" and "Try Again", no icon; the launcher leaves a start that closed before loading to the dialog. Hosted checks building on both processors.
- 2026-12-31T00:32Z First hosted run of the redrawn dialog: all cases pass but four lines. Found: under a modal dialog nothing else of its surface reaches the screen reader, so the spoken line moved into the layer over it (d9cfd27e86). Building again on both processors.
- 2026-12-31T01:05Z Ready for the coordinator: kit/t2794-dialog at d9cfd27e86, not landed; it merges cleanly with kit/joint-83 as it is now.
  - The dialog's check passes on both processors (22 lines, runs gh-52871233974 and gh-52871253683). With the launcher's change taken out, "said once" fails (gh-52873493673).
  - First Done when item left open (portal starts have no exit status).
- 2026-12-31T01:07Z Joined in kit/joint-83 (the 83rd build); the pictures beside drawing B were looked at in light and dark, and match. The build's quick checks pass; its whole runs come with the other joins.
- 2026-12-31T01:07Z assigned: kit-coordinator
- 2026-12-31T03:47Z On main with the 83rd build of the desktop (6d5310e686). Left: an app that a portal starts gives no word of how it ended, and the dialog seen on an image
