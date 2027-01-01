---
id: T2991
title: Menu bar: an app's menus stay true in rarer orders of events
status: queued
owner: kit-coordinator
area: kit
created: 2027-01-01
updated: 2027-01-01T04:10Z
parent: T741
---

## Goal

The bar and the framework read and publish an app's menus well in the usual case. An outside reading for correctness found small faults in rarer orders of events, all older than T2981. Found 2027-01-01, by the coordinator's reading round.

- A menu of an app that has gone can come back when a menu that its package declares is closed. Nothing in it answers then.
- After one failed lookup of whose menus they are, the bar asks no more until the window or its address changes.
- An open menu whose reading again failed once stays as it was.
- A change whose signal could not be sent can be forgotten, when the launcher reads the menus in between.
- A menu that is open, goes for a moment and comes back is told no further change.
- An app that never answers takes the place of menus that its package declares and that work.
- Rows of an open declared menu keep their gray while what makes them gray has changed.
- Two locks are held while lines and signals are sent.

## Done when

- [ ] Each of the eight is tried in a check that is red first, then repaired, or is shown not to happen
- [ ] The menus' checks are green on both processors
