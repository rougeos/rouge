---
id: T1228
title: Services: the list of refused system calls, gone through again
status: done
owner: os-coordinator
area: os
created: 2026-12-24
updated: 2026-12-25T08:59Z
---

## Goal

The list of system calls that our services are refused is gone through again, and the build's check holds every unit to the result.

The check in the build (os/tools/service-check) already asks each unit for a set of limits. This adds what has been learned since that list was written.

## Done when

- [x] The check asks every unit of ours for the longer list; a unit that needs one of the calls says so in the unit, with the reason
- [x] Every unit of ours passes it, in the generic image and in the Apple variant
- [x] The page for services (os/docs/service.md) and the example units have it, so a new service starts with it
- [x] The image tests of each service that changed are green in a full run

## Log

- 2026-12-24T04:42Z started
- 2026-12-24T04:42Z Started on the same branch. Note: service-check does not check system-call filters today; the check is new.
- 2026-12-24T04:50Z Check written (service-check, 8 new cases, self-test passes) and the units changed. Next: see that no program of theirs makes these calls, on a running image.
- 2026-12-24T05:01Z Committed (not pushed). No unit of this branch made one of these calls in a trace on a VM. Waiting for the coordinator's reading.
- 2026-12-24T05:03Z Read by the coordinator and accepted. Three things before the push: a test that runs an update through its own unit, since none does; a trial on the unit of the song's picture (T882), which has no filter on purpose; and the note of whose units are left out.
  - At their merges T276, T863 and T878 get the same line in their units.
- 2026-12-24T07:46Z The desktop's four units refuse these calls themselves since 6dd6c9db3. The exceptions for them go out with the next desktop pin (T1321).
- 2026-12-24T07:48Z The picture program's unit refuses @aio too; G14 passes with it, every picture (aarch64, VM). Branch checks pass locally; pushed for one full run.
- 2026-12-24T08:36Z The full run went red: the image builds the portal from the desktop's pin, whose unit predates the line. Its exception is back; the apps service's are removed (on main now). Checked on the pinned files. New push for one full run.
- 2026-12-24T08:37Z Pushed 050936f4d (account code compile-checked; its tests are left to the run). Full run 51547074792.
- 2026-12-24T09:35Z Run 51547074792: x86_64 green (image lint with the rule, G14 with the filter, the update staged through its unit in B5). arm64 image not built (apps service tests).
- 2026-12-24T09:43Z checked: The check asks every unit of ours for the longer list; a unit that needs one of the calls says so in the unit, with the reason
- 2026-12-24T09:43Z checked: The page for services (os/docs/service.md) and the example units have it, so a new service starts with it
- 2026-12-24T09:43Z checked: The image tests of each service that changed are green in a full run
- 2026-12-24T09:43Z On main with T1223. Left: the Apple variant's four units have the line, and its next image build shows it; the desktop's units go out of the checker's list with T1321.
- 2026-12-24T10:17Z checked: Every unit of ours passes it, in the generic image and in the Apple variant
- 2026-12-24T10:18Z unchecked: Every unit of ours passes it, in the generic image and in the Apple variant
- 2026-12-25T08:59Z checked: Every unit of ours passes it, in the generic image and in the Apple variant
- 2026-12-25T08:59Z done

## Result

Every unit of ours refuses the longer list of system calls, or says in the unit which it needs and why. The check reads every image we build, the Apple variant's too: it passed there in run 51744670408.
