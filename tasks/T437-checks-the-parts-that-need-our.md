---
id: T437
title: Checks: the parts that need our compositor are always judged on a branch
status: in-progress
owner: trackpad agent
area: kit
created: 2026-12-22
updated: 2026-12-22T05:31Z
---

## Goal

A behaviour check that needs our compositor can go green on a branch without having run.

On 2026-12-22 the scroll fix (T404) landed on a branch run whose new flick check was skipped: the kit workflow builds our compositor on a branch only when a hand-kept list of the painter's files changes, and that list missed the flick check, the window-size check, the compositor's own sources and the renderer pin. The run was green; its log said unjudged. The coordinator read the jobs and not that line.

The fix, measured on main's run 50978377463: the compositor builds in 1m38s beside the framework's build of 4m17s, and the shard that uses it already waits for both. So building it on every kit run costs about 1.6 runner-minutes and no time to a verdict, and a missing compositor can then be a failure on a branch as it is on main.

## Done when

- [ ] On a branch, every kit run that runs kit's jobs builds our compositor, and a missing compositor fails the arm64 shard that needs it; shown by a branch run where the flick check is judged.
- [ ] The hand-kept list of painter files no longer decides whether the compositor is built; kit/docs/ci.md and agents/ci.md say what is true.
- [ ] Checked by the coordinator and on main.
