---
id: T278
title: Canvas: a large hot reload can leave the window blank (host errors: unknown node)
status: in-progress
owner: hot reload agent
area: kit
created: 2026-12-21
updated: 2026-12-21T03:00Z
---

## Goal

Found 2026-12-21 while adding a canvas entry: the owner's running canvas had an empty tree (its root held nothing but the overlay layer), so its window was blank. Its log showed a hot reload of 2171 modules (a landing pulled into the main checkout) followed by 287 host errors of the kind 'patch: unknown node N' and 'insert: unknown parent N'; a later reload of one file gave two more. Reopening the canvas cured it. Whether an app in dev mode can lose its tree the same way is not known.

## Done when

- [x] The sequence that empties the tree reproduced in a check (a large reload while batches are in flight), on Linux
- [ ] The cause found: the reload path, or the host dropping nodes that the reconciler still names
- [ ] Fixed, or the canvas reloads itself whole when the host reports an unknown node

## Log

- 2026-12-21T02:51Z started
- 2026-12-21T02:57Z Reading: dev mode runs the app through Vite's module runner; an update that no module accepts (a dead end at the app's entry, main.tsx) is a program reload: the runner clears every evaluated module and runs the entry again, the renderer's module (reconciler.ts) too. Hypothesis to prove: the second renderer instance starts node ids at 1 against a host that still holds the first's nodes, and renders into the first's root. Check written (apps/canvas/test/reload.py, part canvas-reload, shard 2); running it on the remote machine on unfixed code.
- 2026-12-21T03:00Z Reproduced on Linux (remote run 20261221-025800-a78e, unfixed code, canvas in dev mode on the components' entries): a component edit, the barrel with a component, an entry file added and deleted, and overlapping saves all keep the tree (262 nodes, 80 entries). An edit to a module nothing accepts (apps/canvas/src/state.ts, imported by the entry main.tsx) makes a program reload, and the tree drops to 4 nodes, 0 entries, 117 host errors, the first 'insert: unknown child 50' as in the owner's second log; it stays so, and a press no longer selects an entry. Many files at once: 15 program reloads, 87 host errors. Check fails today: 4 failures (program-reload, renderer, many-files, answers-after).
- 2026-12-21T03:00Z checked: The sequence that empties the tree reproduced in a check (a large reload while batches are in flight), on Linux
