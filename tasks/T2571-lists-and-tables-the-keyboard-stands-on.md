---
id: T2571
title: Lists and tables: the keyboard stands on a row when none is chosen
status: in-progress
owner: t2571-first-row
area: kit
created: 2026-12-29
updated: 2026-12-29T10:40Z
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

## Log

- 2026-12-29T10:36Z assigned: t2571-first-row
- 2026-12-29T10:38Z started
- 2026-12-29T10:40Z 6f51b5b15b on kit/t2571-first-row: spot and scroll-in in selectable.ts and sidebar.tsx; the core's focus event now says it came by the keyboard. Hosted jobs running: arm64 gh-52502994296 (green) gh-52503025287 (base components), x86_64 gh-52503052572 (green) gh-52503078956 (base).
