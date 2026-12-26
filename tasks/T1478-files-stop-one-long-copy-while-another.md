---
id: T1478
title: Files — Stop one long copy while another finishes
status: in-progress
owner: Files transfer agent
area: apps
created: 2026-12-24
updated: 2026-12-24T13:39Z
parent: T797
---

## Goal

The Home trial T1471 spent nearly twenty seconds finishing a copy. Follow a Stop request through the actual Files queue while the other operation is still running. Verify what is left on disk and whether the reported result is true.

## Done when

- [ ] Use only generated files and process-private pins as in T1471 on one disposable arm64 guest, with the same bounded write cap. Observe when the queue allows cancellation, the response and time to finish. Do not bypass any refusal or modify the live system.
- [ ] Independently check the two original contents and both destinations, including temporary entries. Correlate final states with the queue after reopening. Keep a replay and confirm shutdown. Report any missing service support separately from the presentation.

## Log

- 2026-12-24T13:39Z started
- 2026-12-24T13:39Z The public queue accepts a current unfinished row during finalization. It immediately marks cancellation pending, leaving the result to Kit. Kit checks cancellation after the final sync and before publishing the name.
  - I will use one request to cancel a finalizing copy only while both native calls remain outstanding, then independently reopen the generated folders.
- 2026-12-24T13:39Z Prepared the same 96 and 128 MiB requests and 10 MiB/s private cap. All 30 bundled inputs match the reviewed tree. The first finalizing notification will trigger a fresh current-row lookup, with no retry if it cannot be used.
  - A second process will independently enumerate both private folders and hash each visible file after the queue exits. Host memory pressure is normal and disk headroom is 200 GiB.
