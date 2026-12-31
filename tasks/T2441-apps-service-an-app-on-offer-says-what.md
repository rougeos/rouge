---
id: T2441
title: Apps service: an app on offer says what it will ask for at its first start
status: done
owner: t951-empty-state
area: kit
created: 2026-12-28
updated: 2026-12-31T03:13Z
parent: T1733
---

## Goal

Before an app is installed, Software shows what it may do. It should also show what the app will ask the person at its first start.

The base's service gives this for an installed app, and our reader hands it on (T2156). For an app that is only on offer the reader drops it (`readOffered`, kit/packages/system/src/appsService.ts).

Asked by the apps coordinator on 2026-12-28 for T508. The base's coordinator sends the examples of `Look`. What is refused now stays shown as refused; nothing about the rights that an app gets changes here.

## Done when

- [x] The reader of an app on offer gives which permissions it will ask for at its first start, or that this is not known; a service without the field reads as today
- [x] Every example of the base's Look is in the tests, one with asks files and its matching refusal beside an unrelated refusal among them
- [x] The change note tells Software what to show, and the apps coordinator has it

## Log

- 2026-12-28T17:31Z assigned: t2424-accounts-reset
- 2026-12-28T17:40Z assigned: t951-empty-state
- 2026-12-28T17:40Z started
- 2026-12-28T17:41Z kit/t2441-offered 6b82534f2: OfferedApp has `asks`, read as Access reads it; change note for Software. Two tests of appsService are red, as they must be: the strict interface check and the recorded answers, since the base's Look has no such field yet. Asked the base's coordinator for the examples and the branch that has it.
- 2026-12-28T17:56Z 92a03dbc6: the base's three Look answers are in the tests. Hosted gh-52352180927: types pass, system package 531 pass and 2 red (the interface and recorded answers, until the base's field is there), app-store 263 pass. With the base's f1bb400c9 put in locally the 27 apps-service tests all pass. Left: one commit on main once the 65th is there, for the base's twenty-second joint branch.
- 2026-12-28T19:36Z Merged kit/joint-65 (1c167502b) into the branch: 3b55e8297d, no conflicts, only this task's three files differ from it. Types and the app-store's 263 tests pass (gh-52369289012). Running the system package's tests with the native module built (gh-52369658621). Then: the number to the base's and Kit's coordinators once the 65th is on main.
- 2026-12-28T19:41Z 3b55e8297d is checked (gh-52369658621, native module built): the system package 536 pass, 2 red, both the interface checks that wait for the base's field. Waiting for Kit's word that the 65th is on main.
- 2026-12-28T19:56Z Final commit for the joint branch: kit/t2441-offered ebbe4a6263, main 3d698d72c merged in (tasks and specs only since the tested 3b55e8297d, so no rerun). Lands together with the base's f1bb400c9: 2 interface-match tests are red without it.
- 2026-12-28T19:57Z OS took it: the same three files are commit a9c965b042 (branch base/desktop-65, on main 3d698d72c), to land on main with the base's f1bb400c9 in the twenty-second joint branch. Kit does not put T2441 on main itself.
- 2026-12-28T21:37Z blocked: Waiting for the OS twenty-second joint branch to land a9c965b042 with f1bb400c9 on main; nothing left for this agent to do.
- 2026-12-31T03:13Z unblocked: a9c965b042 and f1bb400c9 are both on main
- 2026-12-31T03:13Z checked: The reader of an app on offer gives which permissions it will ask for at its first start, or that this is not known; a service without the field reads as today
- 2026-12-31T03:13Z checked: Every example of the base's Look is in the tests, one with asks files and its matching refusal beside an unrelated refusal among them
- 2026-12-31T03:13Z checked: The change note tells Software what to show, and the apps coordinator has it
- 2026-12-31T03:13Z done

## Result

On main (a9c965b042, with the base's f1bb400c9): the reader of an app on offer says what the person will be asked at its first start.

The base's three examples are in the tests, one with `asks` files and its refusal beside an unrelated one.

Apps has the note and uses it now to correct Software's words (T851).
