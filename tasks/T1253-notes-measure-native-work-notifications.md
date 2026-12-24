---
id: T1253
title: Notes — Measure native work notifications for short saves
status: done
owner: Files dialog agent
area: apps
created: 2026-12-24
updated: 2026-12-24T05:37Z
parent: T978
---

## Goal

The protection tried in T1251 would announce and clear work once per successful edit. Measure what these transitions cost using Linux Kit and a generated SQLite workload. Determine what can be measured without the real login service.

Use an isolated test with no Notes preview, desktop session or account data. Keep actual session shutdown and force quit outside this measurement.

## Done when

- [x] Compare ordinary writes with brief registration and clearing through Kit. Check a burst and paced edits. Record the number of native calls, any observable thread starts and distribution of handler times. Distinguish a private or absent login service from an installed desktop.
- [x] Report an evidence-based recommendation for T978 and the smallest framework need if any. Do not adopt a new public API or change the preview.

## Log

- 2026-12-24T05:34Z started
- 2026-12-24T05:35Z A published Linux arm64 Kit module is already available from T1182. Its work registration and login-service line logic match the current path. The local guest has strace but lacks the dbus-daemon required by Kit’s stand-in. I’ll compare a private missing bus and a simulated sandbox root, without the guest’s system or session sockets.
- 2026-12-24T05:36Z The first untraced native pass made 2,000 calls for 1,000 fast writes and 192 calls for 96 writes spaced by 20 ms. On the standalone path the private PID counter advanced 45 and 96 times. It did not advance with either baseline or the sandbox marker.
  - A separate strace check matched 16 new IDs to 16 kit-work-line threads. Thirteen attempted the generated missing socket. No work threads or connections appeared with the marker. Timing excludes trace.
- 2026-12-24T05:37Z checked: Compare ordinary writes with brief registration and clearing through Kit. Check a burst and paced edits. Record the number of native calls, any observable thread starts and distribution of handler times. Distinguish a private or absent login service from an installed desktop.
- 2026-12-24T05:37Z The second native run agreed. In two standalone bursts, 1,000 guarded writes caused 45 and 59 new thread IDs. At 20 ms spacing both runs gave 96 for 96 guarded writes. Standalone paced median changed from 38.5–43.3 µs to 86.7–103.2 µs. Protected p95 was 308–364 µs. The Flatpak marker branch started no workers. Timing varied with the guest.
  - Recommend keeping synchronous Quit protection. Ask Kit to measure short reuse of the session-line worker across clears, while still dropping any active inhibition promptly. No public API change appears necessary. A live or simulated login service could change thread reuse and request cost.
  - Replay with bash build/t1253/replay. Independent strace validation uses the trace argument. No remote job, Notes execution, desktop session or login service.
- 2026-12-24T05:37Z checked: Report an evidence-based recommendation for T978 and the smallest framework need if any. Do not adopt a new public API or change the preview.
- 2026-12-24T05:37Z Replayed the published Linux arm64 module. Registering and clearing work started 96 threads for 96 spaced writes and 44 for 1,000 burst writes. The unprotected writes and the sandbox marker showed no thread starts. A separate trace identified 14 work threads and 13 attempts at the isolated missing service.
  - Median spaced writes took 72 µs without protection and 233 µs with it in this replay. The protected 95th percentile was 379 µs. This excludes real login service costs and timing in Notes.
- 2026-12-24T05:37Z done

## Result

Across three isolated Linux runs, every spaced standalone edit could start a new thread. The sandbox marker avoided those threads. The coordinator measured a median of 233 µs for a protected edit and 72 µs without it.

Keep the immediate Quit decision. Have Kit check how to reduce thread starts for short writes. These were generated SQLite writes with the real native module and a deliberately absent login service. They do not measure an installed Notes window.
