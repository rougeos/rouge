---
id: T575
title: Default apps: a way back to the system's choice for one kind of file
status: queued
owner: coordinator
area: kit
created: 2026-12-22
updated: 2026-12-22T20:18Z
---

## Goal

The first build of default apps (T558, second part) lets the person choose another app for a kind of file and has no reset: the image's tool sets a default and has no call that removes one.

A real way back to the system's choice for one kind is wanted (apps coordinator, 2026-12-22), most of all for a saved choice whose app is gone, or a kind with a single candidate.

Two routes: a small tool of ours that links the platform's library, whose licence (LGPL) makes it the owner's call; or a tool carried by the image, which is the OS side's.

Not started before the first build exists and the owner has answered how far Settings goes (T572).

## Done when

- [ ] The route is chosen, with the owner's word if it links a library that is not MIT
- [ ] Reset removes only that kind's choice, reads the effective choice back, leaves every other kind alone and keeps the old choice when the write fails: checks, with a kind that has added and removed associations
- [ ] Checked by the coordinator and on main
