---
id: T152
title: CI: branch runs without the x86_64 jobs, so that runs stop queueing on the job limit
status: done
owner: ci agent
area: kit
created: 2026-12-18
updated: 2026-12-18T08:57Z
---

## Goal

Bottleneck, measured by the kit coordinator on 2026-12-18 at 06:27 UTC:
- eight kit workflow runs were in flight at once (three running, five queued, main's among them) beside two OS runs, about 130 jobs against the organization's limit of 60 at a time;
- the drag branch's run had its builds done at 12 minutes and then every test job queued for 15 minutes and more.

A kit run is 16 jobs for about 15 minutes, so the limit carries about three runs at a time, and with eight agents pushing, a change waits 30 to 45 minutes for a verdict that takes 15.

Seven of a run's 16 jobs are the x86_64 ones, which report without deciding the run (D79).

## Done when

- [x] Branch runs (kit/<name>) run arm64 and macOS only by default: 9 jobs instead of 16;
  - x86_64 runs on main, on a branch when asked (a workflow input, and a word in the commit message or a path rule for changes that are architecture-specific, such as the native module's build files), and its result on main is read by the coordinator as now
- [x] ci status, wait and pictures and the task tool understand a run without x86_64 jobs; kit/docs/ci.md and the AGENTS.md pointer say what runs where and why, with the measurement
- [x] Looked at and stated: what else would cut job-minutes per run without losing a check (jobs that could share a runner, the build artifact's hand-off, the shard count against queueing), as a short ranked list with numbers from recent runs;
  - nothing of it done without the coordinator's word
- [x] The OS coordinator told before the workflow change is pushed; the workflow run read by the coordinator; landed on main

## Log

- 2026-12-18T06:26Z started
- 2026-12-18T06:30Z Measured over the 49 kit runs that ended 05:10 to 06:26 UTC (one jobs call per run, saved under build/t152): 2144 job-minutes, of which x86_64 1016 (47%);
  - cancelled runs 571 (27%), failed 640 (30%), green 933. Per test job, about 23 to 45 s is overhead outside the suite (runner, checkout, artifact, container).
  - Build end to test start: median 5 s, p90 43 s, max 106 s in these completed runs (the 15-minute waits were in runs still in flight at 06:27).
- 2026-12-18T06:30Z Committed on kit/t152, not pushed (the coordinator tells the OS coordinator first): a plan (x86_64) job on branches only (one compare call with the workflow's token; the x86_64 build needs it);
  - x86_64 on main always, on a branch when the run is started with the new x86_64 input, when the head commit holds [x86_64], or when the branch changes against main the container, toolchain, Cargo, npm lock, native module build files or kit.yml;
  - ci status hides the skipped x86_64 jobs with one line; ci x86 starts a run with them.
  - Plan script tested in a Linux machine with a stand-in gh for the four cases (a listed file, none, the call failing, the commit word).
- 2026-12-18T06:31Z The agent's measurement over the 49 kit runs that ended between 05:10 and 06:26 UTC: 2144 job-minutes, of which x86_64 1016 (47%, deciding no run) and runs later cancelled 571 (27%).
  - The change is written (a small plan job decides on a branch; x86_64 always on main; on a branch for architecture-specific files, a word in the commit message, or on request).
  - The OS coordinator told before the push;
  - go given, with three more cuts from the agent's list to do on the same branch: two behaviour shards instead of three, unit tests inside the pictures job, the macOS job only when Rust or the native module changed.
- 2026-12-18T06:31Z Go from the coordinator (the OS coordinator told). Pushed kit/t152: its diff touches kit.yml, so the plan job must choose x86_64 by the path rule.
- 2026-12-18T06:46Z Run 50240650453 (the first push; its diff touches kit.yml): the plan job chose x86_64 by the path rule; arm64 and macOS green, x86_64 was still going when I pushed the next commit (which cancels it).
  - Pushed the two-shards commit alone (cf8a2db1) to measure it.
- 2026-12-18T06:46Z Correction: in run 50240650453 the plan chose x86_64 because that commit's own message quotes the word [x86_64] (the commit-word rule, proven by accident), not by the path rule;
  - the next run, whose head commit does not hold the word, proves the path rule.
- 2026-12-18T07:01Z Run 50242687364 (two shards, cf8a2db1): the plan chose x86_64 by the path rule ('the branch changes .github/workflows/kit.yml'). arm64 green;
  - the merged shard 1 took 9m30s against conformance's 8m21s, so the run's last arm64 result came 1.1 minutes after conformance's (14.2 against 13.1 minutes from the build's creation).
  - Too long as it stands: trying one rebalance (desktop, caret and blur, about 85 s, moved to the lists shard) before dropping it.
- 2026-12-18T07:16Z Run 50244709457 (two shards evened, e2d04d3e): arm64 green, shard guard passed.
  - Shard 1 8.2 min, shard 2 6.0 min, conformance 7.8 min; the last arm64 result was conformance's (14.0 min from the build's creation, shard 1 ended at 13.5).
  - Kept, at the margin: shard 1 is within a few seconds of conformance's usual 7.8 to 8.4 minutes. Pushed the unit-pictures commit (bda98822) next.
- 2026-12-18T07:32Z Run 50246794034 (unit and pictures in one job, bda98822): arm64 green; unit-pictures 5.2 min against conformance 8.1, the last arm64 result was conformance's (14.4 min from the build's creation).
  - PASS counts on arm64 unchanged across this branch's runs: unit 24 + pictures 444 = unit-pictures 468;
  - behaviour 243+111+302 = 656 in three shards (run 50240650453) and 464+192 = 656 in two (50244709457, 50246794034); conformance 202 + 1 KNOWN in all.
  - Pushing the macOS rule and the docs.
- 2026-12-18T07:49Z Run 50248934686 (dd816022, the branch as it stands: macOS by path, plan job for both kinds, docs): arm64 and macOS green; the plan chose x86_64 and macOS by the path rule (kit.yml).
  - Last arm64 result 14.7 min after the run was created; shard 1 8.5 min, conformance 8.5 min. Push-to-arm64-verdict on this branch's five runs: 13.6, 14.5, 14.0, 13.8 and 14.7 min.
  - Not provable before landing: a branch run with neither kind (every branch differs from main in kit.yml until this lands); the first branch run after landing shows it. Ready for the coordinator.
- 2026-12-18T07:49Z checked: Branch runs (kit/<name>) run arm64 and macOS only by default: 9 jobs instead of 16;
  - x86_64 runs on main, on a branch when asked (a workflow input, and a word in the commit message or a path rule for changes that are architecture-specific, such as the native module's build files), and its result on main is read by the coordinator as now
- 2026-12-18T07:49Z checked: ci status, wait and pictures and the task tool understand a run without x86_64 jobs; kit/docs/ci.md and the AGENTS.md pointer say what runs where and why, with the measurement
- 2026-12-18T07:49Z checked: Looked at and stated: what else would cut job-minutes per run without losing a check (jobs that could share a runner, the build artifact's hand-off, the shard count against queueing), as a short ranked list with numbers from recent runs;
  - nothing of it done without the coordinator's word
- 2026-12-18T07:50Z Landed on main as b14f2b6f (signed) on run 50248934686, read by the coordinator through the agent's report and the status tool (arm64, macOS and x86_64 green).
  - Two conflicts resolved by the coordinator: the shard list (the parts added on main since, switch, fade and canvas-pan, go in the second shard; the shard guard passes on the merged tree: 15 parts in 2 shards) and the docs' table.
  - AGENTS.md's pointer rewritten in the same commit. To prove after landing: the first branch run that merges main is 7 jobs.
- 2026-12-18T08:13Z Proof after landing: the first branch run under the new workflow, 50252013181 on kit/t166, was 7 jobs (plan, build, unit-pictures, conformance, two shards, the shard guard), x86_64 and macOS skipped with the reason printed;
  - green 16 minutes after it was started.
- 2026-12-18T08:16Z Found by the coordinator reading main's first run under the new workflow (50251534595, green): the x86_64 build ran and passed, but the four x86_64 test jobs were skipped.
  - On main the planning job is skipped, the x86_64 build needs it, and GitHub skips a job downstream of a skipped one unless its condition holds a status function;
  - the two x86_64 test jobs' conditions have none. So main ran 8 jobs, not 12, and nothing tested x86_64 there.
  - Fix: '!cancelled() &&' in those two conditions; it goes to main with the next landing, and that run is the proof.
- 2026-12-18T08:57Z checked: Branch runs (kit/<name>) run arm64 and macOS only by default: 9 jobs instead of 16;
  - x86_64 runs on main, on a branch when asked (a workflow input, and a word in the commit message or a path rule for changes that are architecture-specific, such as the native module's build files), and its result on main is read by the coordinator as now
- 2026-12-18T08:57Z checked: ci status, wait and pictures and the task tool understand a run without x86_64 jobs; kit/docs/ci.md and the AGENTS.md pointer say what runs where and why, with the measurement
- 2026-12-18T08:57Z checked: Looked at and stated: what else would cut job-minutes per run without losing a check (jobs that could share a runner, the build artifact's hand-off, the shard count against queueing), as a short ranked list with numbers from recent runs;
  - nothing of it done without the coordinator's word
- 2026-12-18T08:57Z checked: The OS coordinator told before the workflow change is pushed; the workflow run read by the coordinator; landed on main
- 2026-12-18T08:57Z done

## Result

On main (b14f2b6f, and c8580417 for the x86_64 test jobs on main).

A branch run is 7 jobs (proven on kit/t166, run 50252013181, and every branch run since), a run on main 12 (proven on run 50258584269).

Main's run 50258584269 on c8580417 passed:
- arm64 and macOS green, and the x86_64 test jobs ran again (12 jobs);
- one x86_64 job, conformance, failed on the timing check canvas.switch (a late switch to the long lists example, worst 6.19 frames), which reports without failing a run.

Follow-ups: shard 1 is as long as the conformance job, so new parts go in shard 2; the x86_64 timing failure above to watch.
