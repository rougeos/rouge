---
id: T2402
title: Desktop: a program that changes its title without end does not keep the desktop busy
status: queued
owner: kit-coordinator
area: kit
created: 2026-12-28
updated: 2026-12-28T14:38Z
parent: T2390
---

## Goal

A program outside a sandbox that changes its window's title all the time has the list of programs told again up to 60 times a second, to every part of the desktop that reads it.

It was so before the dock's windows (T2390), whose own list is told four times a second at most. The same rule fits here.

Costs a person some battery with such a program open; nothing is lost and nothing is shown to anyone else.

## Done when

- [ ] What each piece of the desktop is told of the open programs comes at a bounded rate, with a line in the check that counts it
- [ ] The window in front still shows a new title at once
