---
id: T1151
title: Task Manager — Ask the desktop to quit the selected running copies
status: queued
owner: kit-coordinator
area: kit
created: 2026-12-24
updated: 2026-12-28T12:50Z
blocked: T662: the common way in which the desktop asks an app to quit. T1148 is settled: D541 has both scopes.
parent: T506
---

## Goal

Task Manager shows one total per app today (T788). A person wants to quit an app from that row (T506). Use the same desktop action as the dock and menu bar (T662). T1148 asks the owner which copies a row can target. Wait for that answer before settling the interface.

Example. Two copies are running. The person picks a target, then one copy exits and a third starts while the person is reading the warning. The new copy must be left alone. The row name or a process number cannot identify the intended launches.

## Done when

- [ ] Offer the running copies behind the current account’s total as needed for T1148. Bind a choice to the service manager’s original launch identifiers. Recheck the chosen launches at handoff. Report a departed target without substituting another.
- [ ] Only the trusted Task Manager may request these actions. The desktop performs them. Refuse another account, an ordinary app caller and any service outside the allowed app set.
- [ ] Reuse T662 for a normal Quit that respects unsaved work and a separate Force Quit for the selected launch units. Apply the same confirmation decision as the desktop. Exercise restarts, refusals and a copy still doing work.

## Log

- 2026-12-24T01:25Z blocked: T1148 asks how a Task Manager row should target multiple launches. T662 covers the common desktop behavior.
- 2026-12-24T01:25Z Placed in the plan behind T1148 (the owner's answer) and T662's steps 2 and 3: the same function ends an app for the dock, the bar and the Task Manager.
- 2026-12-24T01:25Z assigned: kit-coordinator
- 2026-12-24T09:45Z T1369 generated 64 and 36 MiB for two starts. One ended and a new 12 MiB start appeared before the next usage poll. Task Manager still had 100 MiB beside the new launch list until the following 76 MiB reading. A same-size replacement did not even cause a usage notification.
  - Capture the original start IDs with the choice. On a later press, recheck those exact launches, never substitute the new one or wait for a changed total. Scope in T1148 stays open.
- 2026-12-25T10:25Z From the OS side, tried three times on the test PC with Chromium: an app is ended by stopping its unit or scope through the person's service manager, not with `flatpak kill`. After `flatpak kill` a helper process and its scope stay (about 25 MB, no window, not listed by `flatpak ps`), which would look like an app that still runs. An app can have more than one scope.
- 2026-12-27T00:07Z blocked: T662: the common way in which the desktop asks an app to quit. T1148 is settled: D541 has both scopes.
- 2026-12-27T22:52Z Wish of the apps' coordinator (from T2233): an app is still running when another version with another name is installed under the same id. Its row then takes the new name.
  - To build with this task: each running copy says which installation it was started from and whether that is still the installed one, and keeps the name from the moment the desktop saw it start. A copy whose start nobody saw has the id alone.
- 2026-12-28T12:50Z Kit confirmed to Apps that the read-only launch list can come before T662. T506 can use the original launch IDs, names, start times and available readings independently. Quit and Force Quit still depend on T662.
