---
id: T2574
title: Services: one that cannot start waits before the next try
status: done
owner: os-coordinator
area: os
created: 2026-12-29
updated: 2026-12-30T14:39Z
---

## Goal

A service of ours that cannot start does not keep the processor busy, and is there again as soon as it can.

Our services start when they are first needed. If a start fails each time, for instance because the disk area that they need is not there, the next try should come after a short wait.

They also must not stay off until the computer starts again. That is what the usual limit would do, and why we do not use it.

The trials and the choice between the ways are with the coordinator.

## Done when

- [x] A service whose start fails each time costs next to nothing, measured on an image; and it comes back by itself when its reason has gone
- [x] One form for all our services with a socket, in os/docs/service.md, and a check that each has it

## Log

- 2026-12-29T10:32Z started
- 2026-12-29T10:32Z Trials in a throwaway systemd of the image's version begin.
- 2026-12-29T11:59Z Six ways tried in a throwaway systemd of the image's version; one form chosen and measured, and applied to our services with a socket. Committed locally for the coordinator to read.
- 2026-12-29T11:59Z Source checks and the unit checker's own test pass, the new rows seen red without the change. Not yet run: an image, and the guest tests.
- 2026-12-29T12:01Z checked: One form for all our services with a socket, in os/docs/service.md, and a check that each has it
- 2026-12-29T12:01Z Read, and right. All our services with a socket have one form, and a check holds them to it. It goes with image 27.
  - A start that fails now costs one try for each caller: about 1 second of processor time a minute, where a service that cannot start took a whole core. The service is back at the next call once the reason has gone.
  - Measured in a container so far; the same on an image is still to do.
- 2026-12-29T12:26Z Reading the callers under os/ of the socket services for how they take a closed connection.
- 2026-12-29T12:27Z All callers of our services inside the base were looked at. None gets past a protection when its call is closed: what cannot ask is refused.
  - Two small places give up where they should ask once more, and only while a service is restarting: the installer's text for a screen that cannot be shown, and the certificates an app gets at its start. Both are being repaired; image 27 does not wait for them.
- 2026-12-29T12:31Z Callers under os/ read for how they take a closed connection; two reads now ask again, committed locally with tests for the coordinator to read.
- 2026-12-29T12:31Z Read, and right: the installer's text screen and an app's certificates ask again while a service starts anew. This goes with image 28.
- 2026-12-29T17:25Z Image 28's second full run is in its tests, none red at 17:25Z; the task goes on when that image is on main.
- 2026-12-29T18:35Z Trial on the test image on a hosted runner begins, for the proof still missing.
- 2026-12-29T18:57Z Seen on the test image (hosted): the new row SV17 passes, 15 starts and 1.7 s of processor time in a minute of calls, one call answered after mending, socket untouched. With the waits taken out it fails (757 starts, 67 s). The row is on base/two-proofs for the coordinator.
- 2026-12-29T19:18Z Coordinator: the new test row SV17 (a service that cannot start, called for a minute without pause: 15 starts, 1.7 s of processor time, and it answers again once its reason is gone) is read and accepted for image 31. The first point stays open until one more case is measured.
- 2026-12-29T20:02Z Measuring the second kind of failed start (a required unit, an unmet condition) on an image, in a local virtual machine.
- 2026-12-29T20:32Z The second case is measured on an image and a repair with its test row is committed locally for the coordinator to read; not yet in a built image.
- 2026-12-29T20:59Z Two follow-up cases measured and handled; committed locally for the coordinator to read.
- 2026-12-29T21:36Z blocked: Built and read; in image 31, which is put together once image 30 is on main.
- 2026-12-30T03:19Z Built and accepted; it waits in image 31, which goes out for its full run once image 30 is on main.
- 2026-12-30T04:36Z Image 31 has gone out for its full run, after every local check passed.
- 2026-12-30T05:06Z Image 31's first full run was stopped: the apps service's build missed a page that one of its tests reads. Repaired; the second run is 52683953419.
- 2026-12-30T14:39Z checked: A service whose start fails each time costs next to nothing, measured on an image; and it comes back by itself when its reason has gone
- 2026-12-30T14:39Z done

## Result

On main with image 31 (302c7af90c); every test of its full run is green (52733309392). A service that cannot start waits before the next try, costs next to nothing meanwhile, and comes back once its reason is gone.
