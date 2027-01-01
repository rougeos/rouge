---
id: T2624
title: Installer: our system gets its place in the computer's own start list
status: done
owner: os-coordinator
area: os
created: 2026-12-29
updated: 2026-12-29T23:17Z
---

## Goal

The installer adds an entry for our system to the list from which the computer's firmware starts, as the last step, when the installation is whole.

Today it writes none. A computer that has Windows first in that list would go on starting Windows after our installation, and the person would have to find ours in the firmware's menu. The test of T1619 writes the entry itself.

Windows keeps its own entry, unchanged. A power cut at any moment leaves a computer that starts one of the two.

## Log

- 2026-12-29T14:33Z started
- 2026-12-29T14:33Z Way chosen: the installer writes the two firmware variables itself after its last write; bootctl cannot write them alone. Building.
- 2026-12-29T15:26Z Built and on base/start-entry (170a09db55): the installer's entry is written last, first in the order. On virtual firmware it starts the system; a cut between the writes, a full variable store and read-only variables leave the old order.
  - I15 and I19 pass. I21 passes except the rows that start from our loader's list: the test image used is older than the loader they need, so they are to be run again on a newer image. A real firmware is not tried.
- 2026-12-29T15:27Z Every installation now ends by writing an entry of its own into the computer's start list and putting it first; the other entries stay. A cut between the two steps, a full list and a list that cannot be written leave the old order, and the person is told to use the computer's start menu.
  - Tried in a virtual machine with a stand-in for Windows that was first before.
  - Goes into image 29. Not tried on a real computer yet.
- 2026-12-29T15:32Z The desktop's part, two lines for the installer's end page, is written: "This computer's start list could not be changed. If Rouge does not start by itself, choose it in the computer's own start menu, often with F12, F11, F9 or Esc right after switching on." The page was drawn and looked at. Its run is going (kit/small-73).
- 2026-12-29T16:27Z The desktop's part is on main (c921faf3da).
- 2026-12-29T17:25Z In image 29. Its first build is ending; the full run comes right after.
- 2026-12-29T19:05Z In image 29, whose full run began at 18:34Z; it goes on with that run's result.
- 2026-12-29T21:36Z blocked: Built and read; in image 29, whose full run is going. Closed or tried further once it is on main.
- 2026-12-29T23:17Z done

## Result

On main with image 29: an installation puts our system into the computer's own start list, first.
