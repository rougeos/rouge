---
id: T411
title: Weekly review of the OS part's organization: week of 2026-12-21
status: done
owner: coordinator
area: os
created: 2026-12-22
updated: 2026-12-22T04:30Z
---

## Goal

The weekly review of how the OS part of the repository is organized (AGENTS.md, Coordinator responsibilities), for the week of 2026-12-21.

It starts from the first review (T130, 2026-12-18), which was written and never acted on: each of its findings is checked against main today (still true, fixed since, or no longer applies), and what the week added is read for the first time: os/services, os/accounts, hardware/, the split of base.yml and its called workflows, os/tools (ci-plan, lab-tag, dev-publish, own-elements, ci-wait), the test suites and their groups, os/docs, the OS specs and decision records.

It ends in a ranked list and a plan in small stages. Each stage changes no behaviour, names the branches in flight it would collide with, and can land inside another merge so that it costs no build of its own (owner, 2026-12-21: no builds for no reason).

## Done when

- [x] A ranked list of what is out of place, each finding checked on main, with a plan in small stages, read by the coordinator
- [x] The stages worth doing are tasks, or done; T130 is closed with a pointer here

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
- 2026-12-22T04:19Z Coordinator: the review is read (build/os-org-review/review-2026-12-21.md, untracked).
  - The first review's top finding is fixed on main (one list of our own elements, read by both workflows).
  - Acted on tonight:
  - four elements were in no cache list and built again in every run: added, with a check in the lint job that fails when an element is in no list (seen failing with one taken out); it lands with the next merge;
  - the separate kernel workflow started on the same pushes as the main one and built the kernel a second time: by hand only now, same commit, before kernel 7.4 merges;
  - the account service's 148 unit tests were run by nothing: the containers agent adds them to the element's build in its round (T215).
  - To do without a build: the docs that went stale (os/README.md, os/docs/ci.md's cache table, four lines of spec 08, the plan's line on the cleaner), and deleting the merged branch base/staged-cleaner.
  - Later, as improvements that wait behind the bricks: one shared VM-runner setup, the accounts parts behind one list, the tests' library moved under os/tests, integrity.py (4,678 lines) and base.yml (1,982) split
- 2026-12-22T04:19Z checked: A ranked list of what is out of place, each finding checked on main, with a plan in small stages, read by the coordinator
- 2026-12-22T04:19Z Stage 1 (docs only) started on a local branch in a worktree of its own; nothing pushed
- 2026-12-22T04:24Z Stage 1: os/README.md tables, os/docs/ci.md cache families, spec 08 lines 93 and 429, os-plan line 61 edited in the worktree; spec 08 lines 47 and 659 left (records of week three)
- 2026-12-22T04:24Z Stage 1 committed on the local branch coord/t411-docs (c0e9d048), signed with SSH; not pushed
  - 4 Markdown files: os/README.md, os/docs/ci.md, specs/08-base-build.md, specs/os-plan.md
  - checked: a row for every file of os/tools and os/docs, the integrity groups and halves against integrity_groups.py, the accounts short split against accounts.yml, every link resolves
- 2026-12-22T04:30Z Coordinator: stage 1 (the docs) is on main as 74da205a, with the element list's check named in the README (a65e52bd); no run started. Done from the plan: the docs, the merged branch deleted, kernel.yml by hand only, the element list completed with its check, the account service's unit tests (inside the containers branch). The later stages are T428, each to ride a merge. The two old trial branches are a question to the owner on T429; base/esp-pieces and base/variant-apple are kept as work in waiting
- 2026-12-22T04:30Z checked: The stages worth doing are tasks, or done; T130 is closed with a pointer here
- 2026-12-22T04:30Z done
