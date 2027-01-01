---
id: T3075
title: Table: after its rows change their order, a screen reader is told the new places
status: in-progress
owner: kit-coordinator
area: kit
created: 2027-01-01
updated: 2027-01-01T16:14Z
---

## Goal

Task Manager sorts its rows anew as the numbers change. The screen is right, but the accessibility tree keeps old places: on the screen Task Manager, Notes, Files; in the tree Files stands before Notes. A press at the place that the tree gives for Notes selects Files.

Seen on image 40, x86_64, in many rounds of run 53160155989, with pictures before and after. The cause is not found: the Table, or the tree.

A person with a screen reader who acts by these places could pick the wrong app, and then quit it.

## Done when

- [ ] After a new order of the rows, the accessibility tree gives each row’s place as drawn, in a check that fails before
- [ ] The order of the rows in the tree is the order on the screen

## Log

- 2027-01-01T16:12Z started
- 2027-01-01T16:12Z Given to an agent (kit/t3075-row-order): first the cause, with the smallest example, then a check that is red before. A wrong app could be picked and quit by it, so it does not wait
- 2027-01-01T16:14Z Smallest example written (a Table and a List of three rows, put in another order by a button) and started on a hosted x86_64 runner, run 53164268760: what the screen, our own tree and a bus client each say
