---
id: T2966
title: Computer settings opened later can miss their first reading
status: done
owner: kit-coordinator
area: kit
created: 2026-12-31
updated: 2026-12-31T16:42Z
parent: T497
---

## Goal

After a person picks a language and a keyboard, computer setup opens the time zone page. If the time zone was first read there, the page can wait forever. The name page can miss its answer too. This blocks T497 when a page reads its own setting on opening.

Reproduced on desktop 87 with startFakeComputer and an unanswered time zone in force as UTC. Watch computer.name alone until it gets a value, then watch computer.timeZone and computer.timeZones. Once the list arrives, current(computer.timeZone) is still unknown.

In kit/packages/system/src/family.ts, onLine drops an initial answer whose source has no reader yet. Give later readers the current answer while the same helper is running. Leave a time zone that has never been chosen unanswered.

## Done when

- [x] Watch only the computer name until the first answers arrive, then the time zone. The time zone shows the system answer without a write or restart.
- [x] A check fails before the repair and passes afterwards. Reading the on-demand list of time zones still starts only when requested.

## Log

- 2026-12-31T15:15Z started
- 2026-12-31T15:15Z Cause: the library threw away what the helper said of a value that no page read yet, and the helper says a value once, then only when it changes. It can happen with any two values of one helper, in every app and on main too, not only in setup.
  - Repair: the last word is kept until the helper ends, and a first reader gets it, with the time that it came. The new test was red before and is green after; the steps from the goal now give UTC, unanswered, and the list.
  - In builds 86 (9716be8b25) and 87 (e891e5ca30).
- 2026-12-31T15:15Z checked: Watch only the computer name until the first answers arrive, then the time zone. The time zone shows the system answer without a write or restart.
- 2026-12-31T15:15Z checked: A check fails before the repair and passes afterwards. Reading the on-demand list of time zones still starts only when requested.
- 2026-12-31T16:42Z done

## Result

A system value read for the first time after another of its kind is there at once; before, it could stay unknown.
On main in build 86 (77bfc5ef59); its whole runs were green on both processors (desktop 52989870705, kit 52989867073).
