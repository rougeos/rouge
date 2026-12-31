---
id: T2817
title: Text fields: the focused look after a mouse click
status: queued
owner: kit-coordinator
area: kit
created: 2026-12-30
updated: 2026-12-30T22:44Z
---

## Goal

In the trial of the glass password field (T2742), a field that got the focus by a mouse click did not look focused: its focused fill and edge stayed away, and only Tab brought them. The trial goes around it by following the field's focus events.

Text fields in the library name a focused look the same way (the light text field changes its fill, others draw a ring). It is not known yet whether they are affected, or whether the ring is meant for the keyboard alone and the fill should show in both cases.

## Done when

- [ ] It is known which focused looks show after a click, after a press by touch and after Tab, on Linux and on macOS, and which are meant to
- [ ] A field that has the keys looks so, however it got them; the ring stays as the design says
- [ ] A check reads the field's pixels after a click and after Tab, red without the repair
