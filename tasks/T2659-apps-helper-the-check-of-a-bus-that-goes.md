---
id: T2659
title: Apps helper: the check of a bus that goes answers differently each time
status: done
owner: kit-coordinator
area: kit
created: 2026-12-29
updated: 2026-12-30T03:32Z
parent: T2649
---

## Goal

The check that the apps helper ends when the message bus goes answers differently from run to run: 4 of 6 failed, with the old helper and the new. A red that means nothing hides one that does.

## Done when

- [x] It is known why, with the order of events that makes it fail
- [x] Twenty runs on each processor are the same

## Log

- 2026-12-29T22:26Z started
- 2026-12-29T22:27Z Lead: a bus that goes while the helper asks for the manager is taken as a failed try, and the helper tries again for ever. Tracing it in two hosted runs.
- 2026-12-29T23:05Z Cause, seen in a hosted run: the manager goes, the bus ends while the helper asks who has the manager's name, that is taken as a failed try and it tries to connect for ever. The helper's fault, not the check's. Repair and a check of that order pushed to kit/t2659-bus-goes; runs under way.
- 2026-12-29T23:42Z Repair on kit/t2659-bus-goes: with it, 20 release and 20 debug runs of units.py on each processor, 80 of 80 passed; helper tests and clippy pass. The new case 'as a manager comes' fails 3 of 3 with the old helper. units.py does run in CI (kit.yml, unit-rust job). Not landed.
- 2026-12-29T23:42Z Read by the coordinator and joined into kit/joint-78 (the 78th). The helper was at fault: a step that failed because the bus had gone was tried again for ever. The check now holds the helper still, so that the order is the same every time.
- 2026-12-30T00:34Z checked: It is known why, with the order of events that makes it fail
- 2026-12-30T00:34Z checked: Twenty runs on each processor are the same
- 2026-12-30T03:32Z done

## Result

The helper ends with its bus, also where a step fails first. On main with the desktop's 78th build (4a6fe5f21b), 2026-12-30: green in every job on both processors (kit run 52663864143, desktop run 52662798587).
