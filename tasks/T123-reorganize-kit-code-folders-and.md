---
id: T123
title: Reorganize kit: code, folders and interfaces reviewed as a whole and put in order
status: in-progress
owner: kit coordinator
area: kit
created: 2026-12-18
updated: 2026-12-18T02:31Z
---

## Goal

The owner, 2026-12-18: "The project is growing in size. Let's have a background agent look over everything in kit and re-org the code and folders and interfaces so that things are well organized and make sense". Kit grew task by task: about 640 tracked files in eight crates, six packages, five apps, with tests, tools, benches and docs in several places. An agent reads all of it and first writes a map (what each part is for, what depends on what, which interfaces a developer writes against and which are internal) and a list of what is out of place (code in the wrong crate or package, a thing done twice, files grown too large, names that disagree, tests and tools scattered, docs that no longer match, anything of the renderer's outside the backend crate), then a plan in small stages. After the coordinator has read the plan, the stages are carried out one at a time, each a branch that passes the full workflow with no change in behaviour, pictures or number of checks, landed between other work so that branches in flight are not broken. A change to what a developer writes (names of components, properties, the Rust interface, the protocol, the inspect interface) is proposed with its reason and decided by the coordinator, or by the owner where it touches a decision.

## Done when

- [x] A map of kit and a ranked list of what is out of place, with a staged plan, read by the coordinator
- [ ] Each stage landed on main on a workflow run the coordinator has read: same behaviour, same pictures, no check lost
- [ ] kit's README and docs describe the layout as it is, and say where a new crate, package, component, test, tool or doc goes
- [ ] Interface changes proposed, each decided, and the specs updated for those made

## Log

- 2026-12-18T01:49Z started
- 2026-12-18T01:50Z Started as a background agent: phase 1 is read, map and plan only (kit/docs/layout-review.md on kit/t123), because three branches are in flight; the stages follow one at a time after the coordinator has read the plan. The weekly review of the repository's organization is now a coordinator responsibility in AGENTS.md (owner, 2026-12-18).
- 2026-12-18T01:51Z Phase 1 started: read AGENTS.md, vision, spec 13, kit/README; inventoried 641 tracked files. Three read-only helpers auditing (1) the developer interfaces and TS placement, (2) tests, tools, CI and env set-up, (3) docs against code; I am reading the Rust crates, the renderer boundary and the two resolvers myself.
- 2026-12-18T01:57Z Reading done (Rust crates and renderer boundary by me; interfaces, tests/tools/CI and docs by three read-only helpers, spot-checked). Key findings: the resolver-agreement check and three other checks never run in CI; kit/README and protocol/backend docs state wrong things (threading default reversed); RUNE_* variables used in the canvas package and tests, and node-host calls the Rune backend outside the Backend trait; a react<->style package cycle. Writing kit/docs/layout-review.md.
- 2026-12-18T02:01Z Phase 1 document pushed: kit/docs/layout-review.md on branch kit/t123 (commit f8d45a7, docs only, [skip ci]). Map, 13 ranked findings, 17 interface proposals, 10 stages (in-flight branches t080b, t119, t101 last), what to leave alone, a standing rule for kit/README, 8 questions. Waiting for the coordinator's reading before stage 1.
- 2026-12-18T02:01Z checked: A map of kit and a ranked list of what is out of place, with a staged plan, read by the coordinator
- 2026-12-18T02:01Z Correction: item 1 of Done when was ticked too early by me (it requires the coordinator's reading, which has not happened yet). tools/task has no uncheck; coordinator, please treat it as open until you have read the document.
- 2026-12-18T02:05Z Coordinator: the review's summary and stages 1 to 4 read (kit/docs/layout-review.md on kit/t123). Stages 1 (checks that never ran added to the workflow; docs-only pushes start no run) and 2 (README, docs index, stale READMEs) approved, and two parts of stage 3; the rest waits for the interface-review branches (T125 to T128) to land and for the coordinator to read sections 2 and 3 in full. The first 'Done when' item was ticked early by the agent: the plan is only partly read.
- 2026-12-18T02:07Z Stage 1 pushed on kit/t123-1 (ab35682): unit job gains style-conformance (2 lines) and tools/task_test.py (21 lines, via new tests/ci/unittest-lines.py); pictures job gains cap-centring.mjs (PASS/FAIL per label); trigger narrowed (kit prose and tools/proof start no run; tools/task and its tests kept); perf.sh scale, run.sh usage, remote.md example, tools/ci docstring fixed. icons-vs-resvg left out: it prints measurements and judges nothing. fixture-module.mjs comment not fixed: apps/tasks is under T128. Waiting on the workflow run with ci wait.
- 2026-12-18T02:12Z Stage 2 pushed on kit/t123-2 (c891c18, docs only, [skip ci]): kit/README.md rewritten as the entry point with 'Where things go'; kit/docs/README.md (index by kind); kit/docs/environment.md (every KIT_* variable, and the RUNE_* ones our scripts set); git mv of accessibility-cost.md to docs/records/ and localization-proposal.md to docs/proposals/localization.md; corrected components, patches/rune, design, design/icons and canvas READMEs; design/inventory.md gains a Built column. caret.md and icons-at-1x.md not moved: referenced from design/theme.css and tokens.md (T127) and icon-fit.ts (T041 pending). Link check: no broken relative link.
- 2026-12-18T02:13Z Stage 3 pushed on kit/t123-3 (483f8cf): apps/demo/src/cn.ts deleted, clsx dropped from package.json and the lock (edited by hand, minimal; npm ci in every job and the clean-install check prove it); apps/web-demo added to the npm workspaces, the lock and tsconfig's include, its scripts on kit-react. The dev worker still lists clsx as external (dev-mode support for apps that use it) and the style compiler still recognizes clsx/cn calls: kept. Waiting on both runs (t123-1, t123-3) with ci wait.
- 2026-12-18T02:31Z Stage 1 run 50206837917 on kit/t123-1 (ab35682): all 16 jobs green. Against main's last green run (50200771421), arm64: every existing stage has the same counts; new: unit style-conformance 2 PASS (602 classes match; 17 component cases equal), task-tool 21 PASS, pictures cap-centring 44 PASS. +67 PASS lines, no first-run failure. Pictures: 436 PNGs, byte-identical to main's. Docs-only proof: ad95b45 (kit-macros README, no [skip ci]) pushed at 02:28:59Z; one gh run list at 02:31 shows no run for it (the branch's only run is ab35682's).
- 2026-12-18T02:31Z Stage 3 run 50207559789 on kit/t123-3 (483f8cf): all 16 jobs green; every stage's counts equal main's; 436 pictures byte-identical to main's; type check passes with apps/web-demo/src included. Stages 1, 2 and 3 ready for the coordinator to land one at a time; nothing marked done.
