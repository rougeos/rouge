---
id: T411
title: Weekly review of the OS part's organization: week of 2026-12-21
status: in-progress
owner: coordinator
area: os
created: 2026-12-22
updated: 2026-12-22T04:15Z
---

## Goal

The weekly review of how the OS part of the repository is organized (AGENTS.md, Coordinator responsibilities), for the week of 2026-12-21.

It starts from the first review (T130, 2026-12-18), which was written and never acted on: each of its findings is checked against main today (still true, fixed since, or no longer applies), and what the week added is read for the first time: os/services, os/accounts, hardware/, the split of base.yml and its called workflows, os/tools (ci-plan, lab-tag, dev-publish, own-elements, ci-wait), the test suites and their groups, os/docs, the OS specs and decision records.

It ends in a ranked list and a plan in small stages. Each stage changes no behaviour, names the branches in flight it would collide with, and can land inside another merge so that it costs no build of its own (owner, 2026-12-21: no builds for no reason).

## Done when

- [ ] A ranked list of what is out of place, each finding checked on main, with a plan in small stages, read by the coordinator
- [ ] The stages worth doing are tasks, or done; T130 is closed with a pointer here

## Log

- 2026-12-22T04:06Z started
- 2026-12-22T04:07Z First review's top finding is fixed on main
  - os/tools/own-elements is now the one list, used by base.yml (cache save) and repro.yml; layerkeep is in it
  - But it is still written by hand: four elements every TEST build uses are in no entry (rouge/update, services/example/example, test/flatpak-ceiling, test/machine-secret-none), so they are likely rebuilt every run (inferred from own-cache's --deps none)
- 2026-12-22T04:09Z Checked the first review against main
  - fixed: stale triggers (kernel, updates, layers-series), merged base/ branches deleted, os/README.md written, most stale spec lines, load-image shared
  - still true: accounts parts in four places, VM-runner prep copied three times (accounts lacks fsverity, e2fsprogs), three record()/write_results, vmtest.py in os/tools, Nvidia version in base.yml lint
  - grown: integrity.py 1654 to 4678 lines, accounts-guest.py 2372 to 3168, base.yml 451 to 1982
  - new: the account service's 148 Rust unit tests run in no workflow or element; os/tests/cargo_vendor.py runs nowhere
- 2026-12-22T04:13Z New findings, with evidence
  - kernel.yml and base.yml both build the kernel on a push to main under os/elements/kernel (inferred; base/kernel-74 is the next such push)
  - own-elements misses four elements; seen built in base run 50959883138 (example 30 s, three under 1 s); base/audio-dsp adds a fifth
  - os/README.md, written as stage 2 of T130, is already stale (two hand lists, groups, workflows, tools, docs)
  - the accounts suite now holds Flatpak, services, and in flight speaker protection and containers; four lists per part
  - merged branches still on the remote: base/staged-cleaner, base/variant-apple
- 2026-12-22T04:15Z Review written, for the coordinator to read
  - the first review's table, 15 new findings ranked by cost, 13 stages each with files, colliding branches, check and whether it rides inside a merge
  - the review file is in the gitignored build/os-org-review folder, review-2026-12-21.md
  - four gh calls used; nothing built, run or changed
