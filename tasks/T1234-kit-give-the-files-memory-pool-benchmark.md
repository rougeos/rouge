---
id: T1234
title: Kit — Give the Files memory pool benchmark its own data directory
status: done
owner: kit-coordinator
area: kit
created: 2026-12-24
updated: 2026-12-24T07:44Z
parent: T891
---

## Goal

In the shared 02425fd8d tree, the T522 pool benchmark creates a generated Home with 3,000 files but passes only HOME. T891 requires a private data folder matching the declared app ID. The separate memory benchmark already supplies it.

Prepare the directory under the benchmark’s own working folder. Keep generated data independent of installed data.

## Done when

- [x] Launch the Files part with its existing generated Home and no inherited XDG data directory. Confirm that it reaches the list, uses private state and leaves any installed window database alone.

## Log

- 2026-12-24T04:53Z Apps compared the two launch environments at 02425fd8d with the public appFolders reader and the Files manifest ID. A generated Home alone yielded no data. The private data folder prepared as in memory.py passed. The benchmark itself remains to run.
- 2026-12-24T04:54Z started
- 2026-12-24T04:57Z Repaired in 75a100f1c, in the next tree: the bench makes a data folder of its own for Files under its working folder, by the id Files declares.
  - Tried in gh-51513017796 (arm64, no inherited data folder): Files reaches its list of 3,000 files, scrolls, and writes nothing in the account's usual data folder.
  - It gives figures again, one round only: 91 MB private when open with the library's own pools, 56 MB with two.
- 2026-12-24T04:57Z checked: Launch the Files part with its existing generated Home and no inherited XDG data directory. Confirm that it reaches the list, uses private state and leaves any installed window database alone.
- 2026-12-24T04:57Z blocked: waits for the next tree to be on main
- 2026-12-24T07:44Z done

## Result

On main in a8c3bd2a7; the readings are in the task's log.
