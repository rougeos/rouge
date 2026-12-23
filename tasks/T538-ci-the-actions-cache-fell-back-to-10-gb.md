---
id: T538
title: CI: the Actions cache fell back to 10 GB and x86_64 builds went cold
status: done
owner: coordinator
area: os
created: 2026-12-22
updated: 2026-12-23T05:48Z
---

## Goal

The repository's Actions cache fell from 32.7 GB to 10.8 GB on 2026-12-22, between 12:38 and 16:08 UTC, and its limit now reads 10 GB. GitHub evicts in order of last read: every x86_64 entry of main went (our elements, the kernel, Node, what freedesktop-sdk's cache cannot serve).

What it costs: a cold x86_64 image job builds Node from source (82 minutes measured) before anything else, so main's run on the desktop pin's merge, and the versions branch's last job, run for two to three hours instead of 34 minutes.

Done at once by the coordinator: the 4 to 5 GB entries that save only downloads (fdsdk-all) are no longer saved, by a switch in the workflow, so that what costs hours to rebuild fits in 10 GB; the one such entry left was deleted.

To settle: whether the rest fits for both architectures with branches at work, and the limit itself, which only the owner can raise.

## Choice

The build cache on GitHub is back at 10 GB, and x86_64 builds went cold. Do you want it raised again?

What happened: the cache held 32.7 GB at 12:38 UTC today and 10.8 GB at 16:08. Its limit reads 10 GB again. GitHub deleted the entries read longest ago, and every x86_64 entry of main went. The first x86_64 build after that compiles Node from source: 82 minutes, where a warm image job takes 34 in all.

Why, as far as I can tell: you had raised the limit before. The organization moved under the enterprise account at about 13:25 UTC, and GitHub's documentation says an enterprise's cache setting is the most its organizations may set. It does not say that joining resets the limit; the timing says it did. I cannot read the organization's or the enterprise's setting with my token.

What I did already, so that we are not stuck either way: the two largest entries (4 to 5 GB each) only saved downloads, about 10 minutes a build. They are no longer saved. What is left is about 8.5 GB for both architectures, so it fits in 10 GB, but with almost no room: a work branch's own entries can push main's out again.

Where the setting is: the enterprise's Policies, Actions, Cache settings; then the same under the organization's Actions settings; then the repository's. The lower ones cannot go above the higher.

Not known: what GitHub bills for a GB above 10 on this plan; your earlier budget for it was 40 dollars.

1. Raise it to 40 GB at the enterprise and the organization; you then set the repository's to 40 (Recommended)
2. Leave it at 10 GB; live with a cold build now and then
3. Raise it to 20 GB: room for branches, not for the large entries

## Answer

- 2026-12-22T16:22Z wrote: I raised it to 100GB at the enterprise level.

## Done when

- [x] The cache holds main's entries for both architectures after a run, measured, with the switch off
- [x] A second run of main is warm on x86_64 (an image job near 34 minutes)
- [x] The owner knows what the limit is, where it is set and what each choice costs
- [x] os/docs/ci.md says what holds while the limit is 10 GB

## Log

- 2026-12-22T16:12Z checked: os/docs/ci.md says what holds while the limit is 10 GB
- 2026-12-22T16:12Z Coordinator: found while asking why the versions run's last job had been in its build step for two hours.
  - Cache listing at 16:08Z: 9 entries, 10.8 GB, one of them x86_64 (the versions branch's own elements); the limit reads 10 GB (repos/.../actions/cache/storage-limit), retention 7 days.
  - The housekeeping job of run 51059433370 printed 32.67 GB in 35 entries at 12:38Z.
  - Main's x86_64 image job (run 51089909796, from 15:02Z) is in 'Build Node alone'; the versions run's image-products job (from 14:09Z) is in 'Build'.
  - GitHub's documentation, read in general terms: default 10 GB a repository; more needs a payment method and a limit set in the cache settings; an enterprise's setting caps its organizations', an organization's caps its repositories'; eviction by last read, oldest first. Whether joining an enterprise resets the limit: not stated; the timing says so.
  - Done: deleted the 5.0 GB fdsdk-all-aarch64 entry of main; FDSDK_ALL_SAVE='false' in base.yml on main (59841707, no run started); a watch deletes any fdsdk-all entry the run in flight saves (it started before the switch)
- 2026-12-22T16:13Z asked: The build cache on GitHub is back at 10 GB, and x86_64 builds went cold. Do you want it raised again? What happened: the cache held 32.7 GB at 12:38 UTC today and 10.8 GB at 16:08. Its limit reads 10 GB again. GitHub deleted the entries read longest ago, and every x86_64 entry of main went. The first x86_64 build after that compiles Node from source: 82 minutes, where a warm image job takes 34 in all. Why, as far as I can tell: you had raised the limit before. The organization moved under the enterprise account at about 13:25 UTC, and GitHub's documentation says an enterprise's cache setting is the most its organizations may set. It does not say that joining resets the limit; the timing says it did. I cannot read the organization's or the enterprise's setting with my token. What I did already, so that we are not stuck either way: the two largest entries (4 to 5 GB each) only saved downloads, about 10 minutes a build. They are no longer saved. What is left is about 8.5 GB for both architectures, so it fits in 10 GB, but with almost no room: a work branch's own entries can push main's out again. Where the setting is: the enterprise's Policies, Actions, Cache settings; then the same under the organization's Actions settings; then the repository's. The lower ones cannot go above the higher. Not known: what GitHub bills for a GB above 10 on this plan; your earlier budget for it was 40 dollars. (1: Raise it to 40 GB at the enterprise and the organization; you then set the repository's to 40 (Recommended); 2: Leave it at 10 GB; live with a cold build now and then; 3: Raise it to 20 GB: room for branches, not for the large entries)
- 2026-12-22T16:14Z Coordinator: the other workflows hold nothing in the cache. The desktop coordinator checked kit.yml and desktop.yml (no cache step; the framework's renderer build is carried between runs as a run artifact, the compositor builds cold each run), and the apps use the framework's workflow. So the 10 GB is the image build's alone, and its about 8.5 GB is all that must fit
- 2026-12-22T16:22Z answered: I raised it to 100GB at the enterprise level.
- 2026-12-22T16:23Z Coordinator: the owner answered (read in this file): 'I raised it to 100GB at the enterprise level.' The repository's limit reads 50 GB now (repos/.../actions/cache/storage-limit), so nothing is left for me to set. Done on it:
  - FDSDK_ALL_SAVE is 'true' again on main; the notes in os/docs/ci.md now tell what happened and what holds whenever the limit reads 10 GB;
  - my watch that deleted fdsdk-all entries is stopped; it had deleted nothing beyond the first one;
  - main's run in flight (51089909796) started before the switch existed, so it saves every entry as before.
  - Left: read the cache after that run (both architectures' entries held), and see a second run warm on x86_64
- 2026-12-22T16:23Z checked: The owner knows what the limit is, where it is set and what each choice costs
- 2026-12-22T18:03Z Coordinator: at 18:03Z main's x86_64 image job (run 51089909796) is still in its build step, since 17:16Z; its Node step took 133 minutes (the artifacts freedesktop-sdk's cache cannot serve were built in it first). The x86_64 entries saved so far are listed in this entry's reading of the cache. Two full runs wait for that job's saves before they start (the desktop pin's branch and the versions branch), so that neither is a second cold build
- 2026-12-22T18:34Z Coordinator: 18:34Z, main's x86_64 image job: Node alone 15:03 to 16:56 (113 minutes), the framework's module 15 minutes, its tools 4, and the main build step running since 17:16. Saved so far on x86_64: Node, the module, the tools. The desktop pin's run and the versions branch's run wait for the rest (the kernel, our elements, what freedesktop-sdk's cache cannot serve)
- 2026-12-22T19:02Z Coordinator: a finding at 19:05Z that changes the plan. Main's x86_64 image job (run 51089909796) started at 15:02Z with a limit of 300 minutes, so it is cut at 20:02Z. Its main build step began at 17:16Z and has, from nothing: what freedesktop-sdk's cache cannot serve (111 minutes when measured, spec 08 section 4.3), the kernel, and all our own elements. That ends after 20:02Z by my count, and every save of that step comes after it: the job will most likely be cut with nothing saved but Node and the framework's two entries.
  - So waiting for it was the wrong call from about 18:30Z on; I held three landings behind it on an estimate I had not checked against the job's limit.
  - Done: the integration branch is pushed and its full run started (base/next b4c94e60, run 51143501673), with the image job's limit raised to 360 minutes, the most a hosted runner allows. Its x86_64 job has Node from the cache, so about three hours.
  - Main's run is left alone: if it does finish, its entries are saved and nothing is lost.
  - To fix so that it cannot happen again (not done): the kernel and the freedesktop-sdk elements built here get their own early steps with a save each, as Node has, so that a cut or a failure late in the job loses minutes and not hours
- 2026-12-22T20:05Z Coordinator, 20:05Z: main's x86_64 image job was cut at 300.6 minutes, as foreseen, with nothing saved after Node and the framework's two entries; the products job failed with it. Main's head (65d8a8a5) has no verdict on x86_64 and its tags did not move.
  - A second finding, which corrects my plan: GitHub gives a branch its own cache entries and the default branch's, never another branch's. So the entries the combined run (base/next) saves warm nothing but base/next. Only an x86_64 job on main that reaches its saves makes every branch warm again.
  - Done: main's cut jobs started again (run 51089909796, attempt 2). Node and the framework's entries are in main's cache now, so the build step starts within minutes and has about 200 minutes of the 300; it should save near 23:30Z and then give main's head its verdict.
  - Until then every other branch's x86_64 job is cold: no branch run is started before main's entries exist, but base/next's, which is already two hours in
- 2026-12-22T23:26Z Coordinator, 23:27Z: both cold x86_64 build steps are longer than the 197 minutes measured before (that figure predates Node, the compositor and the framework in that step): the combined run's has run 246 minutes (since 19:21Z, limit 01:02Z), main's attempt 2 has run 201 (since 20:06Z, limit 01:05Z). Neither has failed; neither can be read while its step runs
- 2026-12-23T00:32Z Coordinator, 00:32Z: the combined run's cold x86_64 build step succeeded after 310 minutes (19:21Z to 00:31Z), with 30 minutes left of its 360 for the saves. So main's second attempt, the same build with a 300-minute job, will be cut about ten minutes short at 01:05Z. The fix that keeps a cut job's work and the 360-minute limit are on main since 00:32Z (146addf4, T567); its run 51209027083 waits for the second attempt to end and starts then. What in that step takes 310 minutes is read from its log when the job ends
- 2026-12-23T00:48Z Coordinator: what the cold build step's 310 minutes are, from the job's log (run 51143501673): one element built at a time throughout (320 minutes of build time in 326 of wall time); 155 minutes on 54 freedesktop-sdk elements its public cache does not serve, 89 on the kernel, 69 on our elements, 8 on Nvidia's modules. The earlier figure of 197 predates the kernel 7.4 and the desktop's elements in that step. The structural question (build the cold pieces in parallel jobs) is a task of its own, queued: a warm run is not affected
- 2026-12-23T01:10Z Coordinator, 01:10Z: a correction. Main's second attempt was NOT cut: its build step ended at 00:19Z after 253 minutes (the combined branch's took 310, on another runner and a larger tree), it saved the kernel, our elements, freedesktop-sdk's missing pieces (2.9 GB) and its full set (5.8 GB) by 00:38Z, and every job that ran is green. I had forecast a cut from the other run's time without reading this one again after 00:16Z. Main's x86_64 entries exist; branches may run. The next run on main (51209027083, with T567) will show whether a second run is warm
- 2026-12-23T02:13Z Coordinator: main's second attempt (51089909796) ended cancelled at 360.5 min. Its x86_64 image job and every test job were green and the caches are saved; the one job cut is the product images (x86_64), by the six hours a job may run: it started at 20:05Z, waited four and a half hours inside itself for the image job, then built cold from 00:38Z (it had restored the caches at its start, when they were empty) and was cut at 02:05Z. So 65d8a8a5 has no dev image and no installer from main.
  - A finding for T592: on a cold run the products job cannot succeed as built, since its wait counts against its own limit and its caches are read before the wait. On a warm run neither matters.
  - The next run on main (51209027083, 146addf4) started at once and reads the caches saved at 00:38Z
- 2026-12-23T02:57Z Coordinator: main's run 51209027083 (146addf4) is read: green on every job, the dev and lab images published. Its x86_64 image job took 17.9 minutes and its aarch64 one 14.4: warm on both. Measured after it: the repository's cache holds 32 entries, 32 GB in all, of which main's are about 19.5 GB for both architectures (the freedesktop-sdk pieces 3.0 and 3.1 GB, the full sets 6.1 and 2.9 GB, our elements 0.9 and 1.1 GB twice each, the kernels, Node and the kit parts), far under the 100 GB the owner set. The fault is closed. What it taught is in os/docs/ci.md and in T592 (a cold build must fit one run)
- 2026-12-23T02:57Z checked: The cache holds main's entries for both architectures after a run, measured, with the switch off
- 2026-12-23T02:57Z checked: A second run of main is warm on x86_64 (an image job near 34 minutes)
- 2026-12-23T02:57Z done
- 2026-12-23T04:58Z Coordinator, after this task was closed, for the record of main's runs: run 51241183164 (ca0cc716, the sound service's merge) was green on every build and test job and red on one, the start of the aarch64 dev disk under emulation: the kernel died twice on one disk (init killed, then a write fault in the kernel's memset on the memory-set instructions that QEMU's 'max' processor offers), with the same kernel that had started on the runs before. Nothing in that merge is in that path. So latest did not move for that commit. Fixed in the test: the emulated processor is a fixed model (neoverse-n1), and a failed start names a dead kernel. Pushed to main, whose run also republishes
- 2026-12-23T05:48Z Coordinator: the fix of the aarch64 start is confirmed on main's run 51251845661: on the fixed processor model the disk reached its login in 97 s under emulation and the job took 3.4 min; latest moved
