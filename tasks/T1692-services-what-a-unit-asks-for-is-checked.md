---
id: T1692
title: Services: what a unit asks for is checked on the running image
status: in-progress
owner: os-coordinator
area: os
created: 2026-12-26
updated: 2026-12-26T17:04Z
---

## Goal

What a service's unit asks for is what its process has.

Our services are closed by lines in their units (no network, no file of a person's, nothing of the kernel's to write). The check of the units reads those lines. Nothing yet looks at the running process and says whether each line took effect.

## Done when

- [ ] A check on the running image goes over every running service, compares what its unit asks for with what its process has (mounts, network, capabilities, system calls, process numbers), and names each difference
- [ ] It runs in the image tests, and a difference that is not on a list with its reason is red
- [ ] The differences found the first time are repaired, or on that list

## Log

- 2026-12-26T14:45Z started
- 2026-12-26T14:48Z A unit's locks compared with its process, by hand: cause found and tried with systemd-run; the units concerned are listed. Stopped after step 2, the repair is the coordinator's to decide; the check is not written yet.
- 2026-12-26T14:55Z A unit's locks compared with its process: the check, its self-test (14 cases, passing) and test G22 are written on base/unit-locks, not pushed.
  - Tried on the build machine's systemd with made-up units, system and user; not yet on the image.
- 2026-12-26T14:56Z The check ran on the test PC: 35 services looked at, 268 locks compared, in under a second. What it found is with its author; the check lands together with the repairs.
- 2026-12-26T15:04Z A unit's locks compared with its process: further work on base/unit-locks, committed locally, not pushed.
- 2026-12-26T15:09Z OS coordinator: our own units' lines and the check are read and accepted. The check looks at our services only.
  - One more pass on the branch, then a full run right after the joint branch has landed.
- 2026-12-26T15:12Z A unit's locks compared with its process: the check now judges our own services, as one commit (1415b2db1) on base/unit-locks, not pushed. Self-tests and service-check pass; G22 has not run on the image.
- 2026-12-26T15:17Z Another round on the same branch: the last line of the known differences is closed in the unit and the list is gone; the build check also accepts a unit whose run folder is its own, empty and read-only. Self-tests pass; not run on the image.
- 2026-12-26T15:19Z OS coordinator: finished and read; merged with the other finished pieces (T878, T919, T1620, T1698) into one branch for one full run, which starts when the joint branch before it has landed.
- 2026-12-26T17:04Z The second joint branch's image was built; its check of the installed units then stopped at the desktop's two units, which do not have the new rule's line yet. They are left out by name, as the Mac's four are, and Kit is asked to add the line.
