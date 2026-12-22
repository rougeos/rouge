---
id: T375
title: CI: a merge of main into a branch starts the other workflow's run for nothing
status: done
owner: desktop checks agent
area: kit
created: 2026-12-22
updated: 2026-12-22T01:57Z
---

## Goal

A branch that merges main starts the other workflow's run for nothing.

Measured 2026-12-22 at 00:21Z, when the organization's limit of 60 jobs was reached with 34 more waiting (the OS coordinator's count): of the desktop's 16 runs in flight, three were on branches that change nothing in that workflow's part against main.

- the kit run on a compositor-only branch (twice: 8 jobs each)
- the desktop run on a framework-only branch (2 jobs)

Cause: a workflow's path filter looks at the files in the push, and a push that merges main carries main's files of the other part.

The coordinator cancelled the three by hand after checking each branch's difference against main.

## Done when

- [x] On a kit/<name> branch, the kit workflow runs its jobs only when the branch differs from main under the kit workflow's paths, and the desktop workflow only when it differs under the desktop's; main is unchanged
- [x] Shown on a branch that merges main and changes only the other part: the run ends in seconds with nothing built, and says why
- [x] A branch that does change the part still gets its full run, and the words in square brackets still add jobs
- [x] The OS coordinator is told before the workflow files change; kit/docs/ci.md and AGENTS.md say it

## Log

- 2026-12-22T01:09Z started
- 2026-12-22T01:15Z Implemented on kit/t375-runs-for-nothing (head 50b3ef83, pushed; its own runs are the full-run proof, since it changes both workflows).
  - kit.yml: the plan job gains an output kit, from the same compare call as the x86_64 and macOS lists, against a kit() matcher that repeats on.push.paths in order. build-arm64, and so every arm64 job after it, now needs plan and runs on a branch only when kit is true. True also when started by hand, when the head commit holds [x86_64], [macos] or [painter], when the comparison cannot be read, or when 300 files or more changed.
  - desktop.yml: a plan job of the same form for its own paths; the four compositor jobs need it.
  - main unchanged: plan is skipped there and the jobs' conditions let main through.
  - 26 cases of both plan scripts tested locally with a stubbed gh (paths, Markdown exclusions, words, by hand, an unreadable comparison).
  - STEP_SECONDS gains scale_after (6, 7). kit/docs/ci.md, the compositor README and ci status say it.
- 2026-12-22T01:15Z Scratch proof under way: kit/t375-scratch-base is the run's 'main' (BASE set to it on that branch only), with kit/t375-scratch-desktop and kit/t375-scratch-kit from it. Every set-up push carries skip ci; only the merges that prove something start runs.
- 2026-12-22T01:21Z Shown on scratch branches (each set-up push skip ci; 'main' is kit/t375-scratch-base):
  - kit/t375-scratch-desktop (changes the compositor only) merged a base that changed kit only: kit run 50943071171 green in 17 s, plan alone ran, every other job skipped, its line: kit jobs: no, 1 file changed against the base, none of this workflow's. No desktop run started.
  - The reverse, kit/t375-scratch-kit (changes kit only) merged a base that changed the compositor only: desktop run 50942774741 green in 8 s, plan alone ran, its line says why. No kit run started.
  - The words: the same compositor-only branch merged another kit change with [painter] in the merge's message: kit run 50943471797's plan said 'kit jobs: yes (the head commit asks for [painter])' and 'painter jobs: yes', and the build and compositor jobs started; I cancelled it there to free the runners.
  - A branch that changes both: kit/t375-runs-for-nothing itself (both workflow files); its runs are under way.
- 2026-12-22T01:21Z Changes after the first push:
  - The line when nothing runs now reads 'This branch changes N file(s) against main, none of them under this workflow's paths' (it said '1 files').
  - kit.yml: when kit is false, x86_64, macos and painter are false too. The painter list holds kit/apps/shell-painter/*, whose Markdown the paths leave out, so the compositor job could otherwise have run alone. 34 local cases pass.
- 2026-12-22T01:21Z checked: Shown on a branch that merges main and changes only the other part: the run ends in seconds with nothing built, and says why
- 2026-12-22T01:21Z The painter step's pool check (B6, 24 test painters with staggered starts, wait up to 40 s for 24 'left stopped'): ten minutes, cause not proven.
  - Ruled out: the T365 picture decoder. Main's run 50933008162 at e761b99e, which has the old decoder, already counted 91 (pixman) and 95 (gles) where 96 is the full count; the four-part runs counted 88, 95, 95 and 96, on both renderers.
  - Most likely, from reading: the 24 painters bind one global, and a bind by another client replaces the painter, whose requests are then ignored. A replaced painter that had not yet sent its truncated buffer gets no protocol error and does not die, so it never reaches 'left stopped' and the wait runs to its 40 s. The 150 ms stagger makes it a race on runner speed.
  - The check still passes (it asks for 50 errors or more). Not changed: making the wait shorter would change what the check proves.
- 2026-12-22T01:25Z The branch's own desktop run 50943047825 (dd63bf7e; desktop.yml is the same at the head 743ecc16): plan said yes, the four parts ran, and part 1 failed one check, gles layer_first's 50 ms bound at 68 ms, right after the gles warm-up (0.5 s). That is the check the coordinator has just given me as the next piece (it failed the same way on another branch). T375 changes nothing in it; adding scale_after's weight moved it to the head of part 1's gles steps. The failed job is re-run once to have the head's desktop verdict; both results will be reported.
- 2026-12-22T01:33Z The re-run of part 1 failed the same way: gles layer_first at 68 ms again, this time after a 3.5 s warm-up. So it is not chance: with scale_after weighed, the parts put gles layer_first first among part 1's gles steps, and there it fails every time. In the green runs it came after another gles step.
  - scale_after's weight is left out again (bc3bfa78), which brings back main's parts; the push starts only a desktop run.
  - The weight goes back in with the layer_first fix, on its own branch.
- 2026-12-22T01:40Z The branch's own runs, at its head bc3bfa78 (kit.yml as at 743ecc16): green.
  - kit 50943450840: every job ran and passed, x86_64 and macOS included, because the branch changes kit.yml (19 min).
  - desktop 50945715651: plan said yes, four parts green (6.6 min).
  - So a branch that changes a part still gets its full run.
- 2026-12-22T01:40Z checked: On a kit/<name> branch, the kit workflow runs its jobs only when the branch differs from main under the kit workflow's paths, and the desktop workflow only when it differs under the desktop's; main is unchanged
- 2026-12-22T01:40Z checked: A branch that does change the part still gets its full run, and the words in square brackets still add jobs
- 2026-12-22T01:41Z checked: The OS coordinator is told before the workflow files change; kit/docs/ci.md and AGENTS.md say it
- 2026-12-22T01:41Z done
- 2026-12-22T01:57Z Left open by the agent's report, for the coordinator: (1) the first-frame check's 'honest form' (judged in frames, or not judged on a slow runner) was not built, since the failure was a first-use compile and not a slow runner: not needed now, the coordinator's call; (2) the painter step's pool check sometimes runs into its 40-second wait while still passing: the likely cause is in the test (24 painters bind one global; one replaced before it errors never stops). To be looked at with the next change to that step.

## Result

On main (e182ebcf, from bc3bfa78).

On a branch, each of the two workflows now starts with a job of a few seconds that compares the branch with main and ends the run when nothing under that workflow's paths changed.

Measured on scratch branches: a compositor-only branch that merged a kit change, 17 seconds with nothing built where a full kit run started before; the reverse, 8 seconds.

Main is unchanged. If the comparison cannot be read, the run goes ahead.
