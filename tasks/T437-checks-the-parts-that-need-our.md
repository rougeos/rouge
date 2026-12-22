---
id: T437
title: Checks: the parts that need our compositor are always judged on a branch
status: in-progress
owner: trackpad agent
area: kit
created: 2026-12-22
updated: 2026-12-22T05:40Z
---

## Goal

A behaviour check that needs our compositor can go green on a branch without having run.

On 2026-12-22 the scroll fix (T404) landed on a branch run whose new flick check was skipped: the kit workflow builds our compositor on a branch only when a hand-kept list of the painter's files changes, and that list missed the flick check, the window-size check, the compositor's own sources and the renderer pin. The run was green; its log said unjudged. The coordinator read the jobs and not that line.

The fix, measured on main's run 50978377463: the compositor builds in 1m38s beside the framework's build of 4m17s, and the shard that uses it already waits for both. So building it on every kit run costs about 1.6 runner-minutes and no time to a verdict, and a missing compositor can then be a failure on a branch as it is on main.

## Done when

- [ ] On a branch, every kit run that runs kit's jobs builds our compositor, and a missing compositor fails the arm64 shard that needs it; shown by a branch run where the flick check is judged.
- [ ] The hand-kept list of painter files no longer decides whether the compositor is built; kit/docs/ci.md and agents/ci.md say what is true.
- [ ] Checked by the coordinator and on main.

## Log

- 2026-12-22T05:37Z started
- 2026-12-22T05:40Z Pushed kit/t437-compositor-always (214b2112), from main at f4f27909.
  - The compositor (arm64) job now runs on every run of kit's jobs, not only for the hand-kept list of painter files. The list, the painter input, [painter] and ci painter are gone.
  - Every arm64 test job leaves the required marker, so a part that needs the compositor fails without it. Only x86_64, which never gets it, prints UNJUDGED.
  - focus-at-start did not honor the marker at all, even on main; it does now. The eight parts' messages and docstrings say what is true.
  - kit/docs/ci.md and agents/ci.md are updated in the same commit.
  - The cost, measured on main's run 50978377463: 1m38s of one arm64 runner beside a 4m17s build, so about 1.6 runner-minutes a run and no time to a verdict.
