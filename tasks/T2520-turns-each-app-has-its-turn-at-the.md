---
id: T2520
title: Turns: each app has its turn at the desktop, whatever number of connections it has
status: queued
owner: kit-coordinator
area: kit
created: 2026-12-29
updated: 2026-12-29T02:35Z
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
