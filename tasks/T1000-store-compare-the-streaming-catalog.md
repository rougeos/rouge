---
id: T1000
title: Store — Compare the streaming catalog reader inside a worker
status: in-progress
owner: Store catalog agent
area: apps
created: 2026-12-23
updated: 2026-12-23T19:45Z
parent: T989
---

## Goal

Kit T992 found that the Store can run one bundle in a worker. Compare the existing T989 streaming reader compiled to WebAssembly there with the native trial. This is a measurement, with no choice of delivery format yet.

Use only an already provisioned compiler target or a sanctioned Linux build. If neither is available, report the exact missing input and take the worker, memory and cancellation checks as far as possible independently.

## Done when

- [x] Establish the available pinned compiler and dependencies. Keep the comparison reproducible and offline. Never install a toolchain on the host.
- [ ] Compare results, memory, cancellation and time to the first 24 matches for both T516 samples. Document differences between the trial and the packaged Store.
- [ ] Record the evidence, route any build or package gap and leave the production decision open.

## Log

- 2026-12-23T19:44Z started
- 2026-12-23T19:44Z File inventory found Kit’s pinned 1.99.1 Mac standard library only. T989 retains its lock, native reader and local crate archive. No wasm32-wasip1 target is provisioned here. Requested a sanctioned Linux artifact through Apps. Proceeding with the isolated worker proof, no compiler or downloads.
- 2026-12-23T19:44Z Requested the pinned Linux build input from OS and Kit. Continue the worker and native replay while confirming target availability.
- 2026-12-23T19:45Z Verified the 19 archive checksums required by the T989 lock. Recorded the sample, source, lock and native reader digests. The worker comparison will keep native parsing and output replay separate.
- 2026-12-23T19:45Z checked: Establish the available pinned compiler and dependencies. Keep the comparison reproducible and offline. Never install a toolchain on the host.
