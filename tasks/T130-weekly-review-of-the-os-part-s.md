---
id: T130
title: Weekly review of the OS part's organization: week of 2026-12-14
status: in-progress
owner: os coordinator
area: os
created: 2026-12-18
updated: 2026-12-18T02:11Z
---

## Goal

The weekly review of how the OS part of the repository is organized (AGENTS.md, Coordinator responsibilities; owner, 2026-12-18: "the coordinator is responsible for repo organization and should schedule these tasks unprompted from time to time (at least once a week)"). First one for the OS part. An agent reads the whole of it (os/, lab/, the OS workflows under .github/workflows, the OS tools, the OS specs and decision records, reference/) and says what is out of place: code or files in the wrong folder, a thing done twice, files grown too large (the test suites, base.yml), names that disagree, tools and tests and docs without a rule for where they live, docs and specs that no longer match the code, leftovers of finished work (workflows for branches that no longer exist, old branch names in triggers). It ends in a ranked list and a plan in small stages, each of which changes no behaviour and can land between other work without breaking the branches in flight.

## Done when

- [ ] A ranked list of what is out of place, with a plan in small stages, read by the coordinator
- [ ] The stages worth doing are tasks, or done

## Log

- 2026-12-18T02:07Z Read os/, lab/, OS workflows, os tools/tests, reference/ on main (worktree at 65b45ac; main ahead by task files only). Early findings: stale push triggers (kernel.yml on merged base/week3-5; layers-series.yml and updates.yml on base/layers, which does not exist; base.yml lab job names merged base/week5); VM-runner preparation and image load/seal/install shell repeated in integrity, accounts, updates and lab workflows; os/tools/vmtest.py is the tests' library but lives in tools; boot-qemu, make-disk and repack-image called by nothing; integrity.py (1654 lines) holds sleep, graphics, product and update tests besides integrity. Spec checks in progress.
- 2026-12-18T02:11Z Review written to build/os-org-review/review.md (gitignored). Top findings: lists that must agree already disagree (our-element list in base.yml cache step lacks rouge/layerkeep.bst, so layerkeep is likely rebuilt every run: inferred, not seen in a log; repro.yml's list differs; accounts parts written 4 times); VM-runner prep, image load, seal+install and verdict shell repeated across integrity/accounts/updates/lab workflows; integrity.py (1654) holds sleep, graphics, product and update tests, steps.rs is 2/3 tests; vmtest.py lives in os/tools; stale triggers and dead tools (make-disk, repack-image, boot-qemu); specs/README status rows and specs 08/23/25/26/28/29 name merged or absent branches. Plan: 10 stages, first three conflict with no branch in flight (stale triggers, os/README with test map, spec status fixes). Done from my side; ticking left to the coordinator.
