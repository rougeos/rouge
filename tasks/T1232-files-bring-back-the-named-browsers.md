---
id: T1232
title: Files — Bring back the named browsers together without mixing their state
status: done
owner: Files session agent
area: apps
created: 2026-12-24
updated: 2026-12-24T04:56Z
parent: T1113
---

## Goal

T426 proposes restoring several named browsers in one render. T1229 checked one at a time. Exercise the existing window rows together in scratch before the framework changes.

Check two saved folders, an unrelated older row and an unknown key. Repeat with one window already running. Use generated folders, a recording host and real Files components. Leave the native API and production launcher alone.

## Done when

- [x] Confirm that the same render can name two distinct browser roots and show the corresponding folders. Ignore unknown or repeated names, keep unrequested rows intact and cover an empty match.
- [x] Exercise selection, a resize, closing one window, a late callback, and a second request while the other remains open. Report what works with existing Kit and what still needs T426.

## Log

- 2026-12-24T04:52Z started
- 2026-12-24T04:52Z At b9d9fdca1 the launcher passes no saved key, and startFiles keeps one active browser. A second key without a path returns while that browser is open. T426 proposes a list of keys together.
  - I will compare the current helper against an isolated list of matches using the same Files screens, one cache, SQLite and Kit’s JavaScript renderer.
- 2026-12-24T04:54Z Mounted two real Files screens at once under one process cache. The first Kit host batch had both roots with the expected independent tables and sizes. An already open browser retained its root and choice when the other was added.
  - Both screens selected their own Shared.txt. A delayed selection proof lost to the newer choice. Closing one and delivering its retained callbacks left the other responsive, and unrequested rows stayed intact. Empty, unknown and repeated keys opened no extra browser.
- 2026-12-24T04:54Z checked: Confirm that the same render can name two distinct browser roots and show the corresponding folders. Ignore unknown or repeated names, keep unrequested rows intact and cover an empty match.
- 2026-12-24T04:55Z The five scratch cases passed. A late visit callback on the remaining browser was ignored after a newer choice, then a fresh visit opened the dismissed browser’s folder once under the survivor’s own key.
  - Kit’s existing ordinary launch handler received Activate before a held Open finished. Its default reply named the last of two new roots. This is expected today. T426 still needs the restore list and ordering with the next launch.
  - Replay with bash build/t1232/replay. See build/t1232/README.md for controls and limits. The recorder and selection observer were local stand-ins. No desktop, native restore or production changes.
- 2026-12-24T04:55Z checked: Exercise selection, a resize, closing one window, a late callback, and a second request while the other remains open. Report what works with existing Kit and what still needs T426.
- 2026-12-24T04:56Z Verified the trial sources and replayed all five cases. The result matched byte for byte. Two browser roots received the right listings in one batch. Adding a browser to an existing session kept its active sibling intact.
  - Kit’s ordinary launch path can answer with only one root. It delivered a concurrent Activate before mounting. Use the proposed restore message instead of interpreting two ordinary opens as a restore.
- 2026-12-24T04:56Z done

## Result

The existing Files launcher kept a single browser. The private restore handler mounted both requested windows with separate saved selections and sizes, ignored unknown and duplicate IDs and kept unrequested rows. Closing one left its sibling responsive to further changes.

The trial used generated identities and a recording host. Kit T426 still needs to supply the list and coordinate later requests. No native restart or production behavior changed.
