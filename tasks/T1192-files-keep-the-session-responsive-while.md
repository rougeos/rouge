---
id: T1192
title: Files — Keep the session responsive while adding a large transfer group
status: in-progress
owner: Files session agent
area: apps
created: 2026-12-24
updated: 2026-12-24T02:56Z
parent: T856
---

## Goal

T1190 reproduced a delay of more than 200 ms when a session end arrived during the admission of 100,000 files. Most of that time passed before the closing handler could run. Find what occupies the JavaScript thread. Try a small change that makes the delay shorter without changing the current transfer contract.

Use generated inputs. Keep the current window design and system shutdown budget. Start in a separate trial and bring back the measurements before changing shipping code.

## Done when

- [ ] Separate time spent preparing the group, inserting jobs, publishing work and canceling it. Compare ordinary groups and 100,000 files. Measure the longest period the session cannot answer as well as total time.
- [ ] Show what happens when cancellation, replacement or shutdown arrives during preparation. Preserve order, original file identities and all-or-nothing admission. No partial group may reach a view or start a write. Record costs and remaining limits.

## Log

- 2026-12-24T02:55Z started
- 2026-12-24T02:56Z The large group repeats both parent identity copies, validates both paths for each job and allocates a progress meter per waiting transfer. I am timing the selection, Kit identity reads, queue insertion, host publication and shutdown separately using the T1190 fixture.
