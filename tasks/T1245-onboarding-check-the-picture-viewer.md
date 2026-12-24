---
id: T1245
title: Onboarding — Check the picture viewer choice against Settings
status: done
owner: Files dialog agent
area: apps
created: 2026-12-24
updated: 2026-12-24T05:24Z
parent: T497
---

## Goal

The first-run example offers one choice for all pictures, including Ask each time. Settings writes an installed app for one file type at a time. Test which parts of the example the current app interfaces can deliver.

Check how an interrupted setup resumes without replacing an independent choice in Settings. Keep real preferences and the design preview unchanged.

## Done when

- [x] Compare at least two picture types with different available apps and defaults. Distinguish skipping, system defaults and asking on every open using the actual Kit contract.
- [x] With generated choices, stop between writes and change a default in Settings. Check what Onboarding can safely report on reopening, with no automatic replay. Record any missing behavior or choice.

## Log

- 2026-12-24T05:19Z started
- 2026-12-24T05:20Z The full setup sample starts with Preview and offers Photo Studio or Ask each time. Kit reads one default and its source per type, and accepts one installed app for that type. T575’s reset is still open.
  - I will exercise the Settings controller against generated offers, close and reopen between choices, and check what remains knowable after a separate write or a timeout.
- 2026-12-24T05:21Z The public Settings and Kit paths ran under a recording host with four image types. Explicit Skip and a delivered Settings invitation caused zero writes. A wildcard invitation was rejected. Choosing Preview for WebP changed its source from inferred to personal. A viewer never offered for WebP produced zero writes. One removed from PNG before submit gave appUnavailable.
  - TIFF changed from no default to an inferred viewer when the offered apps changed. No preference was written. Neither that transient state nor a reset to the system’s viewer guarantees a question on every open.
- 2026-12-24T05:21Z checked: Compare at least two picture types with different available apps and defaults. Distinguish skipping, system defaults and asking on every open using the actual Kit contract.
- 2026-12-24T05:22Z The controlled replay in build/t1245 passed. After JPEG alone changed to Studio, PNG stayed Ink. Independent Settings choices then changed both to Preview. Remount showed the current personal choices and the old submission did nothing. Two deliberate confirmations changed both in the control.
  - Two timeouts gave identical immediate readings but different later defaults. A refreshed list retired an old action. Without refresh, a press on a still mounted offer could replace a newer choice. The writer accepts only type and app ID.
  - Recommend an explicit invitation to review current defaults or Skip. Read current choices again on return. Never replay a draft or infer a save from delivery. Which pictures belong together and always asking need separate decisions. This exercised real public JS and the controller with generated host replies only.
- 2026-12-24T05:22Z checked: With generated choices, stop between writes and change a default in Settings. Check what Onboarding can safely report on reopening, with no automatic replay. Record any missing behavior or choice.
- 2026-12-24T05:23Z Coordinator repeated the four-type replay. The output matched exactly. Settings accepted only an explicit offered app for one type. A return from an invitation was no evidence of a saved choice.
- 2026-12-24T05:23Z done
- 2026-12-24T05:24Z Kept the review result in T497 alongside the current example. No default or presentation change.

## Result

The setup example is broader than the shared writer. JPEG and PNG choices can differ. A timed-out save can still take effect later. Reopening should read current defaults and never repeat the earlier action.

An invitation to Settings or Skip works with today’s interface. Ask each time is a separate behavior. No real settings or preview changed.
