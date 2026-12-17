---
id: T084
title: Shorten the base run: 44 of its 55 minutes are set-up, not tests
status: in-progress
owner: os coordinator
area: os
created: 2026-12-17
updated: 2026-12-17T21:54Z
---

## Goal

A run on main takes 55 minutes, and nothing in it waits for a runner (jobs start within seconds). Its critical path is the x86_64 image job (22 min, of which 11 in a build where everything is already cached, 3 exporting, 4 on lint and measurements) followed by the slowest test job (32 min, of which only 11 are tests: 2 preparing the runner, 4 loading the images, 7 sealing, 8 installing to a disk). Measured on run 50008435163. Find where those minutes go inside each step and cut what can be cut without weakening a check, so that agents and the coordinator wait less for every change.

## Done when

- [ ] Each long step broken down from the logs, with the time of its parts
- [ ] Cuts proposed, each with the minutes it should save and what it risks
- [ ] The agreed cuts made on a branch, with a run that shows the new times

## Log

- 2026-12-17T21:54Z started
