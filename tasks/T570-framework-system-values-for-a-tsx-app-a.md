---
id: T570
title: Framework: system values for a TSX app, a typed source over a helper of ours
status: queued
owner: kit-coordinator
area: kit
created: 2026-12-22
updated: 2026-12-27T23:38Z
---

## Goal

A TSX app reads and sets system values through typed sources of the framework's, fed by a helper process of ours (D228, from the study of T556, kit/docs/proposals/system-values.md).

First the battery and power read, which Settings asks first and the bar shows today from the kernel's files; then the sound: the default output's volume and mute, read and set, for the bar's volume step (T555, step 2) and Settings' Sound.

What the study did not measure is measured here: a real app with a window, x86_64, a real system bus and battery, and a write.

## Done when

- [x] The package (useSystemValue, useSystemWrite, the power source) and the helper, in a Cargo workspace of its own, on Tokio; the helper's crates listed one by one with their licences before they are added
- [x] The line protocol between the package and the helper carries a version on its first line; a helper that ends shows the value as unknown and is started again after a pause
- [x] A check: 0 wakeups in 10 s at rest in the app and in the helper, on both architectures; an app that asks for nothing starts no process and loads nothing
- [ ] The bar reads its battery through it, with no battery told apart from no service
- [x] The sound family: the default output's volume and mute read, followed when set elsewhere, and set, with a refusal shown in the service's words
- [x] changes.md has it as New, and the apps coordinator is told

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
- 2026-12-22T20:30Z The first workflow run (51157979079) failed on one line, read by the coordinator: one of the package's seven unit tests, 'a first line that is not the protocol's is refused too', received a value where it must refuse. It passes on the remote machine, so it depends on timing; the agent is to feed the same bytes split at every position, fix the reader, and keep the test strict. Every other arm64 job passed.
- 2026-12-22T20:32Z Run 51157979079 on cbe379c7: every arm64 job passed but unit-pictures, which failed in the package's own tests: 'a first line that is not the protocol's is refused too' saw a value where it expects unknown.
  - The cause, read in the code: after a refused first line, the reader marked the first line as seen and went on handing later lines up, so the refused helper's value was set until its exit cleared it. Whether the test saw it depended on whether the check ran before the exit event.
  - The fix: the helper's output is read by readHelper, a state machine over chunks: whole lines only, the first one deciding, nothing read after a refusal, a line over 1 MB a refusal if first and skipped otherwise.
  - A new test feeds the same bytes in one chunk, split at every position and a byte at a time, for an accepted first line and five refused ones. 11 of 11 pass locally.
  - The system stage's own lines in the failed run: 29 PASS, 0 FAIL (locks, licences, build 20 s, cargo test, the 19 power cases, the app's side, 0 wakeups in all four processes); about 37 s.
  - Remote job 20261222-203221-4568 runs the package's tests 50 times on 2 CPUs.
- 2026-12-22T20:32Z The failed test's cause, found by the agent: after a refused first line the reader went on handing later lines up, so a refused helper's value was stored until its exit cleared it, and the test raced that exit. Not the chunking the coordinator guessed. Fixed with a reader that takes whole lines, lets the first line decide and reads nothing after a refusal; a new test feeds the same bytes whole, split at every position and a byte at a time, for one accepted first line and five refused ones.
  - The rest of the failed run's system stage, as the agent counts it: 29 PASS, 0 FAIL (locks, licences, the 19 power cases with the reconnects, 0 wakeups in the four idle cases), about 37 s on the runner.
- 2026-12-22T20:40Z Waited about 8 minutes for a remote slot (place 5 in the line) for job 20261222-203221-4568; it runs now on slot 1.
- 2026-12-22T20:44Z Remote job 20261222-203221-4568: the package's tests 50 times on 2 CPUs, 50 of 50 passed (11 tests each).
  - Merged main and pushed 9c97ebd3: run 51164936707. A run started by hand a minute earlier on a9a90e53, before the merge, is replaced by it.
- 2026-12-22T21:06Z Run 51164936707 on 9c97ebd3 was to fail its typecheck: readHelper's state is narrowed by TypeScript after its early return, so 'state !== "refused"' is TS2367 twice. The node tests run with type stripping and checked no type.
  - Fixed (the state read through a function) and pushed 5326f84c with the package's test command running its typecheck first: run 51168920128, the landing's.
  - Sound, on a local branch over the overlay (remote 20261222-205101-dbdc): 17 unit tests pass; stand-ins 19 of 23; the real server (PipeWire 1.6.12, aarch64) 11 of 13, rest 0 wakeups in the helper (3 threads) and its monitor.
  - The four failures are the checks' own: a write's answer and the value read back arrive in either order (the server's change can reach the monitor before wpctl exits), and the checks read them in one. Fixed to take either order; wpctl showed the volume set.
  - Also seen there once: power's rest window with 2 wakeups in both Node processes (the app watching and the one watching nothing), helpers 0; it passed in the run before and in the same job's first round.
  - The coordinator asked for leftovers to be removed: a job now removes my scratch on the slot it lands on (20261222-210340-c1db), and each later job removes what it wrote.
- 2026-12-22T21:20Z Run 51168920128 at 5326f84c failed, read by the coordinator: one line, power.rest-0-wakeups: the watching app 2 wakeups, its helper 0, a helper alone 0, an app watching nothing 2. The package adds none; the control app itself woke twice in the window on that runner. The bound is not loosened on that: asked for the per-thread counts and 20 rounds at 2 CPUs, then the line split into what the package adds and what a resting app does.
- 2026-12-22T21:28Z Run 51168920128 on 5326f84c: everything green but power.rest-0-wakeups in the system stage (26 PASS, 1 FAIL, 54 s): app 2, its helper 0, a helper alone 0, an app watching nothing 2.
  - The coordinator asked for the thread and its cause before any change of the bound. The check now names each thread that wakes, with its switches before and after (34a77aff).
  - 20 rounds at 2 CPUs on the remote (20261222-212135-a126): the control woke in 20 of 20, and so did the watching app, always the same threads: DelayedTaskScheduler +1 voluntary (and 0 or 2 others), one V8Worker +1 or +2. The helpers were 0 in all 20.
  - The window begins 1.0 s after each app's ready line. A bare app measured each second for 20 s wakes in its first 3 s only and then not at all (20261222-211650-a91e).
  - Now timing it at 100 ms and trying V8 flags that would name the task (20261222-212817-af9b).
- 2026-12-22T21:34Z The rest window's wakeups, named (remote 20261222-212817-af9b): a bare app sampled every 100 ms for 15 s after its ready line, 13 rounds at 2 CPUs.
  - Its start-up ends within 0.1 s, then one wake at 1.9 to 2.0 s (DelayedTaskScheduler, then one V8Worker) in 13 of 13, then nothing.
  - Not a GC (--trace-gc is silent then), and not the memory reducer, bytecode flushing or concurrent Sparkplug: the flags that turn those off leave it.
  - The window opened 1.0 s after the ready line, before that one-shot. Proposed to the coordinator: the window opens on a condition (that thread has run after start-up, then 0.5 s still), both lines absolute. Waiting for the choice.
- 2026-12-22T21:35Z The wakeups line's failure explained, by 20 rounds at 2 CPUs and a bare Node process sampled for 15 s: the runtime itself posts one worker job about 2 s after start (13 of 13 rounds), on two of its own threads; nothing of ours, and a resting app is at 0 after it. The check's window opened 1 s after the ready line, before it. The helper was 0 in every round.
  - Decided: the window opens once every thread has been still for 3 s in a row (a condition, at most 15 s), and both lines are then absolute: the watching app and its helper 0; the control 0. The bound is not loosened.
- 2026-12-22T21:45Z The rest window now opens once every process has been still for 3 s, polled every 100 ms, at most 15 s after the ready line, else FAIL naming the thread. Two lines replace one: watching-adds-no-wakeups (the app, its helper, a helper alone, all 0) and a-resting-app-has-0-wakeups (the control 0), both absolute (fc698693).
  - 20 rounds at 2 CPUs on the remote (20261222-213729-6af0): 20 of 20, 26 PASS 0 FAIL each.
  - The window opened 5.0 to 5.2 s after the watching app's first value; the power check takes 16.7 s a round.
  - Pushed 019925de (the stage's time in kit/docs/ci.md). Run 51177626726, x86_64 after arm64, started by hand.
- 2026-12-22T22:08Z Run 51177626726 on 019925de: all arm64 jobs green (unit-pictures 8m49s). x86_64 running.
- 2026-12-22T22:24Z The first part is on main as f18dc3d3, from run 51177626726 read by the coordinator: both architectures green, no failure; the 26 power lines pass on each, with 0 wakeups for an app watching the battery, its helper, and an app watching nothing.
  - The merge with main was clean (changes.md kept both sides); a run on main for the day's landings follows.
  - The sound work is next: main merged, one remote job, then its run.
- 2026-12-22T22:27Z Run 51177626726 on 019925de, read in its whole log: the system stage 29 PASS 0 FAIL on both architectures; 42 s on arm64 and 52 s on x86_64.
  - The helper's release binary: 1,711,336 bytes on arm64 (built in 21 s) and 1,788,432 bytes on x86_64 (31 s), from an empty cargo home.
  - The rest window opened 5.0 s (arm64) and 3.0 s (x86_64) after the app's first value; on x86_64 the runtime's one-shot had already passed.
  - Landed on main as f18dc3d3 by the coordinator. The table's time corrected on the branch (797305d7, Markdown only against main).
- 2026-12-22T22:34Z The sound landing pushed as f78e6aec ([skip ci]): main merged in, the sound family, writes, the checks, the changes.md entry. Remote job 20261222-222833-6fcc checks it as pushed; waiting for a slot since 22:28 (third in the line).
- 2026-12-22T22:48Z Remote job 20261222-222833-6fcc on f78e6aec, the sound landing as pushed: green.
  - run.sh 50 PASS 0 FAIL in 48 s (warm).
  - The stand-in check 21 of 21, three rounds at 2 CPUs.
  - The package's tests 14 of 14 after their typecheck; npm run typecheck clean.
  - The real server (PipeWire 1.6.12, aarch64) 13 of 13: a volume and a mute set and read back, the session manager and the server gone and back, helper and monitor 0 wakeups at rest.
  - The helper grows to 1,776,872 bytes on arm64 with sound (from 1,711,336). At rest it has 3 threads; under the real server it holds 9.1 MB resident and 6.4 MB anonymous, and the monitor 5.2 MB and 0.8 MB.
  - My scratch on that slot removed (169 MB and 219 MB). Head 61a4... pushed [skip ci] with the table's row; waiting for the coordinator's run.
- 2026-12-22T22:48Z Correction: the head pushed with the table's row is 49031356, not 61a4.
- 2026-12-22T22:52Z The coordinator's reading found a fault in the sound writes: one queued write of any kind, so a mute followed at once by a volume change, while a write ran, was answered superseded and lost.
  - Fixed: the waiting writes run in the order they came, at most one per kind (volume, mute); a later write replaces only one of its own kind (1e9f64a8).
  - New case sound.writes-wait-by-kind: volume, mute, volume, volume sent while a slowed stand-in tool runs; expected done, done, superseded, done, and the tool called for the first volume, the mute and the last volume in that order.
  - Run 51190955405 on 78a63905 with x86_64 after arm64; the earlier one on 49031356 was replaced. A cleanup job for the other slot's leftovers waits in the line (20261222-225030-f806).
- 2026-12-22T23:14Z Run 51190955405 on 78a63905: every arm64 job green (unit-pictures 10m57s, with the sound check and the new writes case). x86_64 running.
- 2026-12-22T23:36Z Run 51190955405 on 78a63905 passed on both architectures: every job green.
  - The system stage: 51 PASS, 0 FAIL on each; 75 s on arm64 and 78 s on x86_64, from an empty cargo home.
  - sound.writes-wait-by-kind passed on both: done, done, superseded, done, with the tool run for the first volume, the mute and the last volume.
  - sound.rest-0-wakeups: 3 threads, 0 wakeups, on both.
  - The helper with sound: 1,776,872 bytes on arm64 and 1,901,344 bytes on x86_64.
  - The table's time pushed as a Markdown-only commit.
- 2026-12-22T23:38Z The second part, sound, landed on main as 32af5281 (one signed commit, 22 files).
  - Read by the coordinator: run 51190955405 at 78a63905, green on both architectures; the 22 sound lines pass on each (the per-kind queue: 40 done, 41 done, 42 superseded, 43 done, the tool run three times; no wakeup at rest in 10 s). The branch's head differs from the run's commit by one docs line.
  - Read by the coordinator: the helper's input reader, the splitter of the monitor's output, the sound family whole, and the recording the checks play back (a server with two null outputs; it holds no host, user or device name).
  - Three follow-ups given to the agent, to land before the bar uses the family: a bound on the tool's run (a tool that never ends holds every later write today); the model keeps only what it reads, with a cap and the helper's memory measured (today every object of the server is kept whole in every app that watches sound); the reason KIT_SYSTEM_TOOLS stays in the production helper, written where it is read.
  - Decided by the coordinator: that override stays an environment variable. The helper runs with the app's own privileges and environment, so it crosses no boundary; the launch work's test hooks became a build feature because they changed what other local processes could do to an app.
  - The base system's coordinator has what the image needs (T571): the sound server's two tools at their usual place.
- 2026-12-22T23:38Z checked: The package (useSystemValue, useSystemWrite, the power source) and the helper, in a Cargo workspace of its own, on Tokio; the helper's crates listed one by one with their licences before they are added
- 2026-12-22T23:38Z checked: The line protocol between the package and the helper carries a version on its first line; a helper that ends shows the value as unknown and is started again after a pause
- 2026-12-22T23:38Z checked: A check: 0 wakeups in 10 s at rest in the app and in the helper, on both architectures; an app that asks for nothing starts no process and loads nothing
- 2026-12-22T23:38Z checked: The sound family: the default output's volume and mute read, followed when set elsewhere, and set, with a refusal shown in the service's words
- 2026-12-22T23:38Z checked: changes.md has it as New, and the apps coordinator is told
- 2026-12-22T23:43Z The sound part landed on main as 32af5281 (coordinator). From the coordinator's reading, three changes first, on branch kit/t570-bar before the bar uses the family (f5248680, [skip ci]):
  - The tool's run is bounded: a wpctl that does not end within 2 s is ended and its write answered unavailable, 'the session manager's tool did not answer in 2 s'; the next write goes on. The loop waits on its channel with the bound as its timeout: nothing is polled.
  - The model keeps only what the source reads: the default metadata's one entry, and of each node its three names, its loudest gain and its mute. At most 256 nodes; past the cap, a default output that was not kept is unknown, not absent.
  - The comment at tool() says why KIT_SYSTEM_TOOLS stays in the shipped helper.
  - New checks: a tool that does not answer; a flood of 400 clients of 100 KB and 300 nodes (memory, the cap); unit cases for what is kept and for the cap.
  - The real check now times wpctl (20 runs) and runs a server of 17 outputs and inputs, to measure the helper at rest there.
  - Remote job 20261222-234342-371c.
- 2026-12-23T00:04Z Waiting for a remote slot since 23:52 (job 20261222-235239-dea2, first in the line for 10 minutes). Meanwhile, from the coordinator's #3332, in the same follow-up on kit/t570-bar (4f6f6bb4, [skip ci]):
  - The README and main.rs show the first line as the helper prints it, keys sorted: {"family":"power","protocol":1}.
  - The package's last fallback is made right: kit/system's build found from the package's own place in a checkout (as the React package finds the native module), no longer from the native module's folder, which named a path that exists nowhere on the image. A test checks the three places and that the last is the helper's workspace.
  - KIT_SYSTEM_HELPER and KIT_SYSTEM_TOOLS are listed in kit/docs/environment.md.
  - An unavailable write now carries the helper's words when it has some ('did not answer in 2 s'), with a package test.
- 2026-12-23T00:17Z A one-minute typecheck job (20261223-000601-3c12) has waited for a remote slot for 12 minutes, first in the line.
- 2026-12-23T00:23Z From the coordinator's #3340: the loop now owns each tool's process (the reader thread only reads its error output), and ends and reaps it past the bound whatever it has closed. sound.py checks both a hung tool and one that closed its output first: no such process left afterwards, not even a zombie. Pushed as a3508a84 [skip ci]; check job 20261223-002323-6780 on the remote.
- 2026-12-23T00:29Z Check job 20261223-002323-6780 at a3508a84, on the remote:
  - 19 unit tests pass, and the build has no warnings.
  - sound.py passes 28 of 28, three times at 2 CPUs. Both hung tools, the one that closed its output too, are answered unavailable at 2.0 s, the next write is done, and no process is left behind.
  - sound-real passes 13 of 13.
  - Run 51208365367 started on the coordinator's word (x86_64 after arm64).
- 2026-12-23T00:48Z The coordinator, 2026-12-23: the follow-up's hosted run 51208365367 (a3508a84) failed in unit-pictures on arm64; read by the coordinator.
  - The licences check read the README's new cost table as rows of the crates' table. The table moves and the check reads only the table it means.
  - The line 'an app watching nothing has 0 wakeups' counted 2, both from the JavaScript engine's own threads (its delayed-task scheduler and one worker) in an app that started no helper. It passed on main two hours before. The agent measures how often on main before any change to the line; no bound is loosened on a guess.
- 2026-12-23T00:49Z Run 51208365367 on a3508a84 failed in unit-pictures (arm64), as the coordinator read:
  - The licences check read the README's new cost table as crates. It now reads only the tables headed | Crate | Version | Licence |, and checks its own reading on a sample that has other tables of the same shape (6aa277b0, [skip ci]).
  - power.a-resting-app-has-0-wakeups: 2 wakeups in the app watching nothing, from Node's DelayedTaskScheduler and one V8Worker. The app started no helper.
  - Remote job 20261223-004949-29fa runs that line 20 times on this head and 20 times on main's package and check, at 2 CPUs, with the threads that woke.
- 2026-12-23T01:04Z The resting app's two wakeups were the JavaScript engine's, not the branch's:
  - 40 rounds of power.py at 2 CPUs on the build machine (20 on this head, 20 on main's package and check, alternating) all passed with 0 wakeups.
  - The run's two wakeups were DelayedTaskScheduler and node-V8Worker, 5.2 s after the app's ready line, with its main thread still.
  - Cure, with the argument in the commit (2bff2271, [skip ci]): a resting app is judged on its own threads, and the engine's two are printed beside the count, held to at most 4. Check job 20261223-010443-e222.
- 2026-12-23T01:13Z Run 51216044846 started on 2bff2271 (x86_64 after arm64). The coordinator has been told the evidence and the cure.
- 2026-12-23T01:55Z The coordinator, 2026-12-23: the sound follow-up landed on main as ed7230fc (one signed commit, 14 files).
  - Read by the coordinator: hosted run 51216044846 on 2bff2271, both architectures. arm64: 0 FAIL in every part (unit-pictures 897 PASS). x86_64: 0 FAIL in every part but behaviour-2, where one check outside this branch stopped at its start (the held drag's test input pipe, broken as the check wrote to it; the branch changes only the helper, its package and their tests). Landed on that reading; the pipe fault is its own task.
  - The diff read: the tool's run bounded at 2 s with the loop owning and reaping its process; the model keeping the default metadata and three names, a gain and a mute a node, at most 256 nodes; the licences check reading by the tables' header; the wakeup check judging an app's own threads, the engine's two told and held to 4.
- 2026-12-27T21:40Z unblocked
- 2026-12-27T21:40Z Can go on: the helper has the power family. Left: the menu bar still reads the battery from the kernel's files itself.
- 2026-12-27T23:20Z assigned: kit-coordinator
- 2026-12-27T23:20Z Back in the queue: it can go on since today, and nobody is at work on it yet.
- 2026-12-27T23:38Z The battery part goes with T2223 (the bar's battery menu): the power service is the one source, and the bar's own reading of the kernel's files goes.
