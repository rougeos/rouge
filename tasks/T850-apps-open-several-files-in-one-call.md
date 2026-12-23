---
id: T850
title: Apps: open several files in one call
status: queued
owner: t625-default-apps
area: kit
created: 2026-12-23
updated: 2026-12-23T15:28Z
parent: T625
---

## Goal

A person selects sixteen photographs in Files and presses Return. All sixteen open, in their order.

Today an app opens one file a call. An app of ours takes at most 10 calls a second from one caller, so some of sixteen calls at once are refused. The kit coordinator, 2026-12-23: "SIXTEEN FILES AT ONCE is not a corner case: it is a person who selects photographs and presses Return."

What was asked for:

- `openFiles(paths)`: one app for each kind, one start for each app, the order kept, and one answer for each file.
- A bound on the count, and what the caller sees past it.

Order: directly after step 1 of T625, before Files opens a selection. Until then Files opens a selection one file after the other and awaits each answer.

Known before the design:

- An open on the bus carries at most 64 files today.
- An app whose entry takes one file (`%f`) is started once for each file, as every desktop does. One that takes several (`%F`) gets them in one start.

## Done when

- [x] The interface and the bound on the count are agreed with the kit and apps coordinators before code.
- [ ] Sixteen selected photographs open in one app, in one start and in their order, on a machine with two processors.
- [ ] Files of several kinds go each to the app for its kind, one start for each app.
- [ ] One file that is missing, unreadable or of no known app does not keep the others from opening, and has its own answer.
- [ ] What the caller sees past the bound is written in the package's README and held by a check.
- [ ] Files opens a selection with it.

## Log

- 2026-12-23T14:09Z Opened at the kit coordinator's word. The interface goes to the kit and apps coordinators before any code. It starts when step 1 of T625 has landed.
- 2026-12-23T14:10Z Correction of the goal: its first line says "in one window of the app". Nobody has decided that, and this task does not decide it.
  - What it promises is one handoff to each app, with the files in their order. How many windows the app opens for them is the app's own choice; Preview's question about other documents is open (T685).
  - The apps coordinator, 2026-12-23: a group opened together, and a later open by itself, may follow different rules. So the app must be able to tell that the files came together.
  - The tool changes no goal, so the coordinator is asked to correct the line.
- 2026-12-23T14:13Z The interface is proposed (open-file.md, da7ef1266, documents only) and sent to the kit and apps coordinators, before any code: `openFiles(paths)` and `openFilesWith(paths, appId)`, one answer for each file, one launch for each app.
  - Three points to settle: 256 files a call instead of 64; past it nothing opens; at most 16 starts of an app that takes one file each.
- 2026-12-23T14:15Z Apps agreed to the interface and asked for three additions, now in the proposal (a91fcfec8): `appsForFiles` for the Open With menu of a selection, "no app in common" told apart from a file that cannot be read, and one bound of 16 on all starts of a call. Waiting for the kit coordinator's word.
- 2026-12-23T14:17Z The kit coordinator agreed to the interface and to all three bounds: 256 files a call and a launch, once measured on two processors and from a cold cache; past it nothing opens; at most 16 programs started by one call.
  - The code begins once step 1 of T625 is on main. One outside reader reads it before its run, started by the coordinator.
- 2026-12-23T14:17Z checked: The interface and the bound on the count are agreed with the kit and apps coordinators before code.
- 2026-12-23T15:28Z The code is written, on top of T714's head (which changes how long an app's answer is waited for), in the agent's worktree. Nothing of its Rust is compiled yet: its job follows T625's on the build machine.
  - The TypeScript side type-checks and its six plain tests pass.
