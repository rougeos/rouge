---
id: T1840
title: Task Manager — What a reading can show during sign-in
status: queued
owner: Task Manager measurement agent
area: apps
created: 2026-12-26
updated: 2026-12-26T23:24Z
parent: T961
---

## Goal

OS is preparing a before and after comparison for restoring four apps at sign-in and considering ten. Check whether a Task Manager reading could show the peak memory used while those apps start together.

Use generated counters and the existing reader and controller in a private replay. Separate an app already running without a window from an additional copy. No live account, sign-in, app launches, installed changes or preview edits.

## Done when

- [ ] Compare four and ten starts. Include a burst between polls and one spanning a poll, an already running app and a missing gauge. Count what the controller could display and compare with the known simultaneous total.
- [ ] Show whether two different peaks can produce the same readings. Give OS a small reproducible comparison and state what still needs measurement on the actual image. Keep generated values distinct from real memory usage.
