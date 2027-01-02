---
id: T3082
title: Dev environments: a terminal in an app that is no longer linked says so
status: in-progress
owner: os-coordinator
area: os
created: 2027-01-01
updated: 2027-01-01T23:25Z
parent: T2356
---

## Goal

An editor was linked to a dev environment and the person ends the link. A new terminal in that editor then shows only the editor's own words, "terminated with exit code: 137" and "failed to launch (exit code: 1)". Nobody can tell from that what happened.

Our sentence, that the app is not linked to a dev environment, is written, but the shell ends in the same moment and the editor takes its terminal away.

Found by Apps with the editor from Flatport on image 41 (run 53169426590). Linked, it works: 14 of 14.

## Done when

- [ ] In an app that is not linked, a new terminal says in one plain sentence that it is not linked and where to link it, and stays until a key is pressed
- [ ] A terminal that was open when the link ended says that the link ended
- [ ] A linked app's terminal behaves as before: signals, size, the end of the shell and its exit code, shown by a test

## Log

- 2027-01-01T17:31Z assigned: agent-unlinked-terminal
- 2027-01-01T17:39Z started
- 2027-01-01T17:39Z committed on base/unlinked-terminal, not pushed: a refused or ended terminal says so and waits for a key; host tests (14) and the service's cargo tests pass; image rows added, not yet run
- 2027-01-01T17:54Z Repaired on a branch and read, by me and by two outside readers; review points repaired. 16 cases pass with five shells. A new terminal of an app that is not linked says so, one that was open says that the link ended, and both stay until a key is pressed. Being tried on an image (run 53176411575); planned for image 43.
- 2027-01-01T18:30Z In image 43's full run with desktop 93: a539ce1503, run 53180804205.
- 2027-01-01T19:26Z Run 53176411575 read: two jobs are not green, neither for the change.
  - F38's new row: the test, not the terminal. It used a program that its small environment does not have, and pressed a key where Enter was asked for. Repaired; the part runs again on the same image.
  - RT-GB: one sign-in took 6.0 s where 5 s is allowed; the runner's disk took up to 1.1 s for a small write in that time.
- 2027-01-01T20:00Z The repaired test of Terminal's sentences passes on a built image (run 53187733855, the group of app tests). The product was right; only the test was wrong.
- 2027-01-01T20:56Z On main with image 43 (f5bb38cc0f); its image test passes. To be looked at on both machines once the image is released.
- 2027-01-01T22:32Z Image 43 is released and has it. It is looked at on the M1 Air once that runs image 43; the test PC is the owner's for now.
- 2027-01-01T23:25Z assigned: os-coordinator
