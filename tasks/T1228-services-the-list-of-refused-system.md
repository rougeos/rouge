---
id: T1228
title: Services: the list of refused system calls, gone through again
status: in-progress
owner: os-coordinator
area: os
created: 2026-12-24
updated: 2026-12-24T04:50Z
---

## Goal

The list of system calls that our services are refused is gone through again, and the build's check holds every unit to the result.

The check in the build (os/tools/service-check) already asks each unit for a set of limits. This adds what has been learned since that list was written.

## Done when

- [ ] The check asks every unit of ours for the longer list; a unit that needs one of the calls says so in the unit, with the reason
- [ ] Every unit of ours passes it, in the generic image and in the Apple variant
- [ ] The page for services (os/docs/service.md) and the example units have it, so a new service starts with it
- [ ] The image tests of each service that changed are green in a full run

## Log

- 2026-12-24T04:42Z started
- 2026-12-24T04:42Z Started on the same branch. Note: service-check does not check system-call filters today; the check is new.
- 2026-12-24T04:50Z Check written (service-check, 8 new cases, self-test passes) and the units changed. Next: see that no program of theirs makes these calls, on a running image.
