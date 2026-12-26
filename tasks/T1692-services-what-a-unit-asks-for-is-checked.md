---
id: T1692
title: Services: what a unit asks for is checked on the running image
status: in-progress
owner: os-coordinator
area: os
created: 2026-12-26
updated: 2026-12-26T14:48Z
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
