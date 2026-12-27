---
id: T2117
title: Files — Check the first correct folder listing from the installed launcher
status: done
owner: apps-coordinator
area: apps
created: 2026-12-27
updated: 2026-12-27T16:19Z
parent: T2111
---

## Goal

The installed timer stops at the first presentation callback. T2003 used a hosted compositor to check rows. Prepare a short installed comparison using the T1441 record on generated folders only.

Compare cold starts with reactivation and small folders with a 12,000-entry folder. Keep the timing benchmark separate and use an OS-coordinated test slot.

## Done when

- [x] Verify that cold and retained launches can record the requested and old rows on a common clock with no personal names. Check the procedure with controlled data.
- [x] Run on an installed image, record the actual renderer and report both first presentation and first correct listing, including misses. State what the observation cannot prove.

## Log

- 2026-12-27T15:39Z assigned: apps-structure-review
- 2026-12-27T15:40Z started
- 2026-12-27T15:40Z Tracing the installed Files launcher and T1441 timing path. Preparing an offline check with generated inputs and existing T2003 evidence. The installed slot stays with OS and Apps coordination.
- 2026-12-27T15:41Z OS can run one reviewed script inside the test account on an installed image. Use one disposable folder with no network or elevated permissions. Finish within eight minutes including cleanup. Separate verdicts from private measurements. OS will record the machine state before and after.
- 2026-12-27T15:45Z The installed kit-react launcher preserves KIT_FIRST_ROWS. Files is a kept service and a caller does not pass this variable to its running owner. The record must begin on the Files unit itself.
  - T2003 used a headless compositor close operation. Installed sessions refuse that operation. Checking an isolated route without enabling test input.
- 2026-12-27T15:48Z The offline reader reproduced 8 cold and 8 retained hosted openings from T2003. It kept 64 frame records including 4 without display time and one sequence gap. Five final frames arrived after the settle check.
  - Generated 4 and 12,000 entry examples distinguish old and mixed rows, invisible rows, empty slots and missed presentation. Foreign keys, extra openings and reversed clocks are rejected.
  - OS can close via the normal control. Preparing an isolated Files-only runtime environment with generated Home and a private app database.
- 2026-12-27T15:51Z Prepared build/t2117/rows.py for OS. Mac replay matched all T2003 openings, with generated positive and negative controls. The separate offline rehearsal passed success, stale rows, a pre-existing override and interruption without calling a service.
  - Both requests use the installed Open call. The check measures from just before each caller starts on the same wall clock, with a monotonic cross-check. It checks the saved target in a copy of the generated database, the owner across a normal close and the new opening.
  - The recorder checks visible whole keys and the total count. It cannot verify glyphs, occlusion or rows offscreen. Logging adds cost. Renderer changes are recorded separately from frame times. Installed verification remains open.
- 2026-12-27T15:51Z checked: Verify that cold and retained launches can record the requested and old rows on a common clock with no personal names. Check the procedure with controlled data.
- 2026-12-27T15:51Z blocked: Waiting for the coordinated OS slot and installed review by the Apps coordinator. No installed session used in preparation.
- 2026-12-27T15:51Z I read the launcher, checked how the generated app folders are resolved, replayed 16 recorded launches and verified the stale, pre-existing override, interruption and normal rehearsals. Sent the reviewed script to OS. Only the installed check is outstanding.
- 2026-12-27T16:18Z unblocked: The installed run returned all four observations and a clean exit. Reviewing the frame and cleanup records.
- 2026-12-27T16:18Z assigned: apps-coordinator
- 2026-12-27T16:19Z The installed launcher used the Files source on main at ae8d13980. I checked the cold start and the retained process for each generated folder against the expected names, order and total count.
  - The first presentation and first correct listing coincided for every opening. The recorded rows never came from the preceding folder. The service reported GPU rendering.
  - Some later records lacked a presentation time and the recorder skipped some frame numbers. They give no evidence about those presentations. Keys do not establish icons, text, occlusion or offscreen contents.
  - The private records include both timings, renderer history and machine readings before and after. The script confirmed cleanup and normal service ownership. This is separate from the benchmark and the newer List check in T2118.
- 2026-12-27T16:19Z checked: Run on an installed image, record the actual renderer and report both first presentation and first correct listing, including misses. State what the observation cannot prove.
- 2026-12-27T16:19Z done

## Result

The installed Files window showed the requested rows at its first confirmed presentation for both generated folder sizes, on cold start and reopen.

Reopening was quicker in both pairs. The instrumented run identifies visible keys and total counts. It does not establish how the labels or icons looked.
