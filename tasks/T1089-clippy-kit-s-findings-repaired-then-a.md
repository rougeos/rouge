---
id: T1089
title: Clippy: kit's findings repaired, then a step of the workflow
status: in-progress
owner: t642-table-pictures
area: kit
created: 2026-12-23
updated: 2026-12-24T01:53Z
blocked: finished, waits for the landing (kit/t1089-last, 5f3791a3c: 0ae0084f3, then the step)
parent: T1022
---

## Goal

Stage 3 of the organization review (kit/docs/organization-review/2026-12-23.md, finding 4). kit/ never runs clippy, where the compositor, the portal and the touchpad treat its warnings as errors.

A first count found 3 errors in tests, 42 warnings to read, and 42 more only in node-host's test build.

The coordinator, 2026-12-23: "Only what clippy says, no other tidying. A line where clippy is wrong gets an allow with its reason, not a contortion." And: "The step in the workflow is a second commit on its own branch: it touches kit.yml, so the OS coordinator reads it first, and it waits behind T1034."

## Done when

- [x] Clippy finds nothing in kit's workspace, tests and examples included, on Linux; what is left to a branch at work in the same lines is listed
- [x] No behavior changes: each line is only what clippy asks for, or an allow with its reason
- [x] The step in the workflow is written on a branch of its own, with its measured time, for the OS coordinator to read after T1034

## Log

- 2026-12-23T22:43Z Branch kit/t1089-clippy from kit/joint-e3 f7c7c3a09. A fresh count of that tree runs on a hosted runner: gh-51455974438.
- 2026-12-23T22:52Z A fresh count on kit/joint-e3: 48 lines to repair (3 of them the errors in tests), and 63 never-used functions that exist only in kit-node-host's test build (gh-51455974438, 370 s).
  - 42 of the 48 are repaired in b1b998c51, and the 63 with one line of its Cargo.toml: it holds no test, so no test build is made.
  - Six lines wait for T820, which changes them too: material.rs 55 to 58 (a doc list), shape.rs 79 (a type) and 350 (a nested if). The rest merges without a conflict with today's heads of T820, T1070 and T1086.
  - Clippy again and the core's tests: gh-51457636816.
- 2026-12-23T23:02Z A correction of the line before: 41 of the 48 were repaired in b1b998c51, not 42, and the never-used functions were still counted (gh-51457636816, clippy 360 s; the core's tests pass, 0 fail).
  - The painter's test compared constants with each other, so it could never fail: it takes the size from the function now.
  - kit-node-host's test build was still made for the library's benches, on by default: both are off now.
  - Both in 322699a5c; the next job shows whether they hold.
- 2026-12-23T23:11Z Both repairs hold (gh-51459338300): with the six waiting lines patched in, `cargo clippy --locked --workspace --all-targets -- -D warnings` ends with 0 findings.
  - The one full run on 322699a5c is started, x86_64 and macOS with it.
  - The step, measured after the debug check in one target folder: the check 65 s, clippy 330 s. Next: why it takes that long.
- 2026-12-23T23:17Z The step is written, on its own branch: kit/t1089-clippy-step, 2e493fe4a, a second stage of the job `debug check (arm64)` in kit/tests/ci/suite.sh. kit.yml does not change.
  - It adds 22 s after the check (gh-51460858366), not 330 s: kit-web-cef and web-probe are left out, because they download the web engine and compile a TLS library.
  - It goes red and green as it should (gh-51461389616): exit 101 with exactly the six waiting lines, exit 0 once they are repaired.
  - It lands after T820 and those six lines.
- 2026-12-23T23:28Z The full run 51460821528 on 322699a5c, so far: macOS green (14m03s), and conformance, build, debug check, autocorrect floors and compositor on arm64. The four behaviour jobs and unit-pictures are running, x86_64 comes after them.
- 2026-12-23T23:40Z The full run 51460821528 on 322699a5c has ended: every arm64 job and macOS green but one line, tm.tip.table in behaviour-3. A cut name's tooltip was still there 0.4 s after the pointer left the table. x86_64 did not run, because of it.
  - The same check passed in main's run of the tree this branch starts from (51456108213). Whether it is chance or this change is being measured: the same sequence 220 times on each, quiet and under load (gh-51465581779 with the repairs, gh-51465594120 without).
- 2026-12-23T23:53Z The repeats do not decide it: 0 failures in 220 on each (gh-51465581779, gh-51465594120). They left at the same moment of the tooltip's timer every time.
  - Read in the code: while the tooltip of a cut name shows, a timer asks every 200 ms what is under the pointer (cutTextTooltip.tsx, T861). Leaving hides the tooltip, but React clears the timer a moment later. If it fires in between, the tooltip comes back and stays.
  - That is being tested on the tree without the repairs: gh-51467685947.
- 2026-12-24T00:06Z The tooltip's fault is in the tree without the repairs too (gh-51467685947, arm64, kit/joint-e3).
  - With the timer at 2 ms instead of 200, the tooltip stayed after the pointer had left in 34 of 40 rounds. With the timer cleared on leaving, in 0 of 40. As it ships it stayed in 0 of 160: it takes a chance hit.
  - So the run's one red line has a cause that is not in this change, and it looks the same: the name at the pointer's old place, shown again. That the run's failure was this one is likely, not seen.
  - A person can meet it: a cut name's tooltip that stays until the pointer comes back.
  - Not judged: x86_64, which the run left out because of that line.
- 2026-12-24T00:06Z blocked: the coordinator's word: the repairs go into the next tree on this run or after another one, and who repairs the tooltip
- 2026-12-24T00:07Z blocked: T820 in a joint tree: then the last six lines and the step, on the head the coordinator names (322699a5c goes into the seventh tree)
- 2026-12-24T01:26Z started
- 2026-12-24T01:26Z Goes on from 7151846ae, which has T820, on kit/t1089-last: first the lines are counted again there (gh-51482393118), since T820 moved them. Then the repairs, then the step.
- 2026-12-24T01:35Z Counted on the seventh tree: the lines left are in 4 places. Two are the known ones (T820 had taken one of the six away), two are new code from the tree, a table of functions and one of scripts. Repaired on kit/t1089-last. gh-51483780827 counts again, with nothing hidden behind an error, and runs the step's own command.
- 2026-12-24T01:48Z Clean on the seventh tree (gh-51483780827, arm64): the count finds no line with nothing hidden, and the step's own command ends with 0, in 14 s after it. main and tables in a real window: 188 pass, 0 fail.
  - The step is the last commit: 5f3791a3c on kit/t1089-last.
- 2026-12-24T01:48Z blocked: finished, waits for the landing (kit/t1089-last, 5f3791a3c: 0ae0084f3, then the step)
- 2026-12-24T01:48Z checked: Clippy finds nothing in kit's workspace, tests and examples included, on Linux; what is left to a branch at work in the same lines is listed
- 2026-12-24T01:48Z checked: No behavior changes: each line is only what clippy asks for, or an allow with its reason
- 2026-12-24T01:48Z checked: The step in the workflow is written on a branch of its own, with its measured time, for the OS coordinator to read after T1034
- 2026-12-24T01:53Z The last lines and the step go into the seventh tree (#9065). Its full run is the first with clippy in it.
