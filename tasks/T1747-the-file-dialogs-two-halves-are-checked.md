---
id: T1747
title: The file dialogs' two halves are checked together in every run
status: done
owner: t1747-both-halves
area: kit
created: 2026-12-26
updated: 2026-12-27T00:45Z
parent: T1718
---

## Goal

The portal service's check has two steps that speak to the framework's real half of the file dialogs. They run only when they are given a program for it, and the workflow gives none. The check then passes without a word about them.

So a change on one side can break the other and every run stays green. It was seen as the choice between reading and saving came in (T1718): the portal's part had as many checks as before.

They were run by hand on that build's last tree: 35 of 35, six times on each processor type (gh-51985492543, gh-51985498249).

Example: the framework renames the word that says "reading only". The portal then hears nothing it knows and gives the file for reading alone, and nobody can save from another app any more.

## Done when

- [x] The two steps that join the portal service and the framework's half of the file dialogs run in a workflow on both processor types, with the framework's module of the same tree
- [x] Where they cannot run, the check says so as not judged, and never passes in silence; seen once

## Log

- 2026-12-26T21:33Z assigned: t1747-both-halves
- 2026-12-26T21:33Z started
- 2026-12-26T21:34Z Read the check, both workflows and the suite. Plan and place sent to kit-coordinator; waiting for the answer on the place before any workflow change.
- 2026-12-26T21:36Z Part portal-dialogs written (shard 4), rouge-portal built in kit.yml's compositor job, desktop/portal added to the kit run's paths, UNJUDGED lines in dialogs.py.
  - Branch kit/t1747-both-halves at a686c2e7c pushed.
  - Hosted jobs started on both types: gh-52012178699 (arm64), gh-52012189956 (x86_64), with three faults.
- 2026-12-26T21:53Z T1747 ready for your read: kit/t1747-both-halves at 4755b41d6 (4 commits, the image package alone in the first).
  - Part portal-dialogs, shard 4, 25 s on arm64 and x86_64 (gh-52012178699, gh-52012189956, both green as a whole): clean 35 PASS 0 FAIL, five times each type. rouge-portal is built in the compositor job (37 s there in the desktop run; that job is off the critical path). kit-job.yml also takes the compositor only when desktop/portal matches too, so a hosted job never gets a stale service.
  - Faults, both types: the framework says another word for SAVING: 3 FAIL (the two 'leaves the choice at save', 'it may save'). The service asks with a word the framework does not know: 8 FAIL (those, 'the choice began with saving' x4, 'no key was passed over').
  - The task's own example is not as written: the framework renaming the word for READING ONLY stays green (35/35), because the service gives reading only for any word but 'save', so nothing a person gets changes. The word that matters is 'save'.
  - UNJUDGED seen: part by hand with no program (exit 0), FAIL in the workflow's case (exit 1), dialogs.py with no --files says it for both steps.
  - Not done: no kit or desktop workflow run, so the compositor job's new lines and the path filters have not run. Image: python3-gobject-base is 1.6 MB installed (LGPL-2.1-or-later), gobject-introspection is not pulled; the images' sizes and build time come from the whole run's box image job.
- 2026-12-26T21:54Z Correction to the task's example, accepted by kit-coordinator (branch read whole at 4755b41d6):
  - the framework renaming its word for reading only breaks nothing and stays green, since the service gives reading only for any word but 'save'.
  - The word that counts is the one for saving: renamed, 3 checks fail on arm64 and x86_64.
  - Now the one whole run, on kit/t1747-whole.
- 2026-12-26T22:48Z T1747 whole run done, one FAIL to tell you of (not repeated). Branch to land: kit/t1747-both-halves 4755b41d6 (kit/t1747-whole 73947ca24 has the same tree; its empty commit matched no path filter, so I added a take-out [skip ci] and a put-back commit, fast-forward only).
  - kit 52014493570: passed. Part portal-dialogs 35 PASS 0 FAIL, 25 s, arm64 and x86_64. Compositor job built rouge-portal (25 s arm64, 30 s x86_64) and handed it over; that job 2m30/2m49, build 4m45/5m28.
  - desktop 52014493561: passed, portal job only; 486 PASS, both UNJUDGED dialogs lines.
  - Box image arm64 1275 -> 1277 MB, x86_64 1335 -> 1336 MB (with Rust 2471, 2631). Package 1.6 MiB, install 0 s. Images built in 46+43 s (arm64) and 57+50 s; box jobs 3m04 and 3m42 once, with the push. No before-time for a build from the same day (docs have 3 min arm64, 1 min x86_64 for both).
  - The FAIL: x86_64 behaviour-3 (does not fail the run): 'lock-move.gold.signs-in-again: {seconds: null, focused: [lock-field]}', part lock-screen. My change does not touch that part or its shard's parts; the job did install its container from scratch (new image tag), with the same packages plus gobject. arm64 behaviour-3 passed. I found no task naming it.
- 2026-12-26T22:48Z checked: The two steps that join the portal service and the framework's half of the file dialogs run in a workflow on both processor types, with the framework's module of the same tree
- 2026-12-26T22:48Z checked: Where they cannot run, the check says so as not judged, and never passes in silence; seen once
- 2026-12-26T22:48Z The whole run on both types is read by the coordinator: kit 52014493570 with the new part 35 of 35 on each, desktop 52014493561 with the two steps said as not judged where they cannot run. One red line beside it, lock-move.gold.signs-in-again on x86_64, is of another part and is being repeated (gh-52019774845). The piece is in the next joint build.
- 2026-12-27T00:28Z blocked: Work done and reported. Waiting for kit-coordinator to read the whole run's result and land kit/t1747-both-halves at 4755b41d6.
- 2026-12-27T00:45Z unblocked
- 2026-12-27T00:45Z done

## Result

On main in c2607f420. The part portal-dialogs runs the portal's program with the framework's own half on both processor types, from one tree; where the program is missing it says so as not judged.
