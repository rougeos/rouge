---
id: T1000
title: Store — Compare the streaming catalog reader inside a worker
status: done
owner: Store catalog agent
area: apps
created: 2026-12-23
updated: 2026-12-23T19:54Z
parent: T989
---

## Goal

Kit T992 found that the Store can run one bundle in a worker. Compare the existing T989 streaming reader compiled to WebAssembly there with the native trial. This is a measurement, with no choice of delivery format yet.

Use only an already provisioned compiler target or a sanctioned Linux build. If neither is available, report the exact missing input and take the worker, memory and cancellation checks as far as possible independently.

## Done when

- [x] Establish the available pinned compiler and dependencies. Keep the comparison reproducible and offline. Never install a toolchain on the host.
- [x] Compare results, memory, cancellation and time to the first 24 matches for both T516 samples. Document differences between the trial and the packaged Store.
- [x] Record the evidence, route any build or package gap and leave the production decision open.

## Log

- 2026-12-23T19:44Z started
- 2026-12-23T19:44Z File inventory found Kit’s pinned 1.99.1 Mac standard library only. T989 retains its lock, native reader and local crate archive. No wasm32-wasip1 target is provisioned here. Requested a sanctioned Linux artifact through Apps. Proceeding with the isolated worker proof, no compiler or downloads.
- 2026-12-23T19:44Z Requested the pinned Linux build input from OS and Kit. Continue the worker and native replay while confirming target availability.
- 2026-12-23T19:45Z Verified the 19 archive checksums required by the T989 lock. Recorded the sample, source, lock and native reader digests. The worker comparison will keep native parsing and output replay separate.
- 2026-12-23T19:45Z checked: Establish the available pinned compiler and dependencies. Keep the comparison reproducible and offline. Never install a toolchain on the host.
- 2026-12-23T19:45Z First controlled replay matched native output and first 24 rows on both T516 samples. Replacement during the first read ended each replay worker within 2 ms in this run. This is a worker and byte-bridge check only. The WebAssembly parser still lacks a built artifact.
- 2026-12-23T19:46Z Three sequential rounds on the two T516 catalogs matched 3,425 and 2,991 listings and all first-page and full-output digests. Native first 24 medians were 215.42 and 187.68 ms. The replay alone took 27.88 and 24.29 ms. It skips XML and gzip and cannot predict WebAssembly time.
  - All six canceled replay workers released their descriptors within 6.35 ms. Sampled Node peak was 129.84 MB. Byte limits and declared memory cap checks passed. The actual WebAssembly module, packaged Store and Linux measurements remain open.
- 2026-12-23T19:46Z checked: Record the evidence, route any build or package gap and leave the production decision open.
- 2026-12-23T19:46Z blocked: Waiting for an approved Linux build of the unchanged T989 reader for wasm32-wasip1 with a bounded memory maximum. Apps has the request. The offline worker proof is ready.
- 2026-12-23T19:46Z started
- 2026-12-23T19:47Z Kit approved preparation for an ephemeral hosted Linux job. Reviewed the hosted command format, public input restrictions, job files and size limit. Preparing a minimal source and locked build payload for Apps review only.
- 2026-12-23T19:47Z unblocked: Kit cleared the use of an ephemeral hosted Linux job. Prepare the build command and input for review without any changes to the local toolchain.
- 2026-12-23T19:47Z Prepared the public hosted command for Apps review. The 14,228-byte command is below the 60,000-character limit. Syntax checked and matched each of the three embedded files byte for byte with T989.
  - The job checks the 1.99.1 pin and file digests, adds wasm32-wasip1 only on the ephemeral runner, fetches the locked crates, then builds frozen with a 32 MiB linear memory maximum. It returns only the module. No local build or dispatch.
- 2026-12-23T19:47Z blocked: Waiting for Apps review and hosted dispatch. The actual module comparison remains open.
- 2026-12-23T19:48Z unblocked: Verified the script, reader and lockfile. Run the temporary WebAssembly build only on the hosted Linux runner from 90ce850c1, with input and compiler version checks. Compare against the exact native samples afterwards.
- 2026-12-23T19:48Z Hosted arm64 job gh-51422998394 is running on 90ce850c1. The WASI target stays inside that job. Check by 20:01 UTC.
- 2026-12-23T19:48Z blocked: Waiting for the bounded hosted reader build. The replay and native baselines are complete.
- 2026-12-23T19:50Z unblocked: Hosted build gh-51422998394 on 90ce850c1 passed all input checks and built the unchanged WASI reader. Verified the artifact digest locally. Size 2,404,676 bytes. Compare the two samples with the native baseline.
- 2026-12-23T19:50Z started
- 2026-12-23T19:51Z Verified the 2,404,676-byte hosted artifact against the expected SHA-256 and inspected imports before instantiating. Only args, environment sizes and values, fd_read, fd_write and proc_exit are imported. The harness will expose fixed arguments, empty environment, bounded memory copies and a local exit signal.
- 2026-12-23T19:51Z The first complete WebAssembly run on the x86_64 catalog matched native bytes, first 24 and all 3,425 selected rows. The input is staged into memory and closed before execution. Each instance gets only fixed arguments, blank environment and bounded in-memory I/O. Cancellation at midpoint and rejection of truncated data passed.
- 2026-12-23T19:53Z The unchanged WebAssembly reader matched the native byte stream, first 24 and all 3,425 and 2,991 selected rows in three rounds per T516 sample. On one Mac, first 24 medians in ms were native 226.95 / 205.50, cold module 307.45 / 298.79 and reused module 275.27 / 257.61. Labels are x86_64 and aarch64 catalogs. Only the artifact build ran on hosted Linux.
  - Fresh-process cold WebAssembly high water reached 150.04 / 144.16 MB. Module linear memory reached 1.25 MiB of its 32 MiB cap. All six midpoint worker stops completed within 0.89 ms. Truncated reads published no partial rows.
  - The signed Store, Linux runtime, packaging, grants and concurrent source retention remain unverified. No production format chosen.
- 2026-12-23T19:53Z checked: Compare results, memory, cancellation and time to the first 24 matches for both T516 samples. Document differences between the trial and the packaged Store.
- 2026-12-23T19:53Z blocked: Waiting for Apps review of the completed comparison. The delivery format remains open.
- 2026-12-23T19:53Z Reviewed the checked module imports, memory ceiling, input and output comparison, full transfer and cancellation results. T1003 asks about delivery. Production compiler support and installed Linux performance remain open.
- 2026-12-23T19:54Z done

## Result

Recorded the reader comparison on main in fc9fd3369. Both formats returned identical listings. Reusing the WebAssembly module took 48–52 ms longer than native for the first 24 matches. The tests ran on one Mac. Linux built the module.

T1003 covers the choice of format. Both options still need packaging, licensing and an installed test.
