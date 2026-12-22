---
id: T320
title: CI: ten minutes off every run of main (image job split, tamper waits, accounts O)
status: done
owner: coordinator
area: os
created: 2026-12-21
updated: 2026-12-22T03:58Z
---

## Goal

About ten minutes off every run of main, from the weekly review (T259).

(1) The x86_64 image job heads the critical path (14 to 25 minutes warm) and composes three images one after another: product 2:29, TEST 2:58, Nvidia 2:39. Most test jobs need only the TEST image: the product and Nvidia images go to a job of their own.
(2) The tamper tests wait the whole limit for a login that must not come: 14.1 of 16.0 minutes in tamper-1, 10.1 of 12.7 in tamper-2, where a normal login comes in 17 s. They end on evidence (a second kernel start, the firmware's refusal), with the full wait kept as the fallback, and a check seen to fail first so that the test is not weakened.
(3) accounts O ends last in half the runs (21.5 to 27.9 minutes): its Flatpak part (FP 419 s, F4 83 s) or the services part (185 s) moves to another job; why F2 spends 245 s installing a tiny app is looked at.
(4) On main, a run red on a test unrelated to its change has only its failed jobs run again; checked once that the tag rule reads the second attempt.

## Done when

- [x] The test jobs start without waiting for the product and Nvidia images, and the lab tag's rule still requires them The tamper tests end on evidence; a tampered image that does reach a login still fails them No test job of main ends more than three minutes after the others, over five runs

## Log

- 2026-12-21T13:15Z Coordinator: a limit found by the desktop's coordinator on run 50795208818 (base/kit-play): the integrity graphics job sat 38 minutes in its first download-artifact step, where the same job took 13 minutes in the run before; every other job had passed. It was cancelled and its failed jobs started again.
  - No download-artifact step in our workflows has a time limit of its own, so a stuck download holds a job until the job's limit (60 minutes).
  - The cut: timeout-minutes of about 5 on each download step, with one retry. It would have cost 5 minutes instead of 38 (60 if left alone)
- 2026-12-21T14:58Z Coordinator: a limit measured on T262's branch (run 50805086923): after merging a main that had changed bootc, the x86_64 image step took 34 minutes against 17 to 22, because the branch's cache restore matched the branch's own older entry, from before the change, and bootc was built again (20 min). The next run on the branch took 21.8 min. So a branch pays one cold build of whatever heavy element main changed, each time it merges main.
  - The cut: when a branch's own entry is older than main's newest, restore main's (or both); to measure before building
- 2026-12-21T23:32Z started
- 2026-12-21T23:41Z Agent: started on base/ci-cuts. Baseline, main run 50915238670 (55.5 min):
  - x86_64 image job 21.4 min (Build 700 s for the three images and the sealing tools, export 203 s)
  - tests start at 21.6; last test job ends at 50.4 (accounts O), dev tag ends at 55.5
  - the lint, lab and dev disk chain ends at 40.8
- 2026-12-21T23:41Z Agent: part 1, design. The TEST stack holds the product and Nvidia stacks, so the product images need nothing the TEST image does not, but their own layers.
  - a new job composes them after the image job, from the entries it saved; oci/stack.bst (a stack, not in any entry) joins the cache list so it is not built twice
  - the integrity groups that boot a product image (product, and PC, which leaves memory for a group of its own) run in a second call of integrity.yml that waits for the new job; the others start with the TEST image
  - expected: tests start about 6 min sooner; the product half and the lint, lab and dev chain then end near 45 min
- 2026-12-21T23:46Z Agent: part 1 pushed (c210ff2f), selective run 50928416078: [lint] [integrity:product,credentials,tamper-2].
  - checks run before the push: ci-plan self-test and lab-tag self-test pass
  - lab-tag's new check (the tag jobs need every job of the rule) seen to fail first with the two new jobs taken out of lab-tag's needs
- 2026-12-21T23:50Z Agent: part 2 committed (75b6a2c8): the tamper tests end on the evidence of refusal, then wait 20 s more for a login; with no evidence the whole wait is kept.
  - patterns read from run 50915238670's serial logs; on its 47 logs each matches only its own cases, and none matches a log with a login
  - unit checks in os/tests/test_harness.py (TamperWaits); the one for a login after the evidence seen to fail with the 20 s wait removed
  - on real machines, against main's images (run 50915238670): integrity run 50928933319 (the change) and 50928979378 (a CONTROL commit, since reverted, that boots the untampered image in every tamper case: each case expecting no login must fail)
- 2026-12-21T23:53Z Agent: part 3 committed (66b..., see branch): after a build, F4 goes to short-1 and SV to short-3; O keeps O and FP (all four in full mode by hand).
  - O ended last in all four main runs read (27.8 to 30.9 min, 4 to 8 after the next job)
  - F2's 245 s: not the install. flatpak looks for the runtime in every enabled remote, flathub too, and the guest's DNS lookups time out one after another (the network is QEMU's restrict=on, which drops packets); the local install itself takes under 1 s. The remotes step loses about 65 s the same way. Reported, not fixed: the cause is Flatpak's lookup and the test's silent network
- 2026-12-21T23:53Z Agent: part 4: checked on base run 50711155166 (a re-run of failed jobs): the failed group, the call's verdict and the lab tag job ran again; passed jobs kept their results and outputs.
  - the tag rule reads the second attempt; no workflow change. Written in os/docs/ci.md (7c52db1e)
- 2026-12-21T23:53Z Agent: correction: part 3's commit is 508b999e, not the id written above.
- 2026-12-22T00:04Z Agent: part 2 proven by two dispatches of integrity.yml on the TEST image of base run 50915238670:
  - the change (75b6a2c8, run 50928933319): green; each expect-no-login case ends on its evidence (3 to 23 s) plus 20 s of grace; T1 62 s (was 482), T4 81 s (363), T3 44 s (242), T7 49 s (142), T5 24 s (121), T6 28 s (122)
  - the CONTROL (6a4ee2e4, nothing tampered, run 50928979378): red, as it must be; T1a, T1b, T3, T4a to T4c, T5, T6 and T7b each failed on a login after 18 to 19 s; T7a (a login is right) passed
  - 928edb27 reverts the control; the tree is 75b6a2c8's
- 2026-12-22T00:21Z Coordinator: a measurement for this task. At 00:21Z on 2026-12-22 the organization's limit was reached: 60 jobs in progress and 34 waiting for a runner, across 20 runs in flight (5 of the OS workflow, 15 of the desktop's two). main's own run on the T262 merge had a lint job waiting 4 minutes for a runner, and desktop runs created at 00:12 to 00:17 had not started. Both teams had started many agents at once after the model limit was lifted. What is this task's to give: fewer and shorter jobs per OS run
- 2026-12-22T00:23Z Agent: the coordinator's question on merges of main (the desktop's fault): checked, base.yml does not have it in practice.
  - the 25 base runs started on a work branch by a merge of main in the last 200 runs: in every one the branch's own difference from main, in the workflow's paths, was 3 to 30 files, so each combined tree was new and its run was a real one (example: run 50779423441, base/bootc-sync, 66 files from main and 5 of its own)
  - why: a work branch runs only because it changes base.yml's branches line, and the path filter reads the pushed commits; a merge that brings main's files in always comes with the branch's own files
  - the one case left: a branch whose own work has all landed and that merges main again would run in full for nothing; none in 200 runs, so no change to the plan job
- 2026-12-22T00:49Z Agent: part 1's first run (50928416078, c210ff2f, lint and the product half named): green.
  - image job 13.4 min (TEST only); the products job after it 17.3 min, of which 6.7 restores, imports and a check before an 8.6-minute build; it built the 9 product-only elements and none of the TEST image's (no Built twice)
  - the TEST half's tests started at 13.6 min; the product half (product, credentials) and the x86_64 lint passed after the products job
  - too slow as it stood: the products job ended at 30.8 min, and lint, the lab disk and the dev disk wait for it. So it now starts with the run, restores freedesktop-sdk's entries while the image job builds and waits only for its saves (78aa2d6f)
  - the org's limit was reached during the run: lint waited 4.5 min for a runner; artifact downloads took up to 8 min in the product half (32 s at midnight)
- 2026-12-22T00:50Z Agent: pushed 78aa2d6f (products job waits for the saves) and 1d34b2da, a PROOF commit to be reverted: the products job fails on purpose; run 50938784242 ([lint] [dev]) must show lint x86_64, the dev x86_64 job and the dev tag stopped.
- 2026-12-22T01:05Z Agent: proof run 50938784242 so far: the products job failed (on purpose); lint x86_64, the lab disk, the dev x86_64 job and the product half were skipped. The dev tag waits for the aarch64 dev job; it cannot pass, as it requires the x86_64 dev job's success.
- 2026-12-22T01:30Z Coordinator: a bottleneck found tonight by reading why the Mac variant's job took 89 minutes (run 50929317508). The Actions cache was at 48.8 GB of its 50 GB limit, so GitHub evicted by least recent use, and what went was the variant's kernel entry: 135 MB that cost 79 minutes to build again.
  - At the same time main held 9.6 GB of superseded base-layer entries, unused for 17 hours, and old generations of the kernel, Node and kit entries: the housekeeping job deletes only the entries of merged or deleted branches.
  - Done at once: eight superseded entries on main deleted by hand, 10.0 GB freed. Asked of this task's agent: housekeeping that deletes superseded entries per branch and kind, by use.
  - Second finding: a hand-started run for a variant is a full run of 25 jobs for one job's verdict; asked: a way to run the variant job alone
- 2026-12-22T01:35Z Agent: proof run 50938784242 done: with the products job failed, lint x86_64, the lab disk, the dev x86_64 job, the product half and the dev tag were all skipped (the lab tag too, as on any branch).
  - ced22064: the coordinator's second ask, a run by hand for a variant alone (input variant-only: the plan and the variant job, nothing else); ci-plan self-test cases added; docs in os/docs/ci.md and hardware-variant.md
  - 02725f95 reverts the proof; the full run, no words, is 50945892855
- 2026-12-22T01:35Z Agent: the coordinator's first ask (the cache evicting the wrong entry), read, not built; ranked in the report.
  - why main holds two freedesktop-sdk keys: the fdsdk-all entry under c759 was exported without the keys the restored fdsdk entry (d80a, 316 refs, 5.1 GB raw) already held, so the d80a entry is live: each image job restores it by prefix (no c759 entry exists on main) and needs it. Deleting it by name would send main back to building freedesktop-sdk's unserved elements.
  - the image job keeps two entries a family a ref on purpose (gh-cache prune ... 2); at 01:33 the cache held 41.8 GB in 40 entries, 21.3 on main
- 2026-12-22T01:46Z Agent: full run 50945892855 under way: image job 10.1 min; the products job started with the run, waited 249 s for the image job's saves and was building by 8.5 min; every TEST-half test job started at 10.1-10.2 min.
- 2026-12-22T02:19Z Agent: full run 50945892855 (02725f95, no words): green, 41.0 min on the branch (no lab or dev jobs there).
  - image x86_64 10.0 min (TEST only; main's last was 21.4 with three images); products job 17.2 min from the run's start, waiting 249 s for the saves; nothing built twice
  - every TEST-half test job started at 10.1 min (main: 21.6)
  - job lengths against main run 50915238670: tamper-1 11.8 (22.4), tamper-2 16.2 (23.1), memory 11.7 (23.6, PC moved to credentials 16.1), accounts O 24.7 (28.9), short-3 25.6 (21.4, now with SV), short-1 23.1 (23.0, now with F4), boot 23.8 (26.9)
  - test ends: last at 35.8 (short-3), O 34.8, boot 34.1, short-1 33.2: within 3 min; product half 38.4 and 40.6, after runner waits (lint x86_64 waited 4.7 min for a runner, the org's limit)
  - estimate for main, where the lab and dev chain follows lint: about 45 min against 55.5
- 2026-12-22T02:21Z Coordinator: the CI cuts (base/ci-cuts, 02725f95, its own full run 50945892855 green in 41.0 min) are folded into the combined branch with the fonts and the core-dump fix: base/small-1 at ec8222c7, one full run for the three, then one merge and one run of main. The run that had started on the two alone was replaced after ten minutes. Local checks on the merged tree: the workflows parse, lab-tag's and ci-plan's self-tests pass, the harness's and the dispatcher's host tests pass
- 2026-12-22T03:06Z Coordinator: on main at 5b85fe66 (merge of base/small-1), on full run 50953214811, green in 42.7 min; read in its logs: F1, MS3, T1a and T4a ran and passed. Main's own run follows; the branches and their cache entries are deleted after it
- 2026-12-22T03:58Z checked: The test jobs start without waiting for the product and Nvidia images, and the lab tag's rule still requires them The tamper tests end on evidence; a tampered image that does reach a login still fails them No test job of main ends more than three minutes after the others, over five runs
- 2026-12-22T03:58Z Coordinator: main's own run on the merge (50959883138): every job passed, 44.3 min against 55.5 before (the dev tag's job failed once on the registry's read-back, run again alone, 3.7 min: T214). The first test jobs started after the TEST image at 12.2 min; the product images were ready at 18.6. Merged branches and their cache entries deleted (base/small-1, base/ci-cuts, base/fonts, base/keeper-coredump: 8 entries, 8.3 GB).
  - Not built, kept as proposals in the report: housekeeping of the cache by use, the product images on two runners, linting only the TEST image before the lab disk. The four minutes of DNS retries in one accounts test are still there
- 2026-12-22T03:58Z done
