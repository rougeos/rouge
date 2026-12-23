---
id: T1000
title: Store — Compare the streaming catalog reader inside a worker
status: in-progress
owner: Store catalog agent
area: apps
created: 2026-12-23
updated: 2026-12-23T19:48Z
blocked: Waiting for the bounded hosted reader build. The replay and native baselines are complete.
parent: T989
---

## Goal

Kit T992 found that the Store can run one bundle in a worker. Compare the existing T989 streaming reader compiled to WebAssembly there with the native trial. This is a measurement, with no choice of delivery format yet.

Use only an already provisioned compiler target or a sanctioned Linux build. If neither is available, report the exact missing input and take the worker, memory and cancellation checks as far as possible independently.

## Done when

- [x] Establish the available pinned compiler and dependencies. Keep the comparison reproducible and offline. Never install a toolchain on the host.
- [ ] Compare results, memory, cancellation and time to the first 24 matches for both T516 samples. Document differences between the trial and the packaged Store.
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
