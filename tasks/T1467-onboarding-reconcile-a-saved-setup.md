---
id: T1467
title: Onboarding — Reconcile a saved setup answer with changed defaults on return
status: done
owner: Setup resumption agent
area: apps
created: 2026-12-24
updated: 2026-12-24T13:22Z
parent: T497
---

## Goal

T964 tested reopening a draft. T1245 tested individual viewer choices. Compare those paths when a person visits Settings during setup, changes one type and returns to a preserved setup draft or reopens it.

## Done when

- [x] Use the existing private draft and Settings readers with generated choices. Trace the current default and stored answer through a late completion and a second session. Determine whether any automatic write could replace the person’s newer choice.
- [x] Keep the account and desktop untouched. No guest, real settings or preview changes. Identify the smallest safe handoff and distinguish a missing integration from a current fault. Keep grouped defaults and product choices open.

## Log

- 2026-12-24T13:18Z started
- 2026-12-24T13:18Z The earlier setup sample keeps one viewer answer in memory. The T964 draft simulates that answer in SQLite, separately from its real Mail and Calendar rows. Settings reads and saves one actual type at a time.
  - I will keep a draft and stored answer across two processes and delay a list and writer acknowledgement around a newer independent Settings choice.
- 2026-12-24T13:20Z In two matching replays, the first host write set Studio, then a fresh Settings visit explicitly chose Ink for JPEG. Both the first acknowledgement and an earlier list arrived late. No automatic write followed. PNG stayed Preview. The new process still read Ink and restored the separate setup answer, viewer draft and Mail selection with zero writes.
  - A negative control showed that the old setup revision alone can accept the draft locally despite the newer Settings choice. The transaction was rolled back. No current onboarding writer connects those stores.
- 2026-12-24T13:20Z Settings intentionally shares a pending list when refreshed. In the overlapping control that returned the older viewer. A fresh openableKinds call on return and a per-visit guard kept both the newer choice and an unavailable result safe from older replies.
  - Use explicit review in Settings and keep setup progress separate. No automatic writer or group rule is needed. Reproduce with bash build/t1467/replay. The writer delay is a delayed acknowledgement after an applied write, not a guarantee about commit order.
- 2026-12-24T13:20Z checked: Use the existing private draft and Settings readers with generated choices. Trace the current default and stored answer through a late completion and a second session. Determine whether any automatic write could replace the person’s newer choice.
- 2026-12-24T13:20Z checked: Keep the account and desktop untouched. No guest, real settings or preview changes. Identify the smallest safe handoff and distinguish a missing integration from a current fault. Keep grouped defaults and product choices open.
- 2026-12-24T13:22Z I repeated the four stages. The two writes were explicit. Reopening showed the newer viewer and original draft separately. The earlier list can be reused if a pending reader is refreshed in place.
- 2026-12-24T13:22Z done

## Result

On return, read the current choices independently and discard earlier visits. The generated setup revision alone can accept an outdated draft. It made no change to Settings. T497 still needs the live handoff.
