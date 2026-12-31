---
id: T2782
title: Portal: of several files opened at once, each keeps its own right to be saved
status: done
owner: os-coordinator
area: os
created: 2026-12-30
updated: 2026-12-31T04:34Z
parent: T659
---

## Goal

When a person opens several files at once in another app and one of them is read-only, each file keeps its own right. The owner, 2026-12-30, on T659: "if one file is readonly, you open all of them as readonly? ... I would just maybe show it in the list ... and the app can display an error when it tries to save."

The portal gives each file to the app by itself. Tried on 2026-12-30: with 'may save' said for a mixed choice, the app gets every file, saves the ones that the person can write, and the file system refuses the others.

So the base needs no change. What is left is a test on the image that holds this.

## Done when

- [x] An app that is given several files at once may save the ones that the person can write, and may only read the others; no chosen file is left out
- [x] Reading only, where the person or the app asked for it, still holds for every file
- [x] A test on the image (F39) with a sandboxed app and a mixed choice shows both, and was seen red once when what it guards is broken
- [x] What the desktop's documents say of a mixed choice agrees with what the test shows

## Log

- 2026-12-30T11:20Z Order: the base's half goes first or in the same image as the desktop's half (T935). The other way round, a read-only file would be missing from what the app gets. It is taken up after what the laptop needs.
- 2026-12-30T11:23Z The owner has ended the design round of the Open dialog, 2026-12-30: "Ship it." So this is built now, on a branch of its own; the desktop's half follows it.
- 2026-12-30T11:25Z started
- 2026-12-30T11:36Z Tried on a hosted runner, portal 1.22.2 from our source with and without a patch: the same 14 results.
  - The front end registers with a descriptor of its own, so the document portal refuses no chosen file, and none is left out.
  - A file the person cannot write is read, and the file system refuses its save.
  - So the base needs no change; the patch is dropped. A guard test (F38) is being tried in the image.
- 2026-12-30T11:46Z reworded the goal; it was:
  - When a person opens several files at once in another app and one of them is read-only, today all of them are given for reading only. The owner, 2026-12-30, on T659: "if one file is readonly, you open all of them as readonly? ... I would just maybe show it in the list ... and the app can display an error when it tries to save."
  - The portal gives each file to the app by itself already. Only the mark that says whether it may be saved is one for the whole choice. And a file that is marked so and cannot be written is refused and falls out of the choice. So the base's half is small: a file that cannot be given for saving is given for reading.
- 2026-12-30T11:46Z reworded item 3 of 'Done when'; it was: A test with a sandboxed app and a mixed choice shows both, and is red without the change
- 2026-12-30T11:46Z reworded item 4 of 'Done when'; it was: The desktop's service answers 'may save' for a mixed choice only on an image that has this
- 2026-12-30T11:46Z Correction by the coordinator: the task first said that a read-only file is refused and falls out of the choice. That came from my reading of the source and was wrong; the trial shows it. The order between the base and the desktop's half (T935) is lifted with it.
- 2026-12-30T11:48Z The guard is F39. On a hosted runner it holds 14 of 14 as is, and goes red when the stand-in says writable no for the mixed choice, or leaves a chosen file out.
  - The image trial is running.
- 2026-12-30T14:51Z F39 passed in the image: accounts run 52768284115, Flatpak part, on base run 52733309392's image; all 14 checks held.
  - Branch base/mixed-open at 4df13e2ce5, tests and one line of the file dialog page. Ready for the coordinator.
- 2026-12-30T14:51Z checked: An app that is given several files at once may save the ones that the person can write, and may only read the others; no chosen file is left out
- 2026-12-30T14:51Z checked: Reading only, where the person or the app asked for it, still holds for every file
- 2026-12-30T14:51Z checked: A test on the image (F39) with a sandboxed app and a mixed choice shows both, and was seen red once when what it guards is broken
- 2026-12-30T14:51Z checked: What the desktop's documents say of a mixed choice agrees with what the test shows
- 2026-12-30T14:51Z Read by the coordinator and accepted for image 33: the base needed no change, and a test now holds what an app gets from a mixed choice.
  - The app is given every chosen file. It saves those that the person can write; the save of the others is refused by the file system, and they stay as they were.
  - Seen on an image (accounts run 52768284115), and seen red twice with a stand-in broken on purpose.
  - Not tried: arm64, and a press in the real Open dialog, which comes with the desktop's half (T935).
- 2026-12-30T14:51Z blocked: Finished and green; it lands with image 33.
- 2026-12-30T15:59Z In image 33, whose full run goes since 16:01Z (52786450312).
- 2026-12-31T04:34Z done

## Result

On main with image 33, whose full run on main is green.
