---
id: T089
title: Accessibility update: fix the slow walk in the library's shared core, carried in our renderer fork
status: in-progress
owner: accessibility agent
area: kit
created: 2026-12-17
updated: 2026-12-17T22:04Z
parent: T088
---

## Goal

The owner chose option 1 of T088 (2026-12-17). With an assistive client reading a window, 70% of the accessibility update on a first visit is the library's shared core walking to the root for each node's inherited hidden flag, repeated at each level (T075's profile). Fix that walk in a patched copy of the library's consumer crate carried in our renderer fork: same thread, same tree for an assistive client.

## Done when

- [ ] The patch, with a test that the old and the new filter give the same result over deep trees with hidden ancestors, applied to the fork by the coordinator, with its patch note.
- [ ] The tree an assistive client reads is unchanged (the a11y checks pass; a dump before and after is identical).
- [ ] First visits with accessibility on, before and after, on hosted runners, with the numbers.
- [ ] Checked by the coordinator and on main.

## Log

- 2026-12-17T22:04Z started
