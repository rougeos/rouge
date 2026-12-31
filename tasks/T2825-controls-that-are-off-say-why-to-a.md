---
id: T2825
title: Controls that are off say why, to a screen reader too
status: queued
owner: kit-coordinator
area: kit
created: 2026-12-31
updated: 2026-12-31T00:12Z
parent: T372
---

## Goal

In Settings the update channel is grayed out for somebody who is not an administrator, with a tooltip that says why (the owner, 2026-12-30).

A screen reader is told that the control is off, but not why: a tooltip's words are not the control's description, and Select has no place for one.

Smallest example: a Tooltip around a Select that is disabled.

## Done when

- [ ] A control that is off can carry its reason, shown as its tooltip and told by a screen reader as its description
- [ ] A check reads both, for a button, a switch and a select
