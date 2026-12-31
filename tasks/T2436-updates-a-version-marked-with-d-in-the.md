---
id: T2436
title: Updates: a version marked with d in the start list does not keep later updates from starting
status: done
owner: t1619-beside
area: os
created: 2026-12-28
updated: 2026-12-29T05:19Z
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
- 2026-12-28T21:31Z The count of failed starts is being repaired: a version without tries is counted too, and only the disk that the start came from is written to.
- 2026-12-28T21:50Z Repaired on its branch and read. Image: base run 52390965334; the failed starts on it: updates run 52393018406 (G4, G5, G7 and the new G8). First piece of the twenty-third joint version.
- 2026-12-28T22:17Z On the image G4 to G7 pass; the new row G8 does not. Being looked into: the test or the program.
- 2026-12-28T22:20Z The new row G8 failed for its own reason, the program does what it should: six starts, then the screen, which stayed.
  - One of the six sentences it counts was written with a line of the kernel in its middle. The count leaves the kernel's lines out now; on the same machine's log it finds six of six. It has to run once more on the same image.
- 2026-12-28T22:22Z G8's red was the test's own: a kernel line stood in the middle of one of the six sentences it counts. The machine did what it should: six failed starts, then the screen, which stayed.
  - Repaired and pushed (60e310c1bf); the row runs again on the same image: 52398270535.
- 2026-12-28T22:51Z The failed starts on an image: updates run 52398270535 (part GF) at 60e310c1bf, on the image of base run 52390965334. All six rows pass.
  - G9 (printed as G8 there; it has a new name since): six starts that fail, each says so, then the screen of a computer that cannot start. A minute later it is still there and nothing has started again.
  - In this run too a line of the kernel stood in the middle of one of the six sentences. Counted without the kernel's lines there are six, so the repair of the test was needed here.
  - Its neighbours: G4 and G5 (three failed starts, then the version before runs, and what failed is noted and removed), G6 (no sign-in screen: said after 128 s, restarted and counted), G7 (off after 300 s, no restart). No start, restart or shut-down was slow.
  - Not shown on an image: a second disk with the same ids attached. That is in the updater's self-test and was tried on made-up disks.
- 2026-12-29T00:18Z blocked: In the twenty-third joint branch, whose first full run is under way.
- 2026-12-29T05:19Z On main with the twenty-third joint branch (145881156f), after its full run 52448023589: every row passed. main's own full run is 52455504048.
- 2026-12-29T05:19Z done
