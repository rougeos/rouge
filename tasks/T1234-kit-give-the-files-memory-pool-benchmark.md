---
id: T1234
title: Kit — Give the Files memory pool benchmark its own data directory
status: queued
owner: kit-coordinator
area: kit
created: 2026-12-24
updated: 2026-12-24T04:53Z
parent: T891
---

## Goal

In the shared 02425fd8d tree, the T522 pool benchmark creates a generated Home with 3,000 files but passes only HOME. T891 requires a private data folder matching the declared app ID. The separate memory benchmark already supplies it.

Prepare the directory under the benchmark’s own working folder. Keep generated data independent of installed data.

## Done when

- [ ] Launch the Files part with its existing generated Home and no inherited XDG data directory. Confirm that it reaches the list, uses private state and leaves any installed window database alone.
