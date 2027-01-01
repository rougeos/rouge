---
id: T3131
title: Apps: use the two shared helpers for trying again and for at most so many at once
status: queued
owner: apps-coordinator
area: apps
created: 2027-01-01
updated: 2027-01-01T22:03Z
parent: T3120
---

## Goal

Eight places in Software, Settings and Files wait and try again, or limit how much runs at once, each in its own way. Kit has one helper for each now (T3119).

Five places that try again and three that limit take them. Two in Software and Files choose what comes next from what is on the screen, and keep their own way.

Nothing changes for a person. It starts when desktop 95 is on main, and in Software’s files after T3094.

## Done when

- [ ] The eight places use the helpers, and the same tests give the same results as before
