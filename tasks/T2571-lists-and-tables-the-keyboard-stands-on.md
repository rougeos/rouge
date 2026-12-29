---
id: T2571
title: Lists and tables: the keyboard stands on a row when none is chosen
status: queued
owner: kit-coordinator
area: kit
created: 2026-12-29
updated: 2026-12-29T08:56Z
parent: T2560
---

## Goal

The sidebar was repaired in T2560: with no row chosen, the ring is on its first row and not around the whole sidebar.

A list and a table still draw it around everything when no row is chosen, so nobody sees where the keyboard is.

One case is also open in the sidebar: when it is scrolled so that its first row is out of sight, no ring shows at all.

## Done when

- [ ] With no row chosen, a list and a table show the ring on the first row that can be chosen, and Down, Return and Space choose it
- [ ] A long list that is scrolled away from that row brings it into sight as the keyboard comes, in the sidebar too
- [ ] Checked on both processors, and seen to fail without the change
