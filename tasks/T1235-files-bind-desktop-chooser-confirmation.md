---
id: T1235
title: Files — Bind desktop chooser confirmation to its own shown window and input
status: in-progress
owner: Files dialog agent
area: apps
created: 2026-12-24
updated: 2026-12-24T04:56Z
parent: T948
---

## Goal

Kit T949 supplies onShown and mayConfirm on the next shared build. Connect them to the nonvisual desktop chooser contract from T1069. A gesture meant for another window must not open, save or replace a file. Cancel and Escape stay immediate.

Use the real Kit input and window code with a recording host and generated choices. Keep the portal route disabled. T659 still holds the design, so leave the preview and its visuals alone.

## Done when

- [ ] Expose a stable per-request window identity and its presentation callback. Only the current shown chooser and a current choice can confirm on a valid input, including Replace. Guard before starting any async work. Keep direct internal transfers and cancellation working.
- [ ] Exercise the real public Kit guard, shown events, repeated and stale gestures, caller changes, held input and a pending check. Cover a reused ID, no gesture and quick cancellation. Keep visual approval, native timing and the installed portal check separate.
- [ ] Review the change and verify the joint tree on both Linux architectures before landing.

## Log

- 2026-12-24T04:56Z started
