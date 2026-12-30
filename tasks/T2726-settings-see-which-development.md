---
id: T2726
title: Settings — See which development environments an editor can use and unlink one
status: queued
owner: apps-coordinator
area: apps
created: 2026-12-30
updated: 2026-12-30T05:20Z
parent: T498
---

## Goal

On the Environments page in Settings, show the environments linked to each app and where its commands run. Start with an editor linked to two environments on an M1 MacBook Air (D457, T2356).

Explain what linking shares before saving a choice. When removing one link, explain which commands stop and why the editor can still see folders until it closes. Keep the other link intact.

Kit owns the automatic offer in T2357. Software’s offer after installation stays with T508.

## Done when

- [ ] The owner has reviewed the page with a linked editor and a second environment.
- [ ] Read List and Links together. Show where commands run, keep a refusal distinct from a failed read and refresh after a change elsewhere.
- [ ] Link one environment and unlink just that environment. Confirm with a running editor on the installed system that its other link remains and folder access changes after reopening it.

## Log

- 2026-12-30T05:20Z OS confirmed the interface for T2356. Links returns stable environment IDs in the order linked. Read names from List. Commands run in the first linked environment.
  - OS is extending the requests file to signal link, unlink, rename and removal even without a pending question. At af9c5e2a16 it only reports requests. Read again after each change.
  - Always pass the chosen environment to Unlink. Explain that open editors keep folder access until they close.
