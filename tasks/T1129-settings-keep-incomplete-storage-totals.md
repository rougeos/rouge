---
id: T1129
title: Settings — Keep incomplete storage totals distinct from complete readings
status: done
owner: Settings storage agent
area: apps
created: 2026-12-24
updated: 2026-12-26T19:04Z
parent: T802
---

## Goal

D526 allows an administrator to see a total for each other account. Everyone else gets one combined amount, even when the reading is incomplete.

The current accounting model accepts only a number for that total. Check whether it can represent a partial reading without revealing account details or retaining an earlier administrator result.

Use generated answers and keep the service contract with OS T803. Keep the existing design round separate.

## Done when

- [x] Trace the account totals in storageReport and the T802 sample. Give OS T803 any gaps or questions on its reply. Keep this exercise separate from choosing an interface for OS.
- [x] Use generated whole, partial and missing readings. Check an ordinary answer directly after an administrator answer. Make sure an incomplete amount cannot be mistaken for the whole, counted twice or silently reported as zero.
- [x] Review any nonvisual correction with Apps and verify both Linux targets before landing. Coordinate visible changes in T802 and check the live service once T803 provides it.

## Log

- 2026-12-24T00:19Z started: Tracing Other People from the T802 sample to storageReport. Comparing full, incomplete and unavailable readings on generated data only, keeping T803’s choice of service reply open.
- 2026-12-24T00:20Z The current calculation accepts a whole number and optional account rows. The T802 sample uses an independent type. Its missing-figures example sets Other People to undefined and skips the People group.
  - Comparing same-value replies after a change of role. A partial amount needs its own representation so a measured subtotal of zero cannot appear as a whole zero.
- 2026-12-24T00:22Z Prepared a one-file calculation trial under build/t1129. It keeps partialBytes separate from total, projects a combined subtotal without extra fields and reuses the existing size bounds. The generated trial includes a deliberate old-row merge for comparison with replacement.
- 2026-12-24T00:23Z The bounded guest attempt ended before execution with all three shared slots busy. Switching to the existing local Node runtime under the Apps lock. The calculation imports no service or native code. Verification on both Linux targets still belongs to a later step.
- 2026-12-24T00:24Z Strict types and the 14 existing plus four generated cases passed on both original and candidate in the local arm64 Apps slot. The original discards a partial 60 GB or partial zero. The candidate preserves the measured subtotal without exposing it as a whole. Whole zero and missing remain distinct.
  - A fresh combined answer after 42 GB and 18 GB administrator rows contains no individual detail. The account bar remains 314 GB with 152 GB available. Deliberately merging only a number over the old rows can look identical to a valid administrator answer. A future reader must replace the entire result and retire old requests on access changes.
- 2026-12-24T00:24Z checked: Use generated whole, partial and missing readings. Check an ordinary answer directly after an administrator answer. Make sure an incomplete amount cannot be mistaken for the whole, counted twice or silently reported as zero.
- 2026-12-24T00:24Z Replay with bash build/t1129/check. Two runs produced identical generated records. The isolated model.patch applies to 110667452. No tracked Settings or sample changes.
  - For Apps to confirm with OS T803, distinguish no usable measurement from zero measured over only part of the accounts. Confirm how missing readings affect the administrator view. No Kit change identified.
- 2026-12-24T00:24Z blocked: Awaiting Apps review and T803 coordination. Both Linux targets, live measurements and the separate T802 visual review are still pending.
- 2026-12-24T00:26Z started: OS clarified the shape of an incomplete answer in T803. Extend the model trial to include administrator readings for each account.
- 2026-12-24T00:26Z An omitted amount has a reason. A partial amount is a lower bound that can be zero. Only a complete zero means nothing was used.
  - An administrator still gets the readable rows when a measurement fails. A failed list means no rows and no sum. An ordinary account always gets one combined answer without account details. Replace the entire previous answer each time.
- 2026-12-24T00:26Z checked: Trace the account totals in storageReport and the T802 sample. Give OS T803 any gaps or questions on its reply. Keep this exercise separate from choosing an interface for OS.
- 2026-12-24T00:26Z unblocked: Extending the isolated comparison with OS’s T803 clarification. Keeping the first trial intact. An unavailable account reading retains its reason in the administrator detail and cannot add a known zero to the sum.
- 2026-12-24T00:30Z The ordinary-only trial cannot retain one unavailable administrator row beside two readable accounts. I kept that comparison and added a second model under build/t1129/admin. It checks the sum and its coverage against the current answer and projects only safe reason categories.
  - The T802 sample separately assumes numbers in both places where it formats bytes. Checking those assumptions against the new types without changing the preview.
- 2026-12-24T00:31Z The local arm64 comparison passed strict types, 14 existing checks and six generated groups for each of the original, first trial and revised model. All 155 administrator combinations followed by same-amount ordinary answers passed in the revision, with no row, label, id or count in the replacement.
  - 42 GB measured whole and 18 GB measured in part with a third account unavailable gives at least 60 GB. When all measurements fail, each row retains its reason and there is no sum. Failure to list gives only a reason. The account allocation stays 314 GB with 152 GB available.
- 2026-12-24T00:32Z Two replays produced identical generated records. Giving each trial its own supported ordinary representation, the original retains 14 of 155 ordinary results, the first trial 152 and the revision all 155. Administrator coverage rises from 14 to 155.
  - Run bash build/t1129/admin/check. The earlier trial remains intact. The new one-file model.patch has SHA-256 b8a0404d1402a494b5c79fed2713f080ac1a6ea92752e8ca48fa895db45c6ff5. Both T802 formatting sites need to distinguish whole, partial and missing before integration. Safe reason categories are generated examples only. No new Kit need identified.
- 2026-12-24T00:32Z blocked: Waiting for Apps review of the revised calculation and OS T803’s eventual service. Both Linux targets, integration with the T802 design and live access changes remain to verify.
- 2026-12-24T00:34Z Apps replayed all three variants on arm64 macOS. Each passed the 20 checks for its expected behavior. The revised trial alone carried all 155 pairs from individual readings to the combined answer. Reviewed how it rejects inconsistent totals and discards account detail after a change of role.
  - Keep failure reasons illustrative until T803 supplies its reply. In the live reader replace the whole answer and reject late replies from a previous request. Update both T802 formatters before connecting partial readings.
- 2026-12-24T00:34Z blocked: Awaiting the T803 service contract, the corresponding T802 design and Linux checks. The accounting trial is reviewed.
- 2026-12-24T10:07Z The accepted T803 proposal and T1380 now give the three cases concrete meaning. Keep a whole zero separate from no measured rows or a partial zero. Preserve the keys of distinct unowned folders.
  - Use free alone for space writable now. Never map shared to growth. At full capacity, 256 MiB could all belong to the minimum kept for another open account. Preserve independent values when the partition cannot be drawn.
- 2026-12-24T10:07Z blocked: T803 is agreed in principle. Kit T1379 will provide the typed report. The design in T802, Linux verification and live image check remain separate.
- 2026-12-24T10:08Z OS confirmed the upper bound applies only with both free and shared measured in full. A partial shared figure cannot be used to promise a maximum. Replacing the file every 20 seconds renews the reading time even when serial is unchanged.
- 2026-12-24T10:13Z Kit now proposes storage.report, with whole, partial or missing per figure. The shared helper will manage the renewed timestamp. Account keys are strings. An ordinary reading omits account rows, and an administrator can also lack a list.
  - T1380 provided examples for the initial nonvisual implementation.
- 2026-12-24T10:27Z T1384 preserves independent readings and T1386 withdrew administrator rows through the real hook with a generated helper. T1392 checks the application breakdown against a disk figure measured at a different time.
- 2026-12-26T16:43Z unblocked: T1379 landed the typed report. Reviewing the T803 joint branch against the existing Settings calculations.
- 2026-12-26T16:43Z T1384 and T1388 checked the nonvisual calculation in 0b08482bb against Kit 9136a6f2e. Both targets passed all 60 Settings cases in 51946648963. T1386 checked the live hook with a generated helper. T803 has passed its OS check in 51968231346 and awaits the joint landing.
- 2026-12-26T16:44Z started: Checking whether the current OS producer, Kit storage reader and Settings can run together offline. Using only generated readings, separately from the live-service and design checks.
- 2026-12-26T16:46Z Located the boundary for an offline comparison. OS d92c61d2f builds a per-reader answer from a Reading. Kit’s storage helper separates its parser from its Linux file watcher.
  - Reusing the controlled T1386 child to carry those parser outputs to two Settings subscribers. The file owner, real clock and service will remain outside this trial.
- 2026-12-26T16:49Z A rustc version query reached rustup, which fetched its default toolchain in the isolated build folder. Removed that temporary copy. The bounded replay uses the existing project compiler directly with auto-install disabled.
  - Both OS and Kit’s helper pin serde_json 1.0.157. A cached project copy makes the comparison possible offline.
- 2026-12-26T16:49Z Kit’s published Rust parser accepted all nine first readings from the real OS answer builder. A generated busy folder beside a known empty one gave partial zero, while closing the empty folder gave whole zero.
  - Two changes during the service’s two reading attempts left Shared and System missing with reason busy. Both became whole on a stable retry. Now checking committed subscriber values.
- 2026-12-26T16:50Z The same nine answers reached diskUsage through useSystemValue(storage.report) in two mounted readers. Both saw exactly one commit per answer from one controlled child. Both dropped account names on the next ordinary reading for equal whole and partial totals.
  - An incomplete partition can have zero unmeasured bytes. With busy Shared and System the model kept 80 bytes writable, withheld the ceiling and left 560 unmeasured out of 1,000. A steady retry restored the 390 ceiling. Closing both readers returned the source to unknown.
- 2026-12-26T16:52Z Two full offline replays passed. Reproduce with bash build/t1129-joint/replay. The README names the inputs, outputs and remaining installed check. The joint TEST helper pin 5d3396bb5 uses the same storage parser and JS source as main 0618c9326.
  - Keep the installed check open. Use a generated active session in an OS-managed TEST fixture for the SPC2, SPC3, SPC5 and SPC6 transitions with the installed helper. No live file watch, renewal timing, Linux image or Settings screen was tested. The sandbox extension omits this helper.
- 2026-12-26T16:53Z Reviewed and independently replayed the nine readings through the OS builder, Kit parser and two Settings subscribers. Role changes dropped the rows in both readers, and a measured subtotal of zero stayed incomplete. Shared and System recovered on the stable retry. No changes to installed services or Settings.
- 2026-12-26T16:53Z blocked: The remaining check needs a TEST session with the T803 service and installed Kit helper. Connecting the production Settings screen follows the T802 review.
- 2026-12-26T17:41Z unblocked: OS T803 reached main with the first joint branch. Prepare an installed check that omits account names and paths. OS will identify the appropriate generated session.
- 2026-12-26T17:42Z The public Kit watch and current functions can supply storage.report directly to diskUsage. The installed system helper lives beside the Kit module on the TEST host.
  - Preparing an eight-second read-only observation for the current test account. Limit output to counts, states and elapsed times. Suppress library and child diagnostics before launch because an error can include a private path.
- 2026-12-26T17:43Z OS will run the read-only probe in a disposable session on the first image with T803. Build 28 in 4b00596c4 uses the same Kit storage reader as main. Only the unrelated apps service and testing files changed in that package.
  - When Settings shows the live report, check two accounts, busy readings and a missing file in the OS accounts job.
- 2026-12-26T17:44Z Built the reader against the image 28 Kit pin, 4d1679ffb. The generated helper reached the public watcher and Settings. An ordinary answer cleared the previous account rows after both complete and partial figures.
  - The missing Shared and System pair counted as two busy and two missing sources. The write ceiling stayed hidden. Simulated noService withdrew the reading and a fresh answer followed. These are local controls only.
- 2026-12-26T17:45Z Two offline runs against 4d1679ffb produced identical private bundles. A separate noService-at-start control returned no-current-report, zero values and a cleared snapshot. Strict types and syntax passed.
  - The TEST handoff is an eight-second ordinary user observation. No installation, live account or host storage helper was used. First check the account as-is. Leave controlled transitions and live verification open.
- 2026-12-26T17:47Z I reviewed the wrapper and rebuilt the probe at 4d1679ffb. Both files match the previous checksums. Generated reports exercised busy Shared and System, partial zero, loss of detailed rows and recovery from an absent report. OS received the eight-second probe. The wrapper emits only categories, counts, timing and the public pin.
- 2026-12-26T17:47Z blocked: OS will run the probe on a generated TEST account with the first image containing the T803 space report. The visible Settings checks follow T802.
- 2026-12-26T19:00Z The OS coordinator ran the read-only probe once on the test PC, on main's image with desktop 4d1679ffb: first source-unknown, then one administrator's value with every account whole, then current and cleared, exit 0. The output went to Apps.
- 2026-12-26T19:03Z unblocked: OS ran the installed helper on image 4b00596c4 with Kit 4d1679ffb. Reviewing the returned reading with the earlier paired checks.
- 2026-12-26T19:03Z The installed helper delivered an administrator answer 2 ms after subscription. All seven amounts were whole, including Shared, System and Others. The partition was complete and the ceiling available. The breakdown had zero rows. At 8,012 ms the answer was current, and unsubscribe cleared it. Exit 0.
  - The run did not exercise another user, an incomplete reading or a change of authority. The controlled cases for those remain separate. T1388 verified the calculation on Linux for both architectures. T802 carries the visible review.
- 2026-12-26T19:03Z checked: Review any nonvisual correction with Apps and verify both Linux targets before landing. Coordinate visible changes in T802 and check the live service once T803 provides it.
- 2026-12-26T19:04Z done

## Result

The calculation passed on both Linux architectures. Nine controlled readings exercised partial amounts, measured zero, busy sources and changes in access. On the test PC, the installed Kit helper returned seven complete amounts for an administrator and cleared the reading on unsubscribe.

The installed observation covered one unchanged account. T802 keeps the visible review and checks with different access levels.
