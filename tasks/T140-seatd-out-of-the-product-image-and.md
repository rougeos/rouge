---
id: T140
title: seatd out of the product image, and gamemode dropped or tamed
status: in-progress
owner: os coordinator
area: os
created: 2026-12-18
updated: 2026-12-18T05:46Z
---

## Goal

Two leftovers of the session layout (T085, spec 32 C1 and C5). Decided by the coordinator on 2026-12-18: logind is the only owner of seats and devices in the product; gamemode does not stay as it is.

## Done when

- [ ] seatd is out of the product image: the graphics test tool starts its compositor inside a logind session, and seatd is either gone or only in the TEST image
- [ ] gamemode is dropped from the image, or shipped with our own settings that leave the processor governor and the split-lock protection alone; the choice and its reason are in spec 24

## Log

- 2026-12-18T05:46Z started
- 2026-12-18T05:46Z Handed to an agent by the coordinator (brief names the task; own worktree and branch, never main)
