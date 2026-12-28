---
id: T2202
title: Board: tasks that wait for something that has happened
status: done
owner: t2201-stale-blocks
area: kit
created: 2026-12-27
updated: 2026-12-27T21:44Z
---

## Goal

A task said "blocked" for a day after both things it waited for were on main (T933). 89 tasks of this area say what they wait for, and nobody looks at those lines again.

This goes through them once: which waits are over, and what each needs now.

## Done when

- [x] Each blocked task of the area has one line: its block still holds, or what has changed, with the commit, decision or image that shows it
- [x] What is finished is closed by the coordinator, what can go on is queued, and what needs a look on the running system is one list for the base's coordinator

## Log

- 2026-12-27T21:31Z started
- 2026-12-27T21:31Z Lists 1 to 5 written (build/t2201/result.md in the agent's worktree): the blocked lines of the area judged. Next: the list of what is decided, not built and has no task.
- 2026-12-27T21:34Z List six added to the result: 10 things decided or designed, not built, with no task. Result complete; with the coordinator.
- 2026-12-27T21:44Z checked: Each blocked task of the area has one line: its block still holds, or what has changed, with the commit, decision or image that shows it
- 2026-12-27T21:44Z checked: What is finished is closed by the coordinator, what can go on is queued, and what needs a look on the running system is one list for the base's coordinator
- 2026-12-27T21:44Z done

## Result

All 89 blocked tasks of the area were held against main, the decisions and the image.
- Eight are closed, eight can go on, ten say now what they really wait for.
- What needs a look on the running image is one list, sent to the base's coordinator.
- A sixth list came out of it: what is decided or designed and had no task. The first of them are begun: a key that switches windows (T2208), the desktop in the person's language (T2209), the first click (T2210), a menu bar that hangs (T2211).
