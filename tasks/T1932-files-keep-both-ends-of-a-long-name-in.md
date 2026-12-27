---
id: T1932
title: Files — Keep both ends of a long name in the Name column
status: queued
owner: Files table agent
area: apps
created: 2026-12-27
updated: 2026-12-27T03:06Z
parent: T866
---

## Goal

Apply the approved Similar Names example from T866 to the working browser. Keep both ends of long file names with the shared T861 table option. Leave the empty states with T951 and the sidebar fade with T1626.

The owner in T1626, 27 December 2026

“The file apps will need another case which is what happens when we want to truncate a large file name in the middle instead. I believe we already wrote some code for that.”

## Done when

- [ ] Check three names with a common start in the minimum window. Each revision and extension can be seen. Selection, the full accessible label and the original file identity remain intact.
- [ ] Review both appearances and the checks on both Linux targets, then land the Name column change on main.
