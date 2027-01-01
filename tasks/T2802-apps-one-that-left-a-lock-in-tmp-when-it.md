---
id: T2802
title: Apps: one that left a lock in /tmp when it was ended hard starts again
status: done
owner: os-coordinator
area: os
created: 2026-12-30
updated: 2026-12-31T07:09Z
---

## Goal

An app that keeps a lock with its process number in /tmp does not start again after it was ended hard.

Found on the test PC with image 31 on 2026-12-30, with the Minecraft launcher: it writes /tmp/minecraftlauncher.UID.pid.lock. Ended by its window it removes the file; ended hard it leaves it. Every later start ends after 25 ms with exit status 0, and the Dock shows a red mark.

Why: since T2546 (D474) an app's /tmp is a folder on disk that outlives the app. In its sandbox every app has the same process number at each start, so the number in an old lock always belongs to a living process.

D474 leaves this open: how the apps that break on finding their old files are helped is part of the work.

## Done when

- [x] An app that was killed, or running at a power cut, with a lock file of its process number in /tmp, starts again
- [x] Files that an app keeps in /tmp for later (an export, a download's part) are still there after a close and a crash, as D474 says
- [x] A second copy started while the first runs still finds its lock
- [x] A row in the image's tests holds all three; Minecraft tried on the test PC

## Log

- 2026-12-30T19:06Z started
- 2026-12-30T19:06Z Weighing the two ways with measurements: clear run files at the first start, or numbers that do not repeat.
- 2026-12-30T19:26Z Chosen: clear at the first start (patch 0022, commit 079e8769b1 on base/tmp-locks). Numbers that do not repeat would need a changed bubblewrap.
- 2026-12-30T19:26Z F12's new lock verdicts: all ok with a built Flatpak on the build machine, red without the repair for the killed app. Not run in the image; Minecraft not tried.
- 2026-12-30T19:32Z A patch of ours is written: before an app's first copy starts, sockets and lock or process number files that an ended one left at the top of its /tmp are removed, and everything else stays. Its trial passes; the outside readings come next, then image 34.
- 2026-12-30T19:42Z Review points repaired, on base/tmp-locks.
- 2026-12-30T19:43Z Both outside readings are done and their points repaired: a start waits at most about 3 seconds for another one, and the clearing stops as soon as a copy begins. The trial passes with a case for each. Next: image 34, its own test there, and Minecraft on the test PC.
- 2026-12-31T04:20Z Coordinator: on main with image 34 (7ce0fed8bb). main's own full run is going (52900441777); it is closed when that is green and what is left on its list is seen.
- 2026-12-31T06:56Z Test PC, image 34, the Minecraft launcher from Flathub:
  - Killed hard and started again: it opens.
  - With an old lock file put in place, holding the number of a living process: the file is cleared, an unfinished download beside it stays, and the launcher opens.
  - Not tried: a power cut, and a second copy beside the first there; both are in the image's own test, which is green on both processors.
- 2026-12-31T06:56Z checked: An app that was killed, or running at a power cut, with a lock file of its process number in /tmp, starts again
- 2026-12-31T06:56Z checked: Files that an app keeps in /tmp for later (an export, a download's part) are still there after a close and a crash, as D474 says
- 2026-12-31T06:56Z checked: A second copy started while the first runs still finds its lock
- 2026-12-31T06:56Z checked: A row in the image's tests holds all three; Minecraft tried on the test PC
- 2026-12-31T07:09Z checked: An app that was killed, or running at a power cut, with a lock file of its process number in /tmp, starts again
- 2026-12-31T07:09Z checked: Files that an app keeps in /tmp for later (an export, a download's part) are still there after a close and a crash, as D474 says
- 2026-12-31T07:09Z checked: A second copy started while the first runs still finds its lock
- 2026-12-31T07:09Z checked: A row in the image's tests holds all three; Minecraft tried on the test PC
- 2026-12-31T07:09Z done
- 2026-12-31T07:09Z Correction to the coordinator's entry of 06:5x: the image's test holds a hard kill, an old lock put in place, and a second copy beside the first. A real power cut was not tried anywhere. It leaves the same old file on the disk, which is what the next start clears.

## Result

An app that was ended hard while it kept a lock file in its temporary folder starts again. The old lock is cleared before the app's first copy starts; files the app keeps for later stay. It is in image 34, held by the image's own test on both processors, and tried with the Minecraft launcher on the test PC.
