---
id: T2665
title: Is it really you: the app's name from the signed catalogue
status: queued
owner: os-coordinator
area: os
created: 2026-12-29
updated: 2026-12-29T23:28Z
parent: T2530
---

## Goal

When an app asks whether it is really you, the question can name the app as its source's signed catalogue does. Today it says only that the name is the app's own word.

The field is agreed with the desktop's coordinator (2026-12-29): `app_name`, optional, one line of 1 to 64 characters. It comes after T2530's first half is on main.

## Done when

- [ ] The question carries the app's name from the signed catalogue, and says `catalogue` only then, with a test for an app whose own entry says another name
- [ ] The desktop's coordinator has the commit before it is on main
