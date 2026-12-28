---
id: T2441
title: Apps service: an app on offer says what it will ask for at its first start
status: queued
owner: t2424-accounts-reset
area: kit
created: 2026-12-28
updated: 2026-12-28T17:31Z
parent: T1733
---

## Goal

Before an app is installed, Software shows what it may do. It should also show what the app will ask the person at its first start.

The base's service gives this for an installed app, and our reader hands it on (T2156). For an app that is only on offer the reader drops it (`readOffered`, kit/packages/system/src/appsService.ts).

Asked by the apps coordinator on 2026-12-28 for T508. The base's coordinator sends the examples of `Look`. What is refused now stays shown as refused; nothing about the rights that an app gets changes here.

## Done when

- [ ] The reader of an app on offer gives which permissions it will ask for at its first start, or that this is not known; a service without the field reads as today
- [ ] Every example of the base's Look is in the tests, one with asks files and its matching refusal beside an unrelated refusal among them
- [ ] The change note tells Software what to show, and the apps coordinator has it

## Log

- 2026-12-28T17:31Z assigned: t2424-accounts-reset
