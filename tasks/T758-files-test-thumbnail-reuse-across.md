---
id: T758
title: Files — Test thumbnail reuse across launches in a bounded cache
status: in-progress
owner: Preview window agent
area: apps
created: 2026-12-23
updated: 2026-12-23T11:16Z
parent: T524
---

## Goal

Try the retention decision in T682 in a generated private cache, separate from the window database. Use the existing Files queue and a controlled picture source. Keep the live application in memory until the OS exclusions are verified.

Measure repeated folder opens and actual on-disk size. The initial 32 MiB limit is a trial. Leave the storage format and the final budget open.

## Done when

- [ ] Compare cold and warm requests after a restart using generated images and a fresh process. Measure storage including overhead, deferred work and eviction. Keep Quick Look independent.
- [ ] Verify exact byte names and recheck current access, identity and freshness before reuse. Reject changed, replaced, deleted and inaccessible originals. Check interrupted and malformed cache entries.
- [ ] Report reproducible results, remaining platform dependencies and the implementation recommendation. No live thumbnail writes or changes to the design sample.

## Log

- 2026-12-23T11:14Z started: Testing T682 with generated files and a disposable cache under build. Using T711’s queue with a controlled source, separate processes and a 32 MiB trial limit.
- 2026-12-23T11:16Z First capacity trial hit a real bound. A 32,660,480-byte SQLite file used 33,660,928 allocated bytes on APFS, above the 32 MiB trial budget. Lowered the disposable database cap to 30 MiB, leaving room for allocation overhead.
  - After inserting 12,000 mixed 2× samples, 9,568 remained. All-square inputs retained 7,184. Allocation peaked at 31,973,376 bytes. The repeatedly touched row and latest insertion survived in both runs. A synchronous batch of 16 stalled for up to 190 ms, so the queue trial will isolate cache I/O.
  - T681 returns opaque pictures. Kit has proposed a separate call for validated pixel bytes. This experiment uses generated pixels and no live decoder.
