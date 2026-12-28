---
id: T1692
title: Services: what a unit asks for is checked on the running image
status: done
owner: os-coordinator
area: os
created: 2026-12-26
updated: 2026-12-28T04:46Z
---

## Goal

What a service's unit asks for is what its process has.

Our services are closed by lines in their units (no network, no file of a person's, nothing of the kernel's to write). The check of the units reads those lines. Nothing yet looks at the running process and says whether each line took effect.

## Done when

- [x] A check on the running image goes over every running service, compares what its unit asks for with what its process has (mounts, network, capabilities, system calls, process numbers), and names each difference
- [x] It runs in the image tests, and a difference that is not on a list with its reason is red
- [x] The differences found the first time are repaired, or on that list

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
- 2026-12-26T18:01Z The desktop's two units that say outright that the run folder is read-only are on main: 36e528526, in the desktop's thirtieth build. They can go from the list of exceptions with the pin that holds it.
- 2026-12-26T18:07Z After the first run in an image: the check now judges what a process could write and prints only unit and lock names; two units changed. Committed on base/unit-locks, not pushed. Self-tests pass; not run on the image.
- 2026-12-26T18:11Z The check's first run in an image was red in five lines. Three were the check's own: it now judges what the process could really write. One led to a small repair in two units, and one needs the desktop's new version, which is in the same run.
  - With this no unit is an exception to the rule any more. Run 51987783958.
- 2026-12-26T19:21Z The joint branch's full run is read (51989069045): 316 results, 306 pass, 6 recorded, 4 red, all four in the desktop's test group and all for the checks' own expectations: the sign-in screen's password field, and windows that now come back after a sign-out. The checks are changed to look for exactly that; their group runs once more, then the branch lands.
- 2026-12-26T20:38Z checked: A check on the running image goes over every running service, compares what its unit asks for with what its process has (mounts, network, capabilities, system calls, process numbers), and names each difference
- 2026-12-26T20:38Z checked: It runs in the image tests, and a difference that is not on a list with its reason is red
- 2026-12-26T20:38Z checked: The differences found the first time are repaired, or on that list
- 2026-12-26T20:38Z done
- 2026-12-28T04:46Z the text is written

## Result

On main with the second joint branch. Its full run: 316 results, and the four that were red (our own checks of the new desktop) are green since.

A check on the running image compares every service's locks with its process, and a difference is red. The list of exceptions is empty. One point waits for the base's next release (T1693).
