---
id: T1439
title: Files — Bound thumbnail work while the cache is slow
status: in-progress
owner: Files thumbnails agent
area: apps
created: 2026-12-24
updated: 2026-12-24T12:23Z
parent: T524
---

## Goal

T1437 hands off a copy of the decoded pixels without waiting for a cache write. A busy drive might leave writes waiting while more pictures scroll by. Measure what can accumulate and keep visible work independent of storage.

Use an injected temporary store only. Do not select an eviction rule or change the view.

## Done when

- [ ] Measure how many writes and pixel bytes can wait across queues or windows when the store stops replying. Check that images still display and the originals close.
- [ ] If work can grow without a bound, prepare a small correction and a regression for a slow or rejecting store. Confirm saves resume after it recovers, and keep the normal path unchanged.

## Log

- 2026-12-24T12:22Z started
- 2026-12-24T12:23Z The signed worktree is at 24e6d0744. The existing two background slots cover reads only. I will hold all write promises open across two scrolling windows, count their live pixel buffers, then settle or reject them to check recovery. A separate stalled lookup will distinguish this from a blocked read.
