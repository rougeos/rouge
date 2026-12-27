---
id: T1142
title: Apps service: the list fails on a real computer
status: done
owner: os-coordinator
area: os
created: 2026-12-24
updated: 2026-12-24T06:49Z
parent: T807
---

## Goal

On the lab PC, with the development image of 2026-12-24, the app service answers every List with "Failed". The Store and Settings get nothing from it.

Flatpak wants a cache folder in the person's home as soon as it opens the installation for the whole machine. The service sees the home folder as read-only, so opening fails, and the service gives up on the whole list. With a cache folder of its own in its private temporary folder it answers, and the Store's own check passes.

The image's tests passed all the same. So the second half of this task is a test that would have shown it.

## Done when

- [x] List answers on a computer that was just started, where nothing was ever installed for the whole machine, and also when the folder /var/lib/flatpak is not there at all
- [x] A place without apps, or one that cannot be opened, never takes the account's own apps out of the answer: it is said in the log
- [x] A test in the image that is red without the repair; and it is written down why F14 did not see it
- [x] The Store's check passes on the lab PC with the repaired image

## Log

- 2026-12-24T01:03Z started
- 2026-12-24T01:12Z The cause, read in Flatpak 1.18.6's source and seen in a VM with the image of run 51387649102: Flatpak's list of system installations always has the machine's own, /var/lib/flatpak. Opening it asks Flatpak's system helper to make it, and the helper obeys an administrator whose session is at the seat. From then on opening it wants a cache folder in the home, which is read-only for the service.
  - Any other Flatpak command of such a person makes it too, so it is there at the latest from their first one; /var/lib/flatpak is new at each start.
  - Why F14 did not see it: its person has a manager and no session at the seat, so the helper refuses, nothing is made, and Flatpak takes a missing place for an empty one. All tests of Flatpak in os/tests/flatpak-guest.py (F1 to F13, F15) share that.
  - The repair: only the image's own place is read, /usr/share/rouge/flatpak/core (T515's), and one that cannot be read is logged and left out. Unit tests pass (39 and 2); F14 gets a person at the seat and four checks.
- 2026-12-24T01:32Z The coordinator has read the difference and accepts it: one fixed path for the image's own apps, and image apps that cannot be read cost no answer.
  - F14's person is now a person as on a real computer, an administrator with a session at the seat: for them Flatpak makes its folder for the whole computer by itself, and that is where T1142's fault showed. In a VM the first List fails there without the repair and answers with it.
  - F12, F3 and F15 failed in an early run on main's image, where F14 passed. F12's flatpak update did its work in 0.4 s and then waited past the test's 300 s, most likely for Flathub, which that machine cannot reach; in main's green run it was 273 s. Flathub is turned off for that one step, in the same push.
- 2026-12-24T01:33Z The trial VM is shut down and its slot of the shared lock is free since 00:33Z + 1 h (17:33 on the Mac). It is started again only when the program for it is built, for one run at a time.
- 2026-12-24T01:50Z Pushed 690c52fa4 (base/apps-service-answers): the rename, InterfaceNotFound, T1142, T1158 and F12's step. The full run is 51485988783.
  - In a VM (aarch64, image of run 51387649102 with this program over the image's) 43 checks of F14 were reached and all held but the two about a source that does not answer: that VM has a network. Before the repair the first List fails in the same VM. F12's step passed there too, in 1 to 2 s.
  - A finding of that trial: the image's settings for every app are in /var/lib/flatpak, so the test takes away only what Flatpak puts there, and tries a missing folder apart.
- 2026-12-24T02:15Z The full run 51485988783 is at its tests since 02:12Z: both images are built, and lint on aarch64 is green. F14, F12, F3 and F15 are in the job accounts O, read first when the run ends.
- 2026-12-24T02:53Z Read by the coordinator: run 51485988783, 165 checks pass, 6 recorded, none failed. F14 holds with an administrator at the screen, where the list failed before.
  - Lands on main now. Left: the App Store's own check on the x86_64 test machine, with the image that main makes of it.
- 2026-12-24T02:53Z checked: List answers on a computer that was just started, where nothing was ever installed for the whole machine, and also when the folder /var/lib/flatpak is not there at all
- 2026-12-24T02:53Z checked: A place without apps, or one that cannot be opened, never takes the account's own apps out of the answer: it is said in the log
- 2026-12-24T02:53Z checked: A test in the image that is red without the repair; and it is written down why F14 did not see it
- 2026-12-24T04:43Z assigned: os-coordinator
- 2026-12-24T04:43Z Waits for the x86_64 test machine: the App Store's own check runs there with main's next image, after 06:30Z (the machine's memory is being measured until then). The coordinator does it.
- 2026-12-24T06:49Z checked: The Store's check passes on the lab PC with the repaired image
- 2026-12-24T06:49Z done

## Result

On the lab PC with the image of f63033f09 the Store's own code reads the list: matched, four apps installed, one source, 8 permissions granted and 10 refused.
