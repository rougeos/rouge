---
id: T2259
title: Files — Keep a waiting copy in the queue through a brief database lock
status: queued
owner: apps-transfer-claim
area: apps
created: 2026-12-28
updated: 2026-12-28T00:49Z
parent: T856
---

## Goal

In T2250 a third copy disappeared from the live queue when another writer held the database. Keep its place for one short wait if the claim could not even begin.

Ask the host again and require the same live request and a successful claim before starting. Leave moves, uncertain writes and restored history alone.

## Done when

- [ ] Cover the first lock and a second refusal with two readers. Check the order and count of actual starts.
- [ ] Check changed requests, host refusal, cancellation, Stop and Finish with T2258. Reopening must start nothing.
- [ ] Review the nonvisual change, read the Linux results on both architectures and land with Kit.
