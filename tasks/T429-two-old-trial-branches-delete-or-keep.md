---
id: T429
title: Two old trial branches: delete or keep
status: done
owner: coordinator
area: os
created: 2026-12-22
updated: 2026-12-22T13:42Z
---

## Goal

Two old OS work branches hold work that was never meant to merge, and a branch that is not merged is never deleted without the owner's word.

- base/kit-element (2026-12-18, 3 files): the first trial of building the framework's native module as an element (T074). The elements on main replaced it.
- base/bootc-cuts (2026-12-20, 6 files): the power-cut trial on the updater's writes (T270), pushed as a trial never to be merged. The fix it led to is on main as a vendored patch; its tables are in T270's log.

A third, base/esp-pieces (a variant's boot pieces on the EFI partition, stage 1, T261), is work in waiting and is kept.

## Choice

Two old OS branches hold trials that were never meant to merge: base/kit-element (the first trial of the framework's module as an element, replaced by the elements on main) and base/bootc-cuts (the power-cut trial behind the updater fix, whose results are in T270's log). May I delete both, with their cache entries? Nothing on main or on a branch in work uses them.

1. Yes, delete both
2. Keep both

## Answer

- 2026-12-22T13:42Z option 1: Yes, delete both

## Done when

- [x] The owner has said delete or keep, and it is done

## Log

- 2026-12-22T04:30Z asked: Two old OS branches hold trials that were never meant to merge: base/kit-element (the first trial of the framework's module as an element, replaced by the elements on main) and base/bootc-cuts (the power-cut trial behind the updater fix, whose results are in T270's log). May I delete both, with their cache entries? Nothing on main or on a branch in work uses them. (1: Yes, delete both; 2: Keep both)
- 2026-12-22T13:42Z answered: option 1 (Yes, delete both)
- 2026-12-22T13:42Z Coordinator: the owner's answer read here ('Yes, delete both'). Deleted on GitHub with their cache entries: base/kit-element (its head was fb64ba06) and base/bootc-cuts (1a113836). The commits stay reachable by those ids for as long as GitHub keeps them; nothing on main used them
- 2026-12-22T13:42Z checked: The owner has said delete or keep, and it is done
- 2026-12-22T13:42Z done
