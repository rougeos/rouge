---
id: T2571
title: Lists and tables: the keyboard stands on a row when none is chosen
status: done
owner: kit-coordinator
area: kit
created: 2026-12-29
updated: 2026-12-29T14:08Z
parent: T2560
---

## Goal

The sidebar was repaired in T2560: with no row chosen, the ring is on its first row and not around the whole sidebar.

A list and a table still draw it around everything when no row is chosen, so nobody sees where the keyboard is.

One case is also open in the sidebar: when it is scrolled so that its first row is out of sight, no ring shows at all.

## Done when

- [x] With no row chosen, a list and a table show the ring on the first row that can be chosen, and Down, Return and Space choose it
- [x] A long list that is scrolled away from that row brings it into sight as the keyboard comes, in the sidebar too
- [x] Checked on both processors, and seen to fail without the change

## Log

- 2026-12-29T10:36Z assigned: t2571-first-row
- 2026-12-29T10:38Z started
- 2026-12-29T10:40Z 6f51b5b15b on kit/t2571-first-row: spot and scroll-in in selectable.ts and sidebar.tsx; the core's focus event now says it came by the keyboard. Hosted jobs running: arm64 gh-52502994296 (green) gh-52503025287 (base components), x86_64 gh-52503052572 (green) gh-52503078956 (base).
- 2026-12-29T11:46Z 6babf6f8b0 on kit/t2571-first-row: green on both processors (only: gh-52512700778, gh-52512754309, 24/0; full list at b0d0f09135: gh-52507418514 1000/0, gh-52507483481 893/0), base components red 14 of 24 (gh-52512728869, gh-52512782729). Finished; ready for the coordinator.
- 2026-12-29T11:46Z checked: With no row chosen, a list and a table show the ring on the first row that can be chosen, and Down, Return and Space choose it
- 2026-12-29T11:46Z checked: A long list that is scrolled away from that row brings it into sight as the keyboard comes, in the sidebar too
- 2026-12-29T11:46Z checked: Checked on both processors, and seen to fail without the change
- 2026-12-29T11:47Z Read by the coordinator and accepted for the 72nd build. The new part was seen red on both processors with the components of before: 14 of its 24 lines.
  - One addition is asked for: the focus event gets a type, so that an app can ask whether the focus came by the keyboard without a cast.
- 2026-12-29T11:53Z 9ba8ffdf25: the focus event has a type (FocusEvent, isFromKeyboard always present); gh-52513973539 arm64: typecheck 0, tests 288/0 and 254/0, first-row 24/0.
- 2026-12-29T11:53Z The focus event has its type now (9ba8ffdf25), checked on one processor. Ready for the 72nd build.
- 2026-12-29T11:53Z assigned: kit-coordinator
- 2026-12-29T14:08Z done

## Result

On main with the 72nd desktop build (5d1470103d). A list, a table or a sidebar with nothing chosen shows the keyboard on its first row.
