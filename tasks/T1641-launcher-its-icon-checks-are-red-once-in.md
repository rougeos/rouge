---
id: T1641
title: Launcher: its icon checks are red once in a hundred runs
status: queued
owner: kit-coordinator
area: kit
created: 2026-12-26
updated: 2026-12-26T12:31Z
---

## Goal

Two lines of the launcher's check about icons are red now and then on hosted runners, on branches that do not touch the launcher.

- launcher.icons.in-the-first-picture-of-the-results: once in 131 readings since 24 December. After typing p, none of the eight rows had its icon in the first picture, and nothing was being read at that moment.
- launcher.icons.two-frames-a-letter: once in 79. The letter c took three frames instead of two.

Either the check is too strict for a slow machine, or a person now and then sees rows without icons for a moment. The first is a repair of the check, the second of the launcher.

## Done when

- [ ] The cause of each is known, shown by a trial in which it can be made to happen
- [ ] The launcher or the check is repaired, and the line still fails when the icons are not read ahead
