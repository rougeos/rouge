---
id: T2498
title: Build machine: a full disk is cleaned when no run can start
status: done
owner: t2315-between-people
area: kit
created: 2026-12-29
updated: 2026-12-29T03:19Z
parent: T456
---

## Goal

The remote tool cleans a slot only as a run starts, and no run starts with less free disk than its floor. So once the disk is below that, nothing can start and nothing cleans.

It happened on 2026-12-29: leftovers of ended runs filled the slots, and two trials stood still until the coordinator removed two folders by hand.

## Done when

- [x] A run that is refused for the disk has the tool clean first, when no run is up: what a run may remove by the tool's own bounds, and the largest leftovers after that until there is room, each named in the answer
- [x] Nothing outside the tool's own folders and slots is touched, and nothing while a run is up; tried on a copy of the folders with a stand-in for the free disk
- [x] kit/docs/remote.md says it

## Log

- 2026-12-29T00:11Z started
- 2026-12-29T00:18Z Written on kit/t2498-full-disk: a start that finds the disk short cleans first, when no run is up; starts come one at a time, so none begins under a cleaning.
  - The check runs the tool's own script on a copy of the machine's folders, with stand-ins for docker and the free disk: 12 tests pass. Faults are being put in one at a time.
- 2026-12-29T00:20Z reworded the goal; it was:
  - The remote tool cleans a slot only as a run starts, and no run starts with less than 15 GB free. So once the disk is below that, nothing can start and nothing cleans.
  - It happened on 2026-12-29: 13 GB free, 3 to 4 GB of leftovers in each slot, and two trials stood still until the coordinator removed two folders by hand.
- 2026-12-29T00:33Z checked: A run that is refused for the disk has the tool clean first, when no run is up: what a run may remove by the tool's own bounds, and the largest leftovers after that until there is room, each named in the answer
- 2026-12-29T00:33Z checked: Nothing outside the tool's own folders and slots is touched, and nothing while a run is up; tried on a copy of the folders with a stand-in for the free disk
- 2026-12-29T00:33Z checked: kit/docs/remote.md says it
- 2026-12-29T00:33Z Checked and handed in: kit/t2498-full-disk at 05779ba7ba, BASE e345cfa5de.
  - 12 tests on a copy of the machine's folders, on macOS (bash 3.2) and on Linux (bash 5.3, job gh-52416571281). They run as a step of the unit job, remote-disk.
  - 20 faults put in one at a time. One was not caught at first (a start without the lock); the test was sharpened, and it is caught now.
  - A trial on macOS with real files and the system's own du, df and lockf: three leftovers went, largest first, until there was room, and the run was started. One of them shared its blocks with another, so its removal freed nothing, and the cleaning went on.
  - Not tried: on the build machine itself.
  - A start from a copy of the tool older than this one does not wait for the lock. The cleaning asks before each removal whether a run is up, which leaves such a start a gap of moments.
  - A target folder within its 8 GB is never removed: if that is all there is, the start is refused and says what holds the disk.
- 2026-12-29T00:34Z Read by the coordinator, in the 68th joint tree.
- 2026-12-29T01:17Z The checks' image has no Perl, so no `shasum`: four cases of ci.remote-disk were red in the joint run 52421226673. The test has a stand-in for it now (77f357b716 in the desktop's 68th build).
- 2026-12-29T01:47Z blocked: Done; waits for the landing of the desktop's 68th build alone.
- 2026-12-29T03:19Z done
- 2026-12-29T03:19Z What was repaired: the remote tool cleans the slots of ended runs before it looks at the free disk, so a full disk no longer stops every run. On main with the 68th.

## Result

Closed: what it asked for is in.
On main with the desktop's 68th build (fbf812412d), whose whole run was read on arm64, x86_64 and macOS.
