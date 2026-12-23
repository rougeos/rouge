---
id: T826
title: Dev environments: how a person links an app to one, designed before it is built
status: queued
owner: coordinator
area: os
created: 2026-12-23
updated: 2026-12-23T13:05Z
---

## Goal

A short design, one to two pages, of how a person links an app to a dev environment, agreed with the apps coordinator before anything is built.

The owner chose the way on 2026-12-23 (T475, D409): the app stays a sandboxed app and is given the environment's own container engine; an engine per app stands beside it; programs inside an environment with a window on the desktop come later.

The trial's scripts are in the untracked build/t475/scripts (rebuilt on 2026-12-23 from the agent's record, after I had deleted the folder by mistake).

## Done when

- [ ] One helper of the base is described: what starts an engine, what it sees, where its socket is placed, what ends it, and what cleans it up when the app or the environment is removed
- [ ] One app open on two environments at once: what happens, for an app that can and for one that cannot
- [ ] Taking a link away says what happens to a connection that is already open
- [ ] What the person sees is agreed with the apps coordinator: where a link is made, its entry in the apps menu, how a window and a terminal show their environment
- [ ] A link follows the environment through a rename and a restart
- [ ] The permission the person gives is written for the ceiling, and goes to the owner as D190 asks
