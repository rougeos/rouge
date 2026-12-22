---
id: T278
title: Canvas: a large hot reload can leave the window blank (host errors: unknown node)
status: done
owner: hot reload agent
area: kit
created: 2026-12-21
updated: 2026-12-21T23:29Z
---

## Goal

Found 2026-12-21 while adding a canvas entry: the owner's running canvas had an empty tree (its root held nothing but the overlay layer), so its window was blank.

Its log showed a hot reload of 2171 modules (a landing pulled into the main checkout) followed by 287 host errors of the kind 'patch: unknown node N' and 'insert:
- unknown parent N';
- a later reload of one file gave two more.

Reopening the canvas cured it. Whether an app in dev mode can lose its tree the same way is not known.

## Done when

- [x] The sequence that empties the tree reproduced in a check (a large reload while batches are in flight), on Linux
- [x] The cause found: the reload path, or the host dropping nodes that the reconciler still names
- [x] Fixed, or the canvas reloads itself whole when the host reports an unknown node

## Log

- 2026-12-21T02:51Z started
- 2026-12-21T02:57Z Reading: dev mode runs the app through Vite's module runner;
  - an update that no module accepts (a dead end at the app's entry, main.tsx) is a program reload: the runner clears every evaluated module and runs the entry again, the renderer's module (reconciler.ts) too.
  - Hypothesis to prove: the second renderer instance starts node ids at 1 against a host that still holds the first's nodes, and renders into the first's root.
  - Check written (apps/canvas/test/reload.py, part canvas-reload, shard 2); running it on the remote machine on unfixed code.
- 2026-12-21T03:00Z Reproduced on Linux (remote run 20261221-025800-a78e, unfixed code, canvas in dev mode on the components' entries): a component edit, the barrel with a component, an entry file added and deleted, and overlapping saves all keep the tree (262 nodes, 80 entries).
  - An edit to a module nothing accepts (apps/canvas/src/state.ts, imported by the entry main.tsx) makes a program reload, and the tree drops to 4 nodes, 0 entries, 117 host errors, the first 'insert: unknown child 50' as in the owner's second log;
  - it stays so, and a press no longer selects an entry. Many files at once: 15 program reloads, 87 host errors.
  - Check fails today: 4 failures (program-reload, renderer, many-files, answers-after).
- 2026-12-21T03:00Z checked: The sequence that empties the tree reproduced in a check (a large reload while batches are in flight), on Linux
- 2026-12-21T03:03Z Cause: packages/react/src/reconciler.ts kept its node ids (nextId), batch numbers, shared style ids and the window's root per module load, while the root lived on globalThis (__kitReactRoot) and the host for the thread.
  - A program reload (Vite's module runner, packages/cli/node/dev-worker.mjs: an update with no accepting module up to the entry clears every evaluated module and runs main.tsx again) loads the renderer a second time:
  - its render() found the old root and rendered into it with a fresh reconciler whose ids start at 1. Its creates replaced nodes the host already held, the old tree's removal then deleted them, and every later insert named a node the host no longer had ('insert: unknown child 50').
  - Fixed: ids, batch numbers, waiters and counters are the thread's (globalThis.__kitWindow);
  - a later load's render() has the earlier load unmount its tree, then mounts the app afresh ({"event":"remount"}).
  - Remote run 20261221-030147-7d39: the check passes (program reload: 1 remount, 262 nodes, 80 entries, 0 errors; many files: 15 reloads, 15 remounts, 0 errors).
  - Safety net added for dev mode (one remount on an unknown-node report, none again within 10 s); its check is running.
- 2026-12-21T03:03Z checked: The cause found: the reload path, or the host dropping nodes that the reconciler still names
- 2026-12-21T03:08Z Safety net built (dev mode only): an unknown node/parent/child report remounts the app once; a report again within 10 s is logged once as host-fault and left.
  - Remote run 20261221-030352-bcc4: reload.py all pass (program reload, renderer, many files: 0 host errors; remount-once-on-host-fault: 1 remount, 1 host-fault, no loop), worker.sh all pass, typecheck clean.
  - Also fixed in the reload path: apps/canvas/src/state.ts added one exit listener per load (MaxListenersExceededWarning after 11 reloads).
  - Pushed becd374a to kit/t278-hot-reload for the workflow's verdict.
- 2026-12-21T03:27Z Workflow run 50719017937 on becd374a (kit/t278-hot-reload) passed on arm64: build, unit-pictures, conformance, behaviour-1, behaviour-2 (holds the new part canvas-reload), the shard guard. x86_64 and macOS not run (nothing architecture-specific, no Rust changed).
  - Finished; ready for the coordinator to land. Not verified on macOS: the canvas there runs the same dev worker and renderer, and the same core tree, so the same path.
- 2026-12-21T03:27Z checked: Fixed, or the canvas reloads itself whole when the host reports an unknown node
- 2026-12-21T03:50Z Landed on main (signed) on run 50721408114, all 7 arm64 jobs green on the fix merged with the day's other change to the reconciler; the coordinator read the remount and per-thread state.
  - Not run on macOS: the same dev worker and renderer; the owner's canvas is reopened on it next.
- 2026-12-21T03:50Z The owner's canvas is reopened on main with the fix (243 entries, no host error). The watch on the canvas stays for now, to see it hold through the next landings.
- 2026-12-21T23:29Z done

## Result

On main since 2026-12-21 (run 50721408114); the owner's canvas has held through the day's landings with no host error.
