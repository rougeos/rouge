---
id: T963
title: Files — Check one Save name before asking to replace a file
status: done
owner: Files dialogs agent
area: apps
created: 2026-12-23
updated: 2026-12-23T19:35Z
parent: T659
---

## Goal

Apply the T960 result inside the nonvisual chooser. With a check supplied, observe the whole destination of one Save name. Hold the same observation through the Replace question. A new name may become occupied and a file asking for replacement may change.

Preserve the public Open selection rules and the no-check trial. Leave the real desktop handoff, UI and the response to replacement in T935, T659 and T929.

## Done when

- [x] Observe a suggestion once its location is ready. For a typed name coalesce edits or flush the current name on the first Save action before Replace. Reject an invalid name. Keep the caller’s exact folder, name and typed result separate from display labels.
- [x] Test a changed parent, a newly occupied name, a hidden file, a lost caller and two requests. A late reply or a new listing must never authorize a stale Replace. Only missing can confirm an absent destination. Do not give out an identity or hold a directory while waiting.
- [x] Review against the Kit handoff and run the relevant tests on both Linux targets before landing. Include cancellation, concurrent Open requests and retained window selections.

## Log

- 2026-12-23T18:23Z started
- 2026-12-23T18:23Z Starting from ea6b8ffc4. Reusing the existing folder stamp and path checks with a separate one-name Save mode. Keep Open membership strict and retain one observation per draft through the Replace question. A changed listing invalidates it without a new automatic read.
- 2026-12-23T18:26Z Kit clarified that the original failed or unavailable answer for a listed regular file goes to the check after explicit Replace. An absent name requires missing. A failed parent cannot establish a free destination. No new observation is taken for Replace.
  - A first test expected the file leaf for an absent suggested file. T954 correctly prefers the explicit draft when both are given. The corrected test now observes that draft as soon as its folder is ready.
- 2026-12-23T18:27Z Unsigned four-file change sent for Apps review. The controlled 24-character edit made one identity call after settling. The 250 ms interval is the trial value from T960. Pressing Save earlier flushed the current name. Replace reused the original typed answer.
  - A new file during the check invalidated a positive reply before completion even without watch delivery. Pending observations stopped on edit, visit or cancellation. A simultaneous Open completed independently. A byte parent and a new name were checked with the isolated T941 Kit module.
  - Strict types passed with Kit a3a7eb578 overlaid in scratch. Six suites passed 170 Linux arm64 checks plus the unreadable-folder check with reduced permissions. Seven unrelated checks skipped. macOS passed 150 with 28 skips. Six repeats of eight focused checks passed. No real pin, visual behavior or T929 policy.
- 2026-12-23T18:27Z checked: Observe a suggestion once its location is ready. For a typed name coalesce edits or flush the current name on the first Save action before Replace. Reject an invalid name. Keep the caller’s exact folder, name and typed result separate from display labels.
- 2026-12-23T18:27Z checked: Test a changed parent, a newly occupied name, a hidden file, a lost caller and two requests. A late reply or a new listing must never authorize a stale Replace. Only missing can confirm an absent destination. Do not give out an identity or hold a directory while waiting.
- 2026-12-23T18:27Z blocked: Waiting for Apps review and Kit verification on both Linux targets.
- 2026-12-23T18:28Z unblocked
- 2026-12-23T18:28Z First review found that the caller cannot tell when a Replace question is ready. Returning a positive signal only from the checked first Save, with no identity or name attached. The second call still requires the same displayed state.
- 2026-12-23T18:30Z The checked first Save now returns askReplace only for an eligible listed file. Nothing about its identity is returned. A premature Replace and a stale view return no prompt. The second call still requires the original displayed state.
  - Strict Files types and a separate caller check through fileRequests passed. Linux arm64 passed 171 with seven skips including a separate run for the unreadable folder. macOS passed 150 with 28 skips. All six runs of eight focused checks passed.
  - Revised unsigned patch adfe3b584e7b2800ff7dfaf1bf140d1c483939a34842e15362be5a8d384048e5.
- 2026-12-23T18:30Z blocked: Waiting for Apps review of the revised patch and Kit verification on both Linux targets.
- 2026-12-23T18:30Z Signed 765bb517a6f3fa9cf96396273eeab4a29a822ff3 locally after Apps review. Verified parent ea6b8ffc4 and the approved patch byte for byte. Waiting for native Kit checks on both targets.
- 2026-12-23T18:30Z blocked: Waiting for Kit verification on both Linux targets.
- 2026-12-23T18:31Z The caller can now distinguish a checked request for Replace from an invalid, interrupted or stale decision. Verified the signature, parent ea6b8ffc4 and reviewed four-file patch in 765bb517a. Sent to Kit for joint verification. T966 rehearses the handoff separately.
- 2026-12-23T18:33Z The reviewed patch matches 3703f545c on Kit’s joint branch. The new observer is optional and carries no permission. The trial registration remains separate.
- 2026-12-23T18:40Z Confirmed the reviewed change in Kit run 51407557066 on kit/joint-c2 at 3703f545c. The run began at 18:31 UTC. Check both Linux targets before closing.
- 2026-12-23T18:40Z blocked: Waiting for the results of Kit run 51407557066 and the landing. Check by 19:31 UTC.
- 2026-12-23T19:02Z Read the arm64 unit log of 51407557066 on 3703f545c. Files passed 368 checks. The missing-helper case skipped because the helper was available. The x86_64 build has started.
- 2026-12-23T19:08Z Kit T935 now distinguishes a name known to be missing from one whose identity cannot be read, even on a volume without stable identities. I checked the Files paths in 3818613bc. A new name requires missing. A listed file that disappeared cannot become a new Save or reach Replace. Kit still checks the final choice.
- 2026-12-23T19:33Z unblocked
- 2026-12-23T19:33Z Read both unit logs from 51407557066 at 3703f545c. On each Linux target Files passed 368 checks and skipped the one for a missing picture helper. All five app suites passed 427 checks per target. Sent Kit the approval to land. Compare the Files tree on main before closing.
- 2026-12-23T19:33Z checked: Review against the Kit handoff and run the relevant tests on both Linux targets before landing. Include cancellation, concurrent Open requests and retained window selections.
- 2026-12-23T19:33Z blocked: Waiting for Kit to land the approved joint tree on main.
- 2026-12-23T19:35Z unblocked
- 2026-12-23T19:35Z done

## Result

Save keeps the original folder and file observation through Replace. It checks a new name against the complete listing.

Landed in 4412a5210. The Files tree at 4412a5210 matches run 51407557066 on both Linux targets.
