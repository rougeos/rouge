---
id: T2436
title: Updates: a version marked with d in the start list does not keep later updates from starting
status: in-progress
owner: t1619-beside
area: os
created: 2026-12-28
updated: 2026-12-28T21:03Z
---

## Goal

In the list that a person gets by holding a key at the start, the key `d` marks one entry as the one to start from now on.

The loader's newer versions write that mark under another name than before. Our updater knows the older name alone. So a person who presses `d` on the version that runs gets no later update started: it is prepared, and the next start takes the marked version again.

It holds on every computer, with another system beside ours or without.

## Done when

- [x] The updater treats that mark as it treats the older one: a mark that it did not set itself is cleared when an update is to start
- [x] Shown in a virtual machine with our own signed loader: d on the version that runs, then an update, and the update starts; seen red without the repair
- [x] rouge-update's self-test holds it

## Log

- 2026-12-28T17:13Z started
- 2026-12-28T17:13Z Started, on top of the repair of T2433 (same file). First the self-test and the virtual machine that show the fault, then the repair.
- 2026-12-28T17:30Z The repair is commit 1c1a9b908 on base/preferred-entry, not pushed. The updater's self-test holds it: 0 failed.
  - Found on the way: the mark keeps later updates away when it is on the version listed second, the one that somebody went back to. That one keeps its name at the next update; the first one's name changes.
- 2026-12-28T17:30Z checked: rouge-update's self-test holds it
- 2026-12-28T17:41Z Shown in a virtual machine with our own signed loader: d pressed on the version listed second, then an update prepared. With the updater as it was, the marked version starts again; with the repair, the new one starts.
  - The versions there are stand-ins that say their name, and so is the tool that removes the mark. The real one is tried with the next image.
- 2026-12-28T17:41Z checked: The updater treats that mark as it treats the older one: a mark that it did not set itself is cleared when an update is to start
- 2026-12-28T17:41Z checked: Shown in a virtual machine with our own signed loader: d on the version that runs, then an update, and the update starts; seen red without the repair
- 2026-12-28T19:21Z Written and read; it is on the branch of the installer beside Windows (T1619), whose image run starts now that tonight's landing is on main.
- 2026-12-28T21:03Z The repair is part of the branch for installing beside another system. All its update tests are green on an image; it lands with the start loader's new version after that one's tests, which are running.
