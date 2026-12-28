---
id: T2260
title: Files — Follow a canceled disk copy through a busy database
status: queued
owner: apps-cancel-answer
area: apps
created: 2026-12-28
updated: 2026-12-28T00:49Z
parent: T2031
---

## Goal

T2255 found that retiring a copy while a writer held the database could leave an unstarted entry. Find out when an individual cancellation can be saved without ever starting that copy.

Compare an active queue, Finish and immediate shutdown. Keep the trial private and distinguish what still needs a real disk.

## Done when

- [ ] Reproduce or rule out the missing cancellation with a real writer and two readers. Check the saved result on reopening and count the starts.
- [ ] Test a bounded answer only if safe for an unchanged pending request. Include a changed row, repeated contention, a neighbor, Stop and Finish.
- [ ] Record the narrowest safe next step and its limits for T2031.
