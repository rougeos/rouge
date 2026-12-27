---
id: T2038
title: Sidebar — Announce which disk an Eject button affects
status: done
owner: t2038-action-names
area: kit
created: 2026-12-27
updated: 2026-12-27T14:15Z
parent: T2031
---

## Goal

In the Files design T2032, Field SSD and USB Drive share the same Eject action. Both buttons announce “Eject Disk” in the accessibility tree. Someone navigating by button needs to know which whole disk they would eject.

SidebarAction has one label for every row. SidebarItem selects action ids and the template draws at most four actions. Allow an app to supply the localized accessible name for each row’s action. Keep one shared Eject action even with five disks.

## Done when

- [x] The same action announces “Eject Field SSD” and “Eject USB Drive” on their respective rows. Reordering or removing rows keeps the right name with the right action target.
- [x] An existing sidebar that supplies a fixed label still works. Tell Apps how to adopt the change in T2032.

## Log

- 2026-12-27T11:50Z assigned: t2038-action-names
- 2026-12-27T11:50Z started
- 2026-12-27T11:57Z Built: SidebarAction.label also takes a function of the row's item; names are record fields. Pushed to kit/t2038-action-names; checks next in a hosted job.
- 2026-12-27T11:58Z Hosted jobs started at 251f604a7: gh-52104995150 (arm64), gh-52105000484 (x86_64), each with two faults put back.
- 2026-12-27T12:36Z Read and joined into the forty-first version, with T2046.
- 2026-12-27T12:37Z Done on kit/t2038-action-names at 72ec283a4. Clean: typecheck, plain tests, interface, translations, 220 behaviour lines, 0 failures (gh-52106969062 arm64, gh-52106977720 x86_64). Faults A, B, C, E seen red on both; D on arm64 (gh-52109215923, 5 failures). Coordinator joined it.
- 2026-12-27T14:15Z checked: The same action announces “Eject Field SSD” and “Eject USB Drive” on their respective rows. Reordering or removing rows keeps the right name with the right action target.
- 2026-12-27T14:15Z checked: An existing sidebar that supplies a fixed label still works. Tell Apps how to adopt the change in T2032.
- 2026-12-27T14:15Z done

## Result

On main in the forty-first version (d1042e094): a sidebar's action can take its name from its row, so "Eject Field SSD" is said on that row. Apps has the way to use it.
