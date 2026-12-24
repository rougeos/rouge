---
id: T1348
title: Files — Stop a stale Open or default choice when its browser closes
status: in-progress
owner: Files session agent
area: apps
created: 2026-12-24
updated: 2026-12-24T08:56Z
parent: T644
---

## Goal

T1300 found a retained callback that can read missing window state or reach Kit during browser close. T1339 and T1343 give the controller the lifetime of the exact browser that held the selection.

Use that lifetime for documents, groups and viewer choices. Leave any request already given to Kit alone. Keep the visible folder actions, desktop protocol and default policy unchanged. Use generated files and replies.

## Done when

- [ ] Replay the close gap with an actual FilesWindows instance before and after the change. Cover a suspended selection, one document, a group, viewer lookup, saving a default, cancellation and a replacement window. Check failed deletion and Quit. No new calls or missing-window exception from a closed browser.
- [ ] Keep submitted launches independent of closing. Count press use, exact names, group order, default writes and effects on another window. Verify types, structure and applicable checks on both Linux architectures. Separate forced callbacks from native input.

## Log

- 2026-12-24T08:55Z started
- 2026-12-24T08:56Z Replayed T1300’s 70 generated cases on signed c1cc6dbac. Forcing held document callbacks in the close turn raised Unknown Files window, sent a group or gave up a pending launch. A refused row deletion left the default action able to send Open and Save. There was no new launch from an ordinary queued response. Installed-app actions are a separate T1345 control.
