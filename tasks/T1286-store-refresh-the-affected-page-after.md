---
id: T1286
title: Store — Refresh the affected page after another update or a broken connection
status: in-progress
owner: Files session agent
area: apps
created: 2026-12-24
updated: 2026-12-24T06:39Z
parent: T851
---

## Goal

Apply the T1281 finding to the Store controllers. An automatic update, or a removal in another window, can change the installation without a request from this page.

Treat a gap in Watch as a reason to check local state. An unchanged list of jobs after a disconnect cannot rule out an expired operation. Keep the design and real service untouched.

## Done when

- [ ] Reconcile fresh completions and lost connections with local List and Access. Cover a changed build, removal, another page and returning during a read. Withdraw stale actions and reports, including while List is slow or fails. No duplicate Look, writes or polling.
- [ ] Keep the remembered work bounded, allow overlapping jobs and retain the existing one-reader behavior. Check both an unchanged heartbeat and an unchanged snapshot after reconnect. Verify the joint change with Kit on both Linux targets before landing.

## Log

- 2026-12-24T06:38Z started
- 2026-12-24T06:39Z I’m using T1279 with the T1254 Kit package overlay in a separate worktree. A break in Watch will trigger one local check on reconnect even when the jobs match. A fresh terminal job for another app will wait until its page is visited. Keeping the network lookup tied to an explicit selection.
