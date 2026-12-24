---
id: T1458
title: Files — Open two generated documents in the chosen viewer on arm64
status: done
owner: Files Open agent
area: apps
created: 2026-12-24
updated: 2026-12-24T13:08Z
parent: T644
---

## Goal

Follow T1454 past a saved viewer choice. Use the Files selection controller and the installed Kit route with two generated documents in a private test account. Check what the chosen test app actually receives.

## Done when

- [x] Check a live group once in order and compare with the request and the selected default. If the installed service cannot reach an isolated test handler, record the first missing step and leave the handoff unproven.
- [x] Keep the entire trial inside one bounded disposable guest with only generated files, test handlers and private preferences. No desktop changes, real viewers, extra permissions or network.

## Log

- 2026-12-24T13:01Z started
- 2026-12-24T13:02Z Kit gives one %F program both document paths in order through the signed-in account’s service manager. The installed native launcher and group API match main at 440823212.
  - I will restore the same private default fixture used in T1454 and let the chosen generated handler verify exactly which two paths and bytes it received. The unchosen handler also records any invocation.
- 2026-12-24T13:04Z One disconnected arm64 boot used the installed Kit 076c9059f and Files from 440823212. Settings chose B over seeded A. A fresh process found B in Settings and independently on both documents in Files.
  - The Files selection controller sent one request to openFiles. Its two ordered answers said delivered to B. The generated B handler ran once under the account’s user manager and checked both exact paths and contents, in reverse alphabetical order as requested.
  - Settings restored A and a fresh process confirmed it. The private preference bytes returned exactly and the account configuration metadata was unchanged. Stop and lock release completed in 28.41 seconds.
- 2026-12-24T13:04Z checked: Check a live group once in order and compare with the request and the selected default. If the installed service cannot reach an isolated test handler, record the first missing step and leave the handoff unproven.
- 2026-12-24T13:04Z Offline review passes with python3 -B build/t1458/check.py, covering the driver hashes, native replies, independent receipt and stopped guest. This exercised an ordinary valid group with a generated handler. It did not exercise a sandboxed viewer, focus or the T1435 invalidation path.
- 2026-12-24T13:04Z checked: Keep the entire trial inside one bounded disposable guest with only generated files, test handlers and private preferences. No desktop changes, real viewers, extra permissions or network.
- 2026-12-24T13:08Z done

## Result

Verified the receiver recording, two ordered replies and restoration of the original private preference. This confirms one grouped handoff. It does not exercise window focus or access inside a sandbox.
