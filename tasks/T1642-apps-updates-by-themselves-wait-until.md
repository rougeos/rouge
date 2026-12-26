---
id: T1642
title: Apps: updates by themselves wait until the app or the computer is not in use
status: in-progress
owner: t1448-open-builds
area: os
created: 2026-12-26
updated: 2026-12-26T15:43Z
parent: T516
---

## Goal

Automatic updates never get in the way of what a person is doing.

Owner, 2026-12-26 (T1338, D540): "Auto updating will follow some rules to only trigger when the user is either not using the machine, or not using the apps being updated."

Today the service updates once a day, whatever is open. An app that is open goes on with its old build, so nothing is lost, but the download and the unpacking happen while the person works.

## Done when

- [ ] The service's own round updates an app at once when it is not open, and one that is open when it is closed or when nobody uses the computer
- [ ] What apps share (a runtime) follows the same rule
- [ ] Update and UpdateAll of the person's are made at once, as today
- [ ] Apps know the commit, and os/docs/apps-service.md says it

## Log

- 2026-12-26T15:27Z assigned: t1448-open-builds
- 2026-12-26T15:43Z started
