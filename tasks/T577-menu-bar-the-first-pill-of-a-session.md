---
id: T577
title: Menu bar: the first pill of a session appears half a second late
status: in-progress
owner: bar agent
area: kit
created: 2026-12-22
updated: 2026-12-29T04:31Z
blocked: the first pill's time on the laptop's real GPU, from the Mac side once the bar is on it
---

## Goal

The first time in a session that the bar shows its center pill (Caps Lock), the pill is black on screen about 0.75 to 0.8 s after the key, where every later time takes about 0.2 s (measured on the remote machine with the CPU painter, 2 and 4 CPUs, twenty rounds and one more job, 2026-12-22). A read of the bar's inspect tree during that first appearance took 0.63 s, so the bar's thread was busy.

A person would see it: the first press of Caps Lock answers late.

The cause is not known. The agent's guess, not checked: the session's first shaping or font use for the pill's words.

## Done when

- [ ] The first appearance's time is broken down from a trace (the feed line received, the commit, layout and text, the first frame), and the cause named
- [ ] The first appearance is within a frame or two of the later ones, by warming what is cold at the bar's start or by removing the cost; a check holds it, with its bound argued
- [ ] Checked by the coordinator and on main

## Log

- 2026-12-22T20:49Z started
- 2026-12-22T20:49Z Started remote job 20261222-204908-9cf5 at 674fce9d. It runs three fresh bars on each painter (cpu, gpu), each in a fresh session pinned to 4 CPUs.
  - Per round it records: the feed line received (a trace line patched in for the job only), the batches sent (KIT_TRACE), the pill as drawn (inspect drawn, sampled every 5 ms), and gaps in the bar's answers.
  - Also per round: each thread's CPU time and its state every 5 ms, for the bar and the compositor; the bar's page faults and disk reads; and when the screen turns black.
  - The README note is committed locally and goes out after run 51165580935, so the push cannot cancel it.
- 2026-12-22T20:55Z Trace job 20261222-204908-9cf5: the late first pill is the bar's JS thread. Round 0 on the CPU painter used 725 ms of CPU after the content's batch at 103 ms, against 14-21 ms in the other rounds.
  - Meanwhile the drawing thread drew nothing from 121 to 757 ms.
  - No disk reads or page faults; the compositor was idle.
  - Every round, on both painters, also has a 70 ms frame when the content first shows.
  - Next: V8 tick profile job 20261222-205526-e2ee.
- 2026-12-22T21:01Z The V8 tick-profile job gave nothing: Node refuses --prof in NODE_OPTIONS.
  - The 725 ms thread is node-MainThread, the launcher's isolate; the app's worker spent 5 ms.
  - The replacement profile job (an in-process inspector preload) is ready. The remote machine refuses it: 14 GB free, 15 needed. Told the coordinator.
- 2026-12-22T21:07Z Now blocks T555's landing: on the hosted runner the first pill was still not black 1.8 s after the change (run 51165580935). Asked for: the profile's result, and a diagnosis reading that says whether the runner's case is very late or never.
- 2026-12-22T21:10Z Profile job 20261222-210240-3046 (in-process V8 profiler): the app's JS worker was idle during the late first pill (1193 of 1203 ms idle).
  - The 699 ms is on a native thread spawned unnamed from the process's main thread, so it inherits the name node-MainThread. The drawing thread waits on it (no frame from 104 to 892 ms).
  - Which library owns it is not known, nor why only the first bar of a session.
  - Proposed to the coordinator: gdb stacks in the job's container, at 2 CPUs with the session's first bar.
- 2026-12-22T21:11Z The profile: no JavaScript is busy (the app's isolate idle 1193 of 1203 ms). A native thread spends about 0.7 s while the drawing thread waits, only in the first bar of a session.
  - The coordinator's guess, to be refuted in the next job: the software GL driver compiling a pipeline first used by the pill, cached on disk afterwards. Test: the driver's shader disk cache off (every round late) and kept from an earlier session (the first on time); then the threads' stacks.
- 2026-12-22T21:20Z Cause found (remote job 20261222-211649-d81e): the software GL driver compiling a pipeline the bar first uses at the pill, kept in its on-disk shader cache.
  - Cache off: every round late (809 to 840 ms). Empty cache: 803 then 229. Cache kept across sessions: 240.
  - The GPU painter on llvmpipe pays the same.
  - The stall starts at the content's batch, so the likely pipeline is the content's blur fade-in. Not yet confirmed.
  - The cache key likely depends on the CPU set, so a hosted runner always starts cold.
  - Sent to the coordinator; a blur-off job proposed to confirm.
- 2026-12-22T21:21Z Cause found, by test (remote job, CPU painter, 2 CPUs; ms from the key to the black pill): the graphics driver's shader cache off: 829, 809, 840, every round late; an empty cache folder: 803 then 229; the same folder kept, new session: 240, 221. The driver compiles a pipeline first used by the pill's content, most likely the blur of its fade, and keeps it on disk.
  - So a person pays the long compile once per machine and driver version, and the hosted runner at every run (its home is empty). What remains for everyone is about 70 ms with no frame the first time a blur fade shows in a process.
  - The coordinator's lean, not built: the backend warms the library's filter pipelines once per process after the first frame, and a check that times a first effect waits for that. Asked first: the blur confirmed (a round with blur 0), and whether the fork needs a hook.
- 2026-12-22T21:29Z Job 20261222-212418-63e2 (2 CPUs, CPU painter):
  - Blur 0 removes the first pill's stall (round 0 at 240 ms) and the 70 ms gap in each later process. The blur pipeline is the cause of both.
  - The renderer's prewarm_effects(LAYER_BLUR) did not help: the fork skips speculative prewarm on a software adapter (host_prewarm_effects, rune-host window/surface/setup.rs).
  - With an empty cache, the bar's first frame takes about 0.9 s against 0.15 s warm, separately from the pill.
  - Sent the coordinator the hook's shape: an opt-in to prewarm on software adapters. Stopped there, as asked.
- 2026-12-22T21:32Z Confirmed by test: with the pill's blur off the first pill is on time with an empty cache (240 ms against 812), and the 70 ms gap in every later process goes too. The renderer's own warming of effects would cover it with one call, but it refuses to run on a software graphics adapter, which is what the hosted runner and any machine without a GPU use.
  - Decided by the coordinator: the bar lands without waiting (T555): the check is split into 'the pill is drawn' (within 6 s, must pass) and 'on time' (1.5 s, unchanged, KNOWN on the runner with this task until fixed). Then here: the one call that turns the warming on for real GPUs; a small opt-in in the fork for software rendering, riding the next pin; and a stat that says the warming is done, which the on-time line waits for.
- 2026-12-22T21:36Z Job 20261222-212418-63e2 also showed one unexplained 190 ms gap (750 to 940 ms) after the pill was black, in the blur-off first round. Noted on the coordinator's word; no chase now.
- 2026-12-22T21:40Z Read in the renderer: it refuses to warm effects on software rendering 'so they do not spend CPU and RAM compiling shaders that apps avoid on software renderers', which is not our case. A shell surface such as the bar does not report which effects it has built. Decided: the patch for the fork is an opt-in to warm on software rendering plus a query for what a surface has warmed; the backend names the fade's blur and the menu's backdrop blur, and any other effect only where its first use is measured to cost more than a frame.
- 2026-12-22T21:49Z Part 2 written on branch kit/t577-effect-warm (4737dd90, merged with main at 42b9dee7):
  - The backend names LAYER_BLUR | BACKDROP_BLUR | ON_SOFTWARE (lib.rs).
  - Proposed renderer patch kit/patches/rune/proposed/effect-warm-on-software.patch: an ON_SOFTWARE bit honored by host_prewarm_effects, plus OverlayHandle::effect_warm() (planned set and the worker's own finish slot), each with a test beside the fork's own.
  - A shell surface's inspect node says warmed:blur; menubar.caps-lock-pill.on-time waits for it before the key.
  - Found while reading: a shell surface delivers no frame observations at all, and a warmed pipeline is harvested only by a frame, so the done signal reads the worker's own slot.
  - Next: one remote job that builds with the patch (the fork's source copied into the slot's build/t577), runs the menubar part cold and warm at 2 CPUs, and prints the pipeline builds of the components' test apps.
- 2026-12-22T22:06Z Waiting: job 20261222-214922-c313 has been in line for a slot on the remote machine since 21:49 (two kit jobs at once, both slots busy).
- 2026-12-22T22:13Z Job 20261222-214922-c313 (patched build, 2 CPUs) passed, but the cause is not removed:
  - Cold: the pill black at 0.73 s, as without the warm, although warmed:blur was set long before the key.
  - Cache kept: 0.36 s.
  - The warm runs and ends but does not cover what the first pill compiles. Likely the isolated layer (opacity with blur), not measured yet.
  - The pipeline-built observations came back empty for kit's window.
  - Told the coordinator and proposed a job that names the warm set by env.
- 2026-12-22T22:14Z The patched renderer builds, and its warming runs and ends before the key is pressed, but the first pill is no sooner: 0.73 s on an empty cache with the warm against 0.75 to 0.8 s without. So what is warmed is not what the pill's first frame waits for. Next job, one: which set of effects removes the stall, by the time itself and by what the first pill adds to the shader cache; and a probe that draws the pill's fade once unseen, to tell whether the cost is at the first real draw, where no warming ahead can reach it.
- 2026-12-22T22:17Z Job 20261222-221644-835a started, on the coordinator's word (kit/t577-effect-warm at 56250fdc).
  - Fresh bars at 2 CPUs with an empty cache, for the warm sets: default, +isolation, ALL|SECONDARY, none, and a probe (none, plus the pill's own fade drawn once where nothing shows).
  - Per bar: black time, the worker's ms, cache entries at rest and after the pill, memory and CPU by thread.
- 2026-12-22T22:27Z Job 20261222-221644-835a (2 CPUs, empty cache, 2 rounds a case): no warm flag removes the stall, and drawing the pill's fade once does.
  - Cold first pill black at 0.72 to 0.82 s for every set (default, +isolation, ALL|SECONDARY, none); 0.24 to 0.25 s with the probe.
  - So the driver compiles at the first draw with the real state, on the drawing thread (690 to 735 ms of its CPU over the pill), not when the pipeline is built.
  - The default warm costs about 40 MB RSS and 60 to 80 ms CPU at rest, and buys nothing on software rendering.
  - The probe moves about 550 ms of drawing-thread CPU to start, plus about 30 MB.
  - Reported to the coordinator, who chooses next.
- 2026-12-22T22:27Z Measured by the agent, 2 CPUs, fresh bars with an empty cache: no set of warmed effects shortens the first pill (0.72 to 0.82 s with any or none), and one unseen draw of the pill's fade at start does (0.25 s).
  - So the cost is the driver compiling on the drawing thread at the first real draw, which a background warm cannot take away.
  - The coordinator's choice: the on-time line stays KNOWN on software rendering and no warm is built now. A warm by drawing would cost every session on software rendering 550 ms at start and 30 MB; the product draws on a real GPU, where nothing is measured yet.
  - The proposed renderer patch is dropped and nothing goes to the fork. The task waits on the first pill's time on the laptop's GPU.
- 2026-12-22T22:27Z blocked: the first pill's time on the laptop's real GPU, from the Mac side once the bar is on it
- 2026-12-22T22:28Z Result, and the coordinator's choice (2026-12-22):
  - With an empty shader cache at 2 CPUs, the first pill is black 0.72 to 0.82 s after the change, with or without any warm set. After one unseen draw of the pill's fade at start it is 0.25 s.
  - The driver compiles on the drawing thread at the first draw of a blurred fade. A background warm builds the pipelines but does not help, and the default set costs about 40 MB.
  - Choice: the on-time line stays KNOWN on software rendering, no warm is built, and the proposed renderer patch is dropped (removed from kit/t577-effect-warm at c23c3002, which does not land).
  - Open on one figure: the first pill's time on the laptop's real GPU.
  - Remote leftovers: both jobs removed build/t577 and reverted their job-only edits; nothing of mine is left on the slots.
- 2026-12-22T22:32Z The findings are in the menu bar's README and in the check's KNOWN line text, carried on kit/t573-drawn-areas (10d9f5aa) so that T573's run sees them. No job numbers in tracked files.
- 2026-12-22T23:25Z Seen in run 51189684567: on x86_64 the first pill was on time (black 1.16 s after the change, the line FIXED) while on arm64 it was not (1.75 s, KNOWN). So on software rendering the line goes either way with the runner; its mark stays, and a FIXED there is not a reason to remove it.
- 2026-12-26T06:12Z The first pill can also be missed altogether. In main's run 51902852378 on x86_64 (5b92600d6) `menubar.caps-lock-pill` itself was red, for the first time in the 342 logs kept: its words came 2.02 s after the change, and it was never seen on the screen.
  - Likely cause, read from the code and not shown by a trial: the pill stays 2 s, counted from the change (`useBarCenter.ts`, `show`). When its first frame takes that long, it leaves as it comes. The next slowest run had its words at 2.01 s and was seen at 2.02.
  - What would cure it: count the stay from the first frame that is drawn. The framework has nothing yet that tells an app of that frame.
- 2026-12-29T02:41Z Seen once more on x86_64 (run 52430226518): the pill's words came 2.07 s after the change and it was never seen black, as on 2026-12-26 (2.02 s). Both times on a hosted runner that draws in software, and green on arm64 in the same run.
- 2026-12-29T04:31Z Nobody works on it at the moment: what is left waits for the owner, an image or a later build, and the coordinator holds it.
