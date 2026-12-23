---
id: T707
title: Files — Keep each Open and Save request independent of the browser
status: in-progress
owner: Files actions agent
area: apps
created: 2026-12-23
updated: 2026-12-23T10:00Z
parent: T659
---

## Goal

Use the real folder cache in the Files process for independent requests. A caller can go away before the first listing or while choosing. The other caller and any browser window must keep working.

Implement only the in-process behavior settled in D509. Leave the design in T659 and the choice of transport in T692. Do not grant access or write a file.

## Done when

- [ ] Open two requests against one folder. Keep their navigation, selection and pending Save names separate from each other and from any browser.
- [ ] Check cancellation before a list arrives, a stale confirmation, a lost caller, closing both requests and starting a new one. Return one outcome per request, with a target only on confirmation.
- [ ] Review the Files code and land after checks pass on both architectures. Document the remaining work for the actual dialog and its caller.

## Log

- 2026-12-23T09:59Z started
- 2026-12-23T10:00Z Started in a clean worktree from main 71f31c387. Reusing FolderCache subscriptions and its preparation step for each folder visit. Keep each request’s visible listing, history, selection and typed name separate. The controller will accept cancellation through an AbortSignal and return a Home-relative target only on confirmation.
