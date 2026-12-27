---
id: T1997
title: Task Manager — Measure active readers after each window closes
status: in-progress
owner: Task Manager reviewer
area: apps
created: 2026-12-27
updated: 2026-12-27T07:29Z
parent: T506
---

## Goal

Use the shipped activity controller over generated readings. Check whether two readers of the same service duplicate polling or leave work behind when the last closes.

A new reader must not show an old CPU baseline as current. Keep all work private and avoid live processes or actions.

## Done when

- [ ] Count running and name observers or requests with two readers, one survivor and zero readers. Try both close orders, an idle interval and a return after activity changed.
- [ ] Review the measurement boundaries, repeat the check and give Kit a small example if an observer stays alive.

## Log

- 2026-12-27T07:29Z started: Check sharing and release of running and name observers on generated readings, including CPU after both windows close.
