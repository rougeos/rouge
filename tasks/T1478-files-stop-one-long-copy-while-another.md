---
id: T1478
title: Files — Stop one long copy while another finishes
status: done
owner: Files transfer agent
area: apps
created: 2026-12-24
updated: 2026-12-24T13:42Z
parent: T797
---

## Goal

The Home trial T1471 spent nearly twenty seconds finishing a copy. Follow a Stop request through the actual Files queue while the other operation is still running. Verify what is left on disk and whether the reported result is true.

## Done when

- [x] Use only generated files and process-private pins as in T1471 on one disposable arm64 guest, with the same bounded write cap. Observe when the queue allows cancellation, the response and time to finish. Do not bypass any refusal or modify the live system.
- [x] Independently check the two original contents and both destinations, including temporary entries. Correlate final states with the queue after reopening. Keep a replay and confirm shutdown. Report any missing service support separately from the presentation.

## Log

- 2026-12-24T13:39Z started
- 2026-12-24T13:39Z The public queue accepts a current unfinished row during finalization. It immediately marks cancellation pending, leaving the result to Kit. Kit checks cancellation after the final sync and before publishing the name.
  - I will use one request to cancel a finalizing copy only while both native calls remain outstanding, then independently reopen the generated folders.
- 2026-12-24T13:39Z Prepared the same 96 and 128 MiB requests and 10 MiB/s private cap. All 30 bundled inputs match the reviewed tree. The first finalizing notification will trigger a fresh current-row lookup, with no retry if it cannot be used.
  - A second process will independently enumerate both private folders and hash each visible file after the queue exits. Host memory pressure is normal and disk headroom is 200 GiB.
- 2026-12-24T13:41Z The current finalizing row accepted Stop 100.341 ms into a 96 MiB copy. The other 128 MiB copy was still copying. The queue reported cancellation pending after 0.117 ms and returned after 0.131 ms.
  - Pending lasted 192 timer ticks. Kit answered canceled 19.574706 s after Stop. The queue then reported canceled and zero committed bytes at 19.574993 s. The other copy completed at 22.695639 s.
- 2026-12-24T13:41Z checked: Use only generated files and process-private pins as in T1471 on one disposable arm64 guest, with the same bounded write cap. Observe when the queue allows cancellation, the response and time to finish. Do not bypass any refusal or modify the live system.
- 2026-12-24T13:41Z A second process reopened the folders after the queue exited. Both originals and the 128 MiB destination matched generated hashes. There was no stopped destination or leftover temporary entry. The queue process had two anonymous destination files at Stop and none left at the end.
  - The guest stopped after 58.58 s. Its PID was absent, a second status check confirmed stopped and both locks were released. Offline replay passed twice with bash build/t1478/locked python3 -B verify.py.
  - The public controller supported Stop. The timings exclude browser controls, persisted queue recovery and a cancellation racing an already committed result.
- 2026-12-24T13:41Z checked: Independently check the two original contents and both destinations, including temporary entries. Correlate final states with the queue after reopening. Keep a replay and confirm shutdown. Report any missing service support separately from the presentation.
- 2026-12-24T13:42Z My independent replay matched all 240 snapshots and the recorded summary. Stop was pending for 192 ticks. The other destination appeared when its own copy finished. No interrupted destination or temporary names remained.
- 2026-12-24T13:42Z done

## Result

The queue accepted Stop on the first copy in 0.117 ms. It confirmed cancellation 19.575 seconds later. Both originals and the completed second copy matched on disk. The current sample does not show that wait. T1480 covers it.
