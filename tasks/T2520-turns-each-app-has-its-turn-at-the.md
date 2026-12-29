---
id: T2520
title: Turns: each app has its turn at the desktop, whatever number of connections it has
status: queued
owner: kit-coordinator
area: kit
created: 2026-12-29
updated: 2026-12-29T06:24Z
parent: T109
---

## Goal

Each app has its turn at the desktop, whatever number of connections it has.

Today the turn goes from one connection to the next (T109: `crates/wayland-backend`, `turns.patch`, and `CLIENTS_TURN` in `desktop/compositor/src/main.rs`). Here it goes from one app to the next, and among an app's own connections after that.

An app is what the limits count as one: all of its processes, connections and sandboxes together (`src/clients.rs`).

After the sixty-ninth joint branch.

## Done when

- [ ] The turn goes by app, and among an app's own connections in order. The desktop's own programs have theirs.
- [ ] The step `turns` also has one app with many connections, and was seen to fail without this.
- [ ] The change to the crate is in its patch, and `test/crate-check.py` is green.
- [ ] No real app starts more slowly than before.
- [ ] Checked by the coordinator and on main.

## Log

- 2026-12-29T03:25Z First part, before the turns by app: a long read of one connection is taken in parts. For the seventieth joint branch. The plan comes first.
- 2026-12-29T04:24Z assigned: kit-coordinator
- 2026-12-29T04:24Z Waits for a fresh agent: what is known so far is written down, and the work goes on with one piece at a time.
- 2026-12-29T04:25Z assigned: t2520-turns
- 2026-12-29T05:31Z A long read of one connection is taken in parts: built on kit/t2520-one-connection, handed to the Kit coordinator for review.
- 2026-12-29T05:31Z A long read of one connection is taken in parts: built and read (3248d322b8). Its own step is green on both renderers, 693 unit tests, six faults each seen red. The whole desktop run goes (52457084332).
  - Left: the time of a single very large picture, and Firefox and Chromium before and after.
- 2026-12-29T05:53Z assigned: t2520-rests
- 2026-12-29T05:53Z The whole desktop run (52457084332) is red in the task's own step, on both processors: after a program that closes with requests left, the compositor does not rest within 30 s; and with a window of many parts, another app draws a little slower than the limit.
  - An agent looks for the cause of the first.
- 2026-12-29T06:23Z A long read of one connection is taken in parts: kit/t2520-one-connection at fe073e3fa4, its checks run on hosted jobs gh-52461920455 and gh-52461944208. The whole desktop run is still to be started.
- 2026-12-29T06:24Z A long read of one connection is taken in parts: joined into kit/joint-70. Its step is green on both processors (five rounds and one); the whole desktop run goes on the joined tree.
  - What stays open: turns by app, and the start of real apps before and after.
- 2026-12-29T06:24Z assigned: kit-coordinator
