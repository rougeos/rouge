---
id: T538
title: CI: the Actions cache fell back to 10 GB and x86_64 builds went cold
status: in-progress
owner: coordinator
area: os
created: 2026-12-22
updated: 2026-12-22T16:12Z
---

## Goal

The repository's Actions cache fell from 32.7 GB to 10.8 GB on 2026-12-22, between 12:38 and 16:08 UTC, and its limit now reads 10 GB. GitHub evicts in order of last read: every x86_64 entry of main went (our elements, the kernel, Node, what freedesktop-sdk's cache cannot serve).

What it costs: a cold x86_64 image job builds Node from source (82 minutes measured) before anything else, so main's run on the desktop pin's merge, and the versions branch's last job, run for two to three hours instead of 34 minutes.

Done at once by the coordinator: the 4 to 5 GB entries that save only downloads (fdsdk-all) are no longer saved, by a switch in the workflow, so that what costs hours to rebuild fits in 10 GB; the one such entry left was deleted.

To settle: whether the rest fits for both architectures with branches at work, and the limit itself, which only the owner can raise.

## Done when

- [ ] The cache holds main's entries for both architectures after a run, measured, with the switch off
- [ ] A second run of main is warm on x86_64 (an image job near 34 minutes)
- [ ] The owner knows what the limit is, where it is set and what each choice costs
- [x] os/docs/ci.md says what holds while the limit is 10 GB

## Log

- 2026-12-22T16:12Z checked: os/docs/ci.md says what holds while the limit is 10 GB
- 2026-12-22T16:12Z Coordinator: found while asking why the versions run's last job had been in its build step for two hours.
  - Cache listing at 16:08Z: 9 entries, 10.8 GB, one of them x86_64 (the versions branch's own elements); the limit reads 10 GB (repos/.../actions/cache/storage-limit), retention 7 days.
  - The housekeeping job of run 51059433370 printed 32.67 GB in 35 entries at 12:38Z.
  - Main's x86_64 image job (run 51089909796, from 15:02Z) is in 'Build Node alone'; the versions run's image-products job (from 14:09Z) is in 'Build'.
  - GitHub's documentation, read in general terms: default 10 GB a repository; more needs a payment method and a limit set in the cache settings; an enterprise's setting caps its organizations', an organization's caps its repositories'; eviction by last read, oldest first. Whether joining an enterprise resets the limit: not stated; the timing says so.
  - Done: deleted the 5.0 GB fdsdk-all-aarch64 entry of main; FDSDK_ALL_SAVE='false' in base.yml on main (59841707, no run started); a watch deletes any fdsdk-all entry the run in flight saves (it started before the switch)
