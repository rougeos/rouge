---
id: T1059
title: Compositor: the fifth tree's pieces, read as one
status: done
owner: t310-lock
area: kit
created: 2026-12-23
updated: 2026-12-23T22:44Z
---

## Goal

Several pieces of the fifth tree touch the same code that draws and sizes windows: T1021, T1048, T796, T972, T980 and T983. Each was checked by itself.

They are read once more as one thing: do two of them do the same work twice, or does one undo another? The answer is a page of findings, no code.

## Done when

- [x] The findings are with the coordinator: what is done twice, what undoes what, or that nothing does

## Log

- 2026-12-23T21:36Z Read the whole compositor half once. Four points cannot be settled by reading: a size its client answers with another one, the launcher after a press on the desktop, small rounded windows under T1048, and what the clearing costs. One hosted trial on the tree as it is (arm64), nothing on a branch.
- 2026-12-23T21:42Z The findings are with the coordinator. Hosted trial gh-51443791298 (arm64, pixman) settled the four open points.
  - One undoes another: after a press on the desktop, opening and closing the launcher (T972) makes the window active again, against T560's rule.
  - Half closed: T983 drops a given size only if the client once had exactly that size; one that answers in steps is still sent it.
  - Done more than once: T1048's clearing runs for each window and at each change of focus, 0.07 to 2.05 ms a window.
  - The rest fits together: T1021 with T1048, T980 with T983, T956 with T983, T796 with all.
- 2026-12-23T21:42Z checked: The findings are with the coordinator: what is done twice, what undoes what, or that nothing does
- 2026-12-23T22:44Z done

## Result

Its findings are repaired, in the tree that landed today or in T455.
