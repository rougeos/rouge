---
id: T3085
title: Task Manager: a row does not move away from under a press
status: queued
owner: apps-task-manager
area: apps
created: 2027-01-01
updated: 2027-01-01T17:33Z
---

## Goal

Task Manager sorts its rows anew as their numbers change. A row can move away between the moment a person looks and the moment they press, and the next step there is Force Quit.

The thought comes from Kit, while looking into T3075: no new order while the pointer is over the list or its button is down, or while a row is picked. The numbers go on changing in their places.

Nothing else about the look changes. To be tried first: whether the list feels frozen when the pointer rests on it for a long time.

## Done when

- [ ] A press lands on the row that the person saw under the pointer, also when the order changes in that moment, in a test that fails before
- [ ] The order is brought up to date once the pointer has left the list, and a list used by keyboard or screen reader keeps its place as today

## Log

- 2027-01-01T17:33Z Most of it exists since desktop 79 or so (12143bf955): while the pointer moves over the list the rows keep their places, and for half a second after its last movement.
  - What is left is a pointer that rests on the list for longer and then presses. Two ways: hold the places as long as the pointer is over the list, or take a press for the row that was there when the last order came less than half a second ago.
  - Small, and after the work for desktop 94.
