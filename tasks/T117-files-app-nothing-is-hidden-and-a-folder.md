---
id: T117
title: Files app: nothing is hidden, and a folder opens instantly (D90, D91)
status: in-progress
owner: apps coordinator
area: apps
created: 2026-12-18
updated: 2026-12-22T15:23Z
---

## Goal

Requirements for the future Files app; no work to start now.

The owner, 2026-12-17: "No concept of hidden files. The user should feel in control and always see what's there. For flatpak apps, I think we'll put their home inside the folder mounted in their own app data or something."

And: "As much as possible we should aim for instant load time when opening a folder.

That will be done through heuristics to preload the content of folders, and register file watchers to update that cache while we maintain it.

This should also be the case when no Files window are visible, so that opening a window is always INSTANT."

When the app is built: a design for each (Q205, Q206), with the OS coordinator where it touches the app model (where a containerized app's home goes) and the guarantees (something keeps the cache current with no window open: D85, D86).

## Done when

- [x] A design for showing everything (Q205) and for the folder cache (Q206) put to the owner.
- [ ] The Files app shows every entry of a folder, with no setting or key to hide any.
- [ ] Opening a folder the cache holds draws its content in the first frame, with no window open beforehand; measured and held by a check.
- [ ] Checked by the coordinator and on main.

## Log

- 2026-12-18T01:11Z The owner, 2026-12-17: "The 'nothing runs unseen' rule doesn't apply to our own system apps, especially the Files app, as its such a core part of the DE."
  - So the folder cache may be kept with no window open and no indicator; D85 carries the refinement, and the OS coordinator is told.
- 2026-12-18T22:46Z Held, not worked on: the owner, 2026-12-18, "Actual apps will also be a different coordinator."
  - This task waits for the apps coordinator; the kit coordinator only keeps the watch on the area until then.
- 2026-12-22T03:16Z assigned: apps coordinator
- 2026-12-22T13:19Z started
- 2026-12-22T13:19Z The owner, 2026-12-22, answering T118
  - “Yes for files. Remember the design goal: speed, speed, speed. We should have heuristics and other techniques to preload subfolders or other likely folders (maybe based on first click of double click, or cursor position) so that it feels instant in most cases. Same for new window open. We can even watch for directory changes so that our temporary cache is up to date.”
- 2026-12-22T13:22Z T485 found that Kit exits when the last window closes. Measuring a second open in a warm process would miss this cost. Separate the time to get the first directory listing from time to the first frame that contains the right rows.
- 2026-12-22T13:32Z Proposal for the first window in spec 16 (eff878b8). Show every entry in Home, including dotfiles. Keep Home and recent listings warm, with first-click preloading for ordinary folders.
  - Start at three reads, 16 watches and 20,000 idle entries. Measure to the first frame with the right rows after a change while all windows are closed. Kit T486 covers keeping the process alive.
  - The Linux checks caught a stale child after a parent move. T483 fixed it. T484 now holds oversized Home through the first subscription.
- 2026-12-22T13:34Z OS reports that new accounts start with an empty Home today. T493 is settling standard folder names and creation. Files can show an empty folder and list actual directory names without requiring that choice.
- 2026-12-22T13:35Z checked: A design for showing everything (Q205) and for the folder cache (Q206) put to the owner.
- 2026-12-22T13:35Z T495 starts the SQLite state model with two windows and separate identities. This part can move independently of the T484 visual review and compositor placement.
- 2026-12-22T13:37Z Kit measured a demo reopen at 1.3 to 5.9 ms, compared with cold medians of 53 and 70 ms (T486). The demo kept 87 to 91 MB of private dirty memory after closing. Measure actual Files and the first correct listing separately.
- 2026-12-22T13:41Z T486’s second demo run separated the first frame at 32 ms from content at 63 ms. A retained process with two allocator arenas used 35.5 MB of private dirty memory and reopened in 1.7 to 3.6 ms. These figures are for the demo only.
- 2026-12-22T13:43Z Kit T509 reproduced the rollback bug. Files starts its reader outside the transaction. The controller in 2c9dc334 uses live snapshots without repeating SQL for renders. The off-screen design fixture is unchanged.
- 2026-12-22T14:46Z The T484 design thread has a new iteration with filled icons. The Files defaults omit Pictures and Music. Existing entries stay visible. OS incorporated the feedback in T493.
  - Kit took T521 for the column option and is building the kept process under T486. Files waits to declare that field until it lands.
- 2026-12-22T14:53Z T484 iteration 3 covers text, spacing and folder icon color. T523 carries the shared changes to Kit. Added image thumbnails to the roadmap as T524.
- 2026-12-22T15:12Z The first design review passed in T484. The real window is entering verification, with the shared table changes in T521 and T523.
  - An independent review in T495 covers recovery and the transition to a process that can keep Home warm with no window. Kit T486 has measured a demo. The actual first correct Files frame remains to be measured.
- 2026-12-22T15:19Z T483 reproduced and fixed a missing ancestor watch and a warm reader seeing a known stale listing. The new tests passed on Linux arm64 and macOS. An unreported ancestor move can take two seconds to be detected.
  - Files now uses the shared Table on its branch. Kit has the color choice in T523. T526 is checking whether Linux filenames that decode alike stay separate.
- 2026-12-22T15:23Z Read the remote Linux log for aaf8d7fc. All 13 real-window checks passed. In one warm Documents trace, the first changed draw came 4.69 ms after the second press. That frame and the next contained exactly .private and Guide.md in order.
  - This measures one draw in a running window. It excludes compositor presentation, a new window after closing all windows and the more recent cache changes.
