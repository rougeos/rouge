---
id: T2039
title: Files — Keep a queued copy tied to both original mounts
status: done
owner: apps-disk-queue
area: apps
created: 2026-12-27
updated: 2026-12-27T12:04Z
parent: T2031
---

## Goal

T2033 found that the current queue omits mount information. Before connecting the OS service, try a small change to the actual Files queue in a private copy with generated data. Start with two requests waiting behind the same running transfer. Remove or remount one destination before its request starts.

Keep the other transfer running. Cover the handoff from the committed database row to the producer, a conflict retry and reopening the database. A reported copy belongs to the original attempt. Never remove a source or let an old request use a new mount.

## Done when

- [x] Use the current queue and SQLite request store. Reproduce the gap with generated data. Show whether a mount change before claim, while waiting or on a retry can make a producer use another disk.
- [x] Check a late answer, a second unaffected job and a fresh process. Keep live access out of stored history and report the smallest change that protects both endpoints, with replay steps and remaining limits.

## Log

- 2026-12-27T11:58Z started: Inspecting queue admission, SQLite claims, conflicts and restart behavior before trying both endpoint bindings in a private copy.
- 2026-12-27T11:59Z TransferRequests commits each group, then publishes a claim before starting the producer. A database reader can run during that claim. The queue needs to recheck both endpoints after the callback as well as before claim.
  - The request store serializes only the public attempt. The test will separate display locations from private opening objects, using identical root paths and cloned directory and item proofs.
- 2026-12-27T12:00Z The headless driver opened the real v7 Files schema through Kit LiveDb on SQLite 3.54.1 and a second observer connection. It runs separate baseline, candidate and restart processes under the Apps lock.
  - The private candidate keeps one live object per endpoint, carries only display text in the request and checks access before and after claim. A wake check can refuse dispatch until the opening is verified.
- 2026-12-27T12:01Z The same generated schedule made 12 producer calls on the original queue and 7 on the private candidate. All seven legitimate calls remained.
  - With path lookup simulated, five original calls reached a replacement slot. The candidate blocked all five after a remount while waiting, in each of two SQLite listeners, on Keep Both and on Retry.
  - A separate connection saw the four-row batch commit as one. Two jobs were claimed and two waited. The unaffected sibling completed and rollback started nothing.
- 2026-12-27T12:01Z checked: Use the current queue and SQLite request store. Reproduce the gap with generated data. Show whether a mount change before claim, while waiting or on a retry can make a producer use another disk.
- 2026-12-27T12:02Z A fresh process reopened 18 history rows. Two requests were claimed and one pending. It could claim none and started zero producers. The committed copy stayed final on attempt 2. A full byte count without an answer stayed unresolved.
  - The candidate stored display descriptions and no live roots or identity proofs. Checking after wake refused dispatch. Explicit Retry worked only on the same verified opening.
  - Run python3 -B build/t2039/run.py. The ignored notes and evidence describe the generated producer and remaining changes to pin both actual folders. No real media or UI was exercised.
- 2026-12-27T12:02Z checked: Check a late answer, a second unaffected job and a fresh process. Keep live access out of stored history and report the smallest change that protects both endpoints, with replay steps and remaining limits.
- 2026-12-27T12:03Z I reviewed the queue changes and reran the three processes. The simulated path lookup reached five replacements in twelve starts. Checking both original mounts before and after the database claim kept all seven legitimate starts and reached no replacement.
  - The new process kept all eighteen history rows and started no work. A final reply still belonged to its original attempt. The producer was simulated, so the next check must cover the actual handoff to Kit.
- 2026-12-27T12:04Z done

## Result

A queued copy can keep the original access to both volumes in memory. The trial checked both mounts before and after the SQLite claim. It refused all five simulated replacements and let the other seven attempts proceed. Restart restored history and started no copies.

This covers the queue. T2041 follows selection, the copy and refresh. Real volumes still require the OS and Kit work in T2034 and T2035.
