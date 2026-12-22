---
id: T570
title: Framework: system values for a TSX app, a typed source over a helper of ours
status: in-progress
owner: system-values agent
area: kit
created: 2026-12-22
updated: 2026-12-22T20:13Z
blocked: Waiting for the coordinator's word on the helper's crate list (58 crates, sent one by one with licences) before any is added.
---

## Goal

A TSX app reads and sets system values through typed sources of the framework's, fed by a helper process of ours (D228, from the study of T556, kit/docs/proposals/system-values.md).

First the battery and power read, which Settings asks first and the bar shows today from the kernel's files; then the sound: the default output's volume and mute, read and set, for the bar's volume step (T555, step 2) and Settings' Sound.

What the study did not measure is measured here: a real app with a window, x86_64, a real system bus and battery, and a write.

## Done when

- [ ] The package (useSystemValue, useSystemWrite, the power source) and the helper, in a Cargo workspace of its own, on Tokio; the helper's crates listed one by one with their licences before they are added
- [ ] The line protocol between the package and the helper carries a version on its first line; a helper that ends shows the value as unknown and is started again after a pause
- [ ] A check: 0 wakeups in 10 s at rest in the app and in the helper, on both architectures; an app that asks for nothing starts no process and loads nothing
- [ ] The bar reads its battery through it, with no battery told apart from no service
- [ ] The sound family: the default output's volume and mute read, followed when set elsewhere, and set, with a refusal shown in the service's words
- [ ] changes.md has it as New, and the apps coordinator is told

## Log

- 2026-12-22T19:15Z From the base system's coordinator, reading the study: brightness through the login service is untried on our image (its test machine has no backlight); the first machine with a panel to read it is the laptop. The helper, a child of the app on a pipe, is not a service in the sense of the outside-review rule; that changes if it ever gains a socket or a bus name.
- 2026-12-22T19:15Z What the apps side asks of the sources, accepted as requirements:
  - power keeps unknown, no service and no battery distinct, across a reconnect too; a time or a cycle count that is not known is not zero; health may be missing where the hardware does not say.
  - sound tells no output from no service from unknown, and a refusal from the last value read back.
  - The apps coordinator is told the final import path when it lands.
- 2026-12-22T19:18Z assigned: system-values agent
- 2026-12-22T19:18Z started
- 2026-12-22T19:19Z Started on kit/t570-system-values, from main at 23f81c3a.
  - First step, before any crate is added: the helper's would-be closure (zbus 5 on Tokio, Tokio itself, serde and serde_json for the lines) resolved in a scratch crate on the remote machine, outside the repository, listed one by one per architecture with licences, for the coordinator (job 20261222-191928-7c75).
  - The workspace's place: kit/system/, with its own Cargo.lock, as the coordinator leans; it is found before kit's own workspace by Cargo, as tools/agentcom's is.
- 2026-12-22T19:33Z The helper's would-be closure, resolved outside the repository: 58 crates, the same on x86_64 and aarch64, every licence MIT, Apache-2.0, ISC-free, Unlicense-or-MIT or Unicode-3.0 with MIT-or-Apache; zbus 5.19.0, tokio 1.55.0, serde 1.0.230, serde_json 1.0.157 among them. Sent to the coordinator one by one; nothing added until its word. Remote scratch: one slot's build/t556 (433 MB) removed; the other slot's is removed with the next job.
- 2026-12-22T19:33Z blocked: Waiting for the coordinator's word on the helper's crate list (58 crates, sent one by one with licences) before any is added.
- 2026-12-22T19:33Z Correction to the line above: the licences are MIT; MIT or Apache-2.0; Apache-2.0 with the LLVM exception or Apache-2.0 or MIT; Unlicense or MIT; and (MIT or Apache-2.0) and Unicode-3.0. There is no ISC crate in this closure.
- 2026-12-22T19:33Z The helper's crates, listed one by one before any is added and approved by the coordinator: 58 crates (the D-Bus library on Tokio, serde and what they bring), the same on both architectures, each under MIT or a choice that includes MIT or Apache-2.0. The helper lives in kit/system/ with a workspace and lock of its own, so none of them enters the framework's or the compositor's build. A check will read the helper's lock and fail on a licence outside the permissive set, so that an update cannot bring one in silently.
- 2026-12-22T19:35Z The coordinator approved the 58 crates as listed, with conditions taken as the work's own items: kit/system/ with its own workspace and lock, and a check that the three locks share no path dependency and that zbus and Tokio are in the helper's only; a licence gate in the unit job reading the helper's lock; the 58 in kit/system/README.md as the list of record; only the features named; a stage for the helper with its measured time, its cost told before the first workflow run; nothing in the image yet.
- 2026-12-22T19:35Z Design of the power family, before code:
  - The helper, kit-system power: a Tokio runtime of one thread; its first line {"protocol":1,"family":"power"}; then a line for the source power.battery each time what it holds changes: unknown, noService, or a value.
  - It re-reads the power service's state on any signal the service sends, and on the service's name coming or going, so a restart of the service is a reconnect; changes are rare, so a re-read costs nothing at rest.
  - It ends when the app closes its input, so it never outlives the app.
  - Unknown is never zero: a time of 0 and a cycle count below 0 are the service's 'not known', and are sent as null.
  - A stand-in power service, a second binary of the same workspace that is never shipped, serves the checks.
- 2026-12-22T19:42Z Pushed the first cut, commit 382ede10 [skip ci]: kit/system (workspace, the helper kit-system with the power family, a stand-in power service for the checks, the power check and the licence gate) and @rouge-kit/system (the sources, the helper's processes, useSystemValue). The package's own tests pass locally (7 of 7). Remote job 20261222-194224-ad79 builds the helper, makes its lock and runs the power check.
- 2026-12-22T19:48Z Remote job 20261222-194725-53be (aarch64), the unit job's new stages as they will run, from an empty cargo home:
  - locks: PASS (kit 279, compositor 123, system 80 crates; no path dependency shared; zbus and tokio in the helper's only).
  - licences: PASS (81 crates in the lock, each in kit/system/README.md's list at its version; 58 built, 23 never built for Linux).
  - The power family against the stand-in on a private bus: all 19 cases PASS, among them no service, not known as null, no battery, the service gone and back, the bus gone, no bus at all.
  - At rest: 2 threads, 0 wakeups in 10 s. Resident 7.3 MB, 4.3 MB anonymous (with MALLOC_ARENA_MAX=2, as the launcher sets it).
  - Binary 1.71 MB on aarch64; built in 11 s cold.
  - The first job had found a third thread, Tokio's pool thread from the connection's start, ending inside the 10 s window (its 10 s keep-alive); the pool's threads now end at once.
- 2026-12-22T19:52Z Power is done on the branch: every case passes on aarch64, with 0 wakeups at rest in the helper and in the app. Sound, ruled by the coordinator: the helper starts the sound server's own tools to follow the default output and to set volume and mute; no new crate and no C library in the helper. Each tool is started by path with validated arguments, never through a shell. Power lands first and alone.
- 2026-12-22T19:58Z Remote job 20261222-194844-fd4c (aarch64), with an app's side: Node with the package watching the battery through its own helper.
  - App and helper: 0 wakeups in 10 s at rest (app 7 threads, helper 2). The app's end ends its helper. An app that imports the package and watches nothing: no child, 0 wakeups.
  - One case failed in the check itself, not in the code: the app's first value came while the stand-in said no battery, so a change of its level made no line. The check now sets the battery back first, and measures the app, its helper, a helper alone and an app watching nothing in one 10 s window (the stage was 58.6 s with three windows).
  - The reworked check has not run yet: job 4 failed twice at its start, as every job on slot 2 since 19:49Z (the slot's git record was removed; the coordinator is repairing it).
  - Head a27f3352: changes.md has the package as New.
- 2026-12-22T20:11Z Remote job 20261222-200431-3a70 (aarch64): the system stage as the unit job runs it, 27 PASS, 0 FAIL.
  - In one 10 s window at rest: the app 0 wakeups (7 threads), its helper 0 (2 threads), a helper alone 0 (2 threads), an app watching nothing 0 (7 threads, no child).
  - The stage: 29.5 s from an empty cargo home, 12.7 s warm. Locks and licences from the lock alone: 26 ms.
  - Merged main, and pushed cbe379c7 with the stages in kit/docs/ci.md's table, on the coordinator's word: workflow run 51157979079. The x86_64 jobs follow the arm64 tests (the branch changes the workflow).
- 2026-12-22T20:13Z Sound, on the coordinator's word (option 1): the helper starts the sound server's own tools by path, pw-dump --monitor to follow the default output and wpctl to set it; no new crate. Remote job 20261222-201311-b482 records their real output (PipeWire and WirePlumber fetched into the job's scratch, nothing installed) for the stand-ins the unit job will use. The sound code waits aside until power has landed.
