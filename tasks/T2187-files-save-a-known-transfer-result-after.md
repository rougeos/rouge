---
id: T2187
title: Files — Save a known transfer result after a temporary database lock
status: done
owner: apps-disk-queue
area: apps
created: 2026-12-27
updated: 2026-12-27T20:20Z
parent: T1207
---

## Goal

In T2177 a competing writer kept a finished transfer from recording its answer. The queue still knew what had happened. Before moving window state, try saving that observed answer once the writer releases the database. Never invoke a file operation again.

Use the private queue exercise and generated databases. Separate a temporary lock from a different request, a terminal answer already recorded, a newer database, a restored claim with no live result and a persistent refusal. Leave shutdown policy and the installed check open.

## Done when

- [x] Compare the current queue and a bounded attempt to record an observed answer before closing the original owner. Check what Quit sees and what survives two reopens. Count recorded starts and writes separately.
- [x] Prove that an old result cannot overwrite a different request or a committed answer. A restored claim alone starts nothing. Supply a runnable comparison and describe where the available identities or replies fall short.

## Log

- 2026-12-27T20:14Z started
- 2026-12-27T20:15Z The queue marks a job answered in memory before it writes and can tell Quit the work ended even when the write fails. The stored request has a session, an attempt and a batch. The current answer ignores the batch and discards the number of rows changed. I will retain the batch at submission and test both protections using generated requests.
- 2026-12-27T20:17Z The first 17 generated cases reproduced the lost answer. After a busy write, the current queue asked Quit to proceed with only a claim saved. One later save after release recorded the observed success or error and then requested Quit. Each producer started once. After two refusals the trial stopped writing and held Finish for observation.
- 2026-12-27T20:17Z A changed attempt produced a silent zero-row write in the current queue. In a deliberate replacement with the same session, id and request bytes but a new batch, the old queue wrote its answer on the replacement. The trial checked the original batch and left that row and both kinds of committed answer untouched.
- 2026-12-27T20:17Z checked: Compare the current queue and a bounded attempt to record an observed answer before closing the original owner. Check what Quit sees and what survives two reopens. Count recorded starts and writes separately.
- 2026-12-27T20:18Z The controls detected identical claim replacements by a second connection and on the original connection during the retry gap. The same guards also deferred two unrelated window changes. A database-wide counter is conservative and cannot identify a particular owner.
- 2026-12-27T20:18Z A snapshot taken while the original was copying contained exactly the same claim, but its two reopens started no work. The original saved its own result. Another connection could commit an answer while the live subscription still reported uncertainty, so the trial checked a fresh row inside the write transaction.
- 2026-12-27T20:19Z Verified 26 cases with 25 recorded starts, 39 answer attempts, six owner answer writes including the negative control, and zero restarts over 52 reopen checks. Both connections saw the same answer at each successful trial Quit. No later attempt occurred after the retry budget or owner expiry.
  - Keep a single live owner through the committed answer. A restored claim is evidence only. Shutdown policy and installed checks remain open.
  - Replay and limits are in build/t2187/README.md. Generated data and recording producers only. Ready for review.
- 2026-12-27T20:19Z checked: Prove that an old result cannot overwrite a different request or a committed answer. A restored claim alone starts nothing. Supply a runnable comparison and describe where the available identities or replies fall short.
- 2026-12-27T20:20Z I replayed all 26 cases. The current queue asked to quit while the database still showed 3 of 12 bytes. After a short lock, the trial saved the observed success or failure once and both connections agreed before Quit. No operation restarted across 52 reopens.
  - The batch replacement was injected. Normal submission generates a new batch and each retry advances the attempt. An identical restored row cannot establish live ownership.
- 2026-12-27T20:20Z done

## Result

One more attempt by the original live owner saved the observed result after a temporary lock. A changed request or different answer survived. A restored claim started nothing.
The trial used one simulated job at a time. An identical restored row needs independent proof of ownership. Persistent contention, shutdown behavior and installed checks remain open.
