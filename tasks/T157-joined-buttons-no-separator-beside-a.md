---
id: T157
title: Joined buttons: no separator beside a pressed or active segment
status: queued
owner: buttons agent
area: kit
created: 2026-12-18
updated: 2026-12-18T06:49Z
---

## Goal

The owner, 2026-12-18: "On joined buttons: hide separators on sides of a pressed or activated button (without a gap)."

## Done when

- [ ] In joined buttons, the separators on both sides of a segment that is pressed, or active (on, or with its popup open), are not drawn; the neighbours do not move and no gap appears where the separator was; a segment at either end has only its one separator hidden
- [ ] It holds by pointer press, by keyboard press, for an open popup and for a toggled-on segment, in light and dark, in both writing directions, with two segments next to each other both active; a behaviour or picture check holds it
- [ ] Nothing else about joined buttons changes; the workflow run read by the coordinator; landed on main; looked at from the Mac's renderer
