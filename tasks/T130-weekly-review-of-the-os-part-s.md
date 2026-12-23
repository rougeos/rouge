---
id: T130
title: Weekly review of the OS part's organization: week of 2026-12-14
status: done
owner: os coordinator
area: os
created: 2026-12-18
updated: 2026-12-22T04:30Z
---

## Goal

The weekly review of how the OS part of the repository is organized (AGENTS.md, Coordinator responsibilities; owner, 2026-12-18: "the coordinator is responsible for repo organization and should schedule these tasks unprompted from time to time (at least once a week)").

First one for the OS part.

An agent reads the whole of it (os/, lab/, the OS workflows under .github/workflows, the OS tools, the OS specs and decision records, reference/) and says what is out of place:
- code or files in the wrong folder,
- a thing done twice,
- files grown too large (the test suites, base.yml),
- names that disagree,
- tools and tests and docs without a rule for where they live,
- docs and specs that no longer match the code,
- leftovers of finished work (workflows for branches that no longer exist, old branch names in triggers).

It ends in a ranked list and a plan in small stages, each of which changes no behaviour and can land between other work without breaking the branches in flight.

## Choice

Eleven finished OS branches are still on GitHub, each fully merged (no commit that is not on main): base/week1, base/week2, base/week3, base/week4, base/week5, base/ci-parallel, base/nvidia, base/nvidia-image, base/startup-2, base/updates-revert and base/graphics (merged today).

May I delete them? Deleting a merged branch loses nothing: every commit stays on main. From now on I would also delete each OS work branch once it is merged, without asking again.

1. Yes, delete these eleven, and delete merged OS branches from now on without asking
2. Delete these eleven; keep asking for later ones
3. Keep them

Lean: 1

## Answer

- 2026-12-18T02:32Z option 1: Yes, delete these eleven, and delete merged OS branches from now on without asking

## Done when

- [x] A ranked list of what is out of place, with a plan in small stages, read by the coordinator
- [x] The stages worth doing are tasks, or done

## Log

- 2026-12-18T02:07Z Read os/, lab/, OS workflows, os tools/tests, reference/ on main (worktree at 65b45ac; main ahead by task files only).
  - Early findings: stale push triggers (kernel.yml on merged base/week3-5; layers-series.yml and updates.yml on base/layers, which does not exist; base.yml lab job names merged base/week5);
  - VM-runner preparation and image load/seal/install shell repeated in integrity, accounts, updates and lab workflows; os/tools/vmtest.py is the tests' library but lives in tools;
  - boot-qemu, make-disk and repack-image called by nothing; integrity.py (1654 lines) holds sleep, graphics, product and update tests besides integrity.
  - Spec checks in progress.
- 2026-12-18T02:11Z Review written to build/os-org-review/review.md (gitignored).
  - Top findings: lists that must agree already disagree (our-element list in base.yml cache step lacks rouge/layerkeep.bst, so layerkeep is likely rebuilt every run: inferred, not seen in a log; repro.yml's list differs; accounts parts written 4 times);
  - VM-runner prep, image load, seal+install and verdict shell repeated across integrity/accounts/updates/lab workflows;
  - integrity.py (1654) holds sleep, graphics, product and update tests, steps.rs is 2/3 tests; vmtest.py lives in os/tools;
  - stale triggers and dead tools (make-disk, repack-image, boot-qemu); specs/README status rows and specs 08/23/25/26/28/29 name merged or absent branches.
  - Plan: 10 stages, first three conflict with no branch in flight (stale triggers, os/README with test map, spec status fixes). Done from my side; ticking left to the coordinator.
- 2026-12-18T02:12Z asked: Eleven finished OS branches are still on GitHub, each fully merged (no commit that is not on main): base/week1, base/week2, base/week3, base/week4, base/week5, base/ci-parallel, base/nvidia, base/nvidia-image, base/startup-2, base/updates-revert and base/graphics (merged today).
  - May I delete them? Deleting a merged branch loses nothing: every commit stays on main. From now on I would also delete each OS work branch once it is merged, without asking again.
  - (1: Yes, delete these eleven, and delete merged OS branches from now on without asking; 2: Delete these eleven; keep asking for later ones; 3: Keep them)
- 2026-12-18T02:12Z Review received (build/os-org-review/review.md, not tracked) and its first claims checked by the coordinator: rouge/layerkeep.bst is indeed missing from base.yml's list of cached elements (handed to the T084 agent, with the request for one list in one place);
  - kernel.yml, updates.yml and layers-series.yml had push triggers for merged or deleted branches. Stage 1 done on main (27688b2).
  - Stages 2 and 3 (an os/README with a map of the folders and of the tests; the spec status rows and stale lines) handed to an agent on a docs-only branch.
  - The eleven merged OS branches on the remote are put to the owner
- 2026-12-18T02:12Z Stages 2-3 agent started on base/os-docs: reading the tree, suites, workflows and specs for os/README and the spec status corrections
- 2026-12-18T02:17Z Stage 2:
  - os/README.md written on base/os-docs (map of os/, lab/, OS workflows; naming as the tree does it, with exceptions; where a new thing goes; test map from the suites, integrity_groups.py and the workflows; running one test, checked against integrity.yml). test_harness (27 OK)
  - and integrity_groups plan run locally to confirm the commands.
- 2026-12-18T02:18Z Stage 3 done on base/os-docs (235fc97, [skip ci], docs only, 13 .md files, links checked): specs/README rows 04, 08, 22, 23, 24, 26, 28, 29 and the row order;
  - specs 04, 08, 21, 22, 23, 24, 25, 26, 28, 29 status or present-tense lines; reference/fedora-bootc/README (D109).
  - Left for the coordinator: lab/kvm.sh usage line (shell), updates.yml header (workflow), boot-qemu in spec 08 section 3, spec 22 status on D165/D166, spec 21 T10 'no TPM-held secret'.
  - No conflict with the spec lines touched by accounts-space, flatpak or memory.
- 2026-12-18T02:19Z Stages 2 and 3 merged to main by the coordinator after reading the diff:
  - os/README.md (a map of the folders, the tools, the workflows and the tests; conventions; where new things go; how to run one test) and factual corrections to the status lines of specs 04, 08, 21 to 26, 28, 29 and the index, with no decision changed.
  - The coordinator added the one status line that touched decisions (spec 22: hibernation, D165 and D166).
  - Left as follow-ups: the header comment of updates.yml, lab/kvm.sh's usage line, spec 08's mention of boot-qemu, spec 21's T10 note
- 2026-12-18T02:32Z answered: option 1 (Yes, delete these eleven, and delete merged OS branches from now on without asking)
- 2026-12-18T02:33Z Owner's answer handled: the eleven merged branches deleted on GitHub (each re-checked: no commit that main lacks), and base/os-docs with them; their cache entries deleted;
  - the standing rule is in AGENTS.md (Coordinator responsibilities). Five OS branches remain, all in flight: accounts-space, ci-fast, flatpak, image-diet, memory
- 2026-12-22T04:30Z Coordinator: closed. The first review's findings were read again by the second weekly review (T411), which found its top one fixed and carried the rest into its own plan; what is left of both is T428
- 2026-12-22T04:30Z checked: A ranked list of what is out of place, with a plan in small stages, read by the coordinator
- 2026-12-22T04:30Z checked: The stages worth doing are tasks, or done
- 2026-12-22T04:30Z done
