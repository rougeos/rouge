---
id: T3133
title: Keyboard: the element that has it is known by itself, not by its testID
status: queued
owner: kit-coordinator
area: kit
created: 2027-01-01
updated: 2027-01-01T22:16Z
parent: T3113
---

## Goal

The backend finds the element that has the keyboard by its testID. T3113 was one fault from this: a new page's button with the same testID kept a keyboard it never had.

Where two elements on screen share a testID, either of them may be taken: for the keyboard, for which field the Edit menu changes, and for where a menu gives the keyboard back.

Inspecting and the requests for focus use the testID too, so it is a larger change. It waits for the move to January's renderer (T3121).

## Done when

- [ ] Who has the keyboard is decided by the element itself, also when two elements on screen share a testID
- [ ] A check with two elements of one testID, seen red
