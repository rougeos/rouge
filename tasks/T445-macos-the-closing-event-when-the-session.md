---
id: T445
title: macOS: the closing event when the session ends (log out, restart, shut down)
status: queued
owner: kit-coordinator
area: kit
created: 2026-12-22
updated: 2026-12-28T02:39Z
---

## Goal

On macOS, an app of ours gets no closing event when the session ends: a log out, a restart or a shut down. The renderer skips its cleanup step there, so a write the app holds for a moment (a debounced draft) is lost on exactly the paths an update or a restart takes.

Found in T432, which gives the event on a closed last window, a quit and a request to end. The table in kit/docs/app-structure.md says which exits give none.

A way to try, from T432's agent: answer the renderer's quit request with a deferral when the session is ending, run the closing event within its bound, then let the session end go on.

## Done when

- [ ] On macOS, a log out, a restart and a shut down each give the closing event with reason ended, within the same bound; seen on the macOS test machine.
- [ ] A handler that never returns does not hold the log out: the bound ends it.
- [ ] Checked by the coordinator and on main.

## Log

- 2026-12-28T02:39Z assigned: kit-coordinator
