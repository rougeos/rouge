---
id: T940
title: Files — Apply the requesting app’s file type filters in Open and Save
status: done
owner: Files dialogs agent
area: apps
created: 2026-12-23
updated: 2026-12-23T19:35Z
parent: T659
---

## Goal

The current Files prototype refuses requests with filters. Applications commonly ask for only pictures, a particular document format or all files.

Use the shared chooser work in T935 and T936. Keep display filtering separate from granting access. First compare the existing type information with these requests, then try the missing pieces in isolation.

## Done when

- [x] Agree with Kit T935 how filter identity, an initial filter, MIME types and name patterns are represented. Document the behavior for unsupported options and an absent or mismatched initial choice.
- [x] Exercise common requests in a generated Home. Keep folder navigation and the Save draft when switching types. Verify file choices, byte names, cancellation and the filter sent back without a real grant.
- [x] Review against the Kit contract. Keep the dialog design in T659 and verify any production change on both Linux targets before landing.

## Log

- 2026-12-23T17:31Z started
- 2026-12-23T17:32Z Kit confirmed separate declarations for filters, several files and several folders. Until Files can handle filters, the framework will refuse a nonempty filter list before invoking the chooser. The trial can exercise matching independently.
- 2026-12-23T17:33Z T936 rejects filters before listing. Files previewMime does not classify note.txt. The Kit Open With lookup is path-based and its answer carries a single fileKind.
  - Trying Kit’s existing Rust name and pattern matchers from e22e9b211 in scratch, with a generated ambiguity fixture and the T936 request code. T935 makes filters advisory.
- 2026-12-23T17:33Z Updated the trial to T935 at 72a0a39a9 and Kit e75a26b10. A nonempty list requires the filters capability. Omitted or mismatched hints start at index zero. A sole current filter arrives as one item at zero.
  - A choice with no active filter carries undefined. The service ignores invalid answer indices. Keep the local answer in range.
- 2026-12-23T17:33Z Kit T942 tracks matching names and MIME types for a whole batch without opening the files. T935 starts with the requested filter, or the first one if omitted. No filter is in use if there are none. A type is a hint, so the person can still choose other files.
- 2026-12-23T17:34Z Isolated optimized Kit opens.rs matching against 1236 lines of globs2 on arm64 Fedora. Median of three after database load for 60 and 12000 generated names respectively.
  - Name classification took 17.63 ms and 3317.46 ms. One *.jpg pattern took 0.014 ms and 2.094 ms. Rechecking image/* on 12000 already classified names took 0.090 ms.
  - Use a cancellable batch outside the UI thread, reuse classifications by exact name and skip MIME lookup for patterns alone. Sent the numbers and the public interface gap to Apps.
- 2026-12-23T17:35Z Confirmed the matching contract with Kit through the apps coordinator. A filter is its zero-based index, independent of label, and has MIME kinds or case-sensitive filename patterns. No active filter returns undefined.
  - Kit T942 covers matchFilters on a batch of names with cancellation and all matching indices. Use aliases, subclasses and major wildcards. Unknown stays distinct and matches */*, application/octet-stream or a matching pattern.
  - Non-text names match displayed text. Use the escaped name without the collision marker so *.png still matches. Keep exact bytes for selection and confirmation.
- 2026-12-23T17:35Z checked: Agree with Kit T935 how filter identity, an initial filter, MIME types and name patterns are represented. Document the behavior for unsupported options and an absent or mismatched initial choice.
- 2026-12-23T17:35Z Scratch trial passed with real T936 request and folder code under a filter adapter. Verified mixed patterns including *.[iI][cC][oO], unknown and tied types, duplicate labels, escaped bytes, ordered selections and changing filters during confirmation.
  - Navigation and Save preserved the draft. A hidden existing name still required Replace. An explicit nonmatch remained possible. Both early and pending cancellations cleared the request.
  - The gate, normalized inputs and final filter were simulated. No UI, pin or grant. Kit T942 and production checks on both Linux targets remain open.
- 2026-12-23T17:35Z checked: Exercise common requests in a generated Home. Keep folder navigation and the Save draft when switching types. Verify file choices, byte names, cancellation and the filter sent back without a real grant.
- 2026-12-23T17:44Z Kit supplied a concrete matcher in 797d04033. Advancing nonvisual Files logic on top of T936 while the framework checks that change. The desktop service and window design remain separate.
- 2026-12-23T17:44Z Started the nonvisual implementation on b05d6263c with the Kit 797d04033 API in a separate test tree. The matcher accepts original byte arrays. It uses replacement characters internally for invalid UTF-8, so Files must not substitute a label or the collision marker.
- 2026-12-23T17:46Z The internal chooser now keeps the cache snapshot intact for confirmation and derives visible rows using the public T942 batch interface. Non-text names go to Kit as their original bytes.
  - Type checking and the two existing chooser and launch test files on the development Mac passed with the T942 source overlay. 38 passed, two Linux-only cases skipped. Adding switch and cancellation coverage.
- 2026-12-23T17:49Z Ready for Apps review against T935 and Kit T942 aa1ecccba. One batch per listing up to MAX_NAMES, reused on menu changes. The full snapshot still governs Save conflicts. A refresh cannot silently confirm a subset.
  - Files type checking passed in the overlay. On macOS, 45 chooser and launch tests passed and two Linux cases skipped. On Linux arm64, all 19 chooser tests passed.
  - Generated Home also ran the public JS operation and Kit Rust matcher through a scratch subprocess in place of the addon. Nine filters used one call. The question mark pattern matched an invalid byte and literal U+FFFD, while a literal escape matched separately. The original byte keys survived confirmation.
  - The tracked tests supply controlled matching answers. Native addon integration and both Linux workflow checks remain for the combined tree. No UI, service registration, grants or portal requests.
- 2026-12-23T17:51Z Review found a pending filter switch could use an empty result while a folder refresh was matching, dropping still-compatible selections. Requested a check that keeps their order until the actual result. Hidden Save conflicts must still use the full listing.
- 2026-12-23T17:51Z Reproduced both review cases with failing tests. A filter switch during refresh discarded compatible names before matching finished. Open also accepted a hidden name if supplied by an outdated selection update.
- 2026-12-23T17:51Z Revised patch ready for review. Switching while matching keeps candidate keys in order until the latest filter has an answer. A refresh alone never reduces the choice. Open checks visible rows and Save still checks the full listing.
  - Files type checking passed against the aa1ecccba overlay. The two regressions now pass. macOS chooser and launch tests had 47 passes and two skips. Linux arm64 chooser tests had 21 passes. Repeated the generated nine-filter Kit replay successfully.
- 2026-12-23T17:51Z Signed 888e126eb4fa8fdfe37c48c46698f96424fa8df3 on kit/t940-files-filters. The two-file diff before and after commit matched the approved patch byte for byte. No push or workflow.
- 2026-12-23T17:51Z blocked: Waiting for the combined Files and Kit native checks on both Linux targets.
- 2026-12-23T17:52Z Verified the signed diff and sent 888e126eb to Kit for checks after T936 and T942. Reviewed the switch while matching, byte-name batches and Save conflict check. The public matcher still needs the real native binding in the combined build.
- 2026-12-23T17:58Z Kit confirmed it will include this change after T942. The first matcher run found three test fixture problems. Kit corrected the tests and is checking a3a7eb578, including the 255-byte filter entry limit.
- 2026-12-23T17:58Z blocked: Waiting for T942 and joint native checks on both Linux targets. Kit will include the Files change after its matcher.
- 2026-12-23T18:08Z Kit’s revised matcher at a3a7eb578 passed the targeted arm64 checks. Its public exports are unchanged. Each entry can use up to 255 bytes. Ordinary filters took about 10 ms for 12,000 names in Kit’s trial.
  - Files supplies a cancellation signal and discards the batch on a new listing, visit or close. The same batch covers every filter in the request. T954 will rerun the chooser with this matcher.
- 2026-12-23T18:08Z blocked: Waiting for the combined Kit and Files run with T942 on both Linux architectures.
- 2026-12-23T18:13Z blocked: Kit included the reviewed change in kit/joint-c1. Waiting for the run ID and checks on both Linux targets.
- 2026-12-23T18:40Z Confirmed the reviewed change in Kit run 51407557066 on kit/joint-c2 at 3703f545c. The run began at 18:31 UTC. Check both Linux targets before closing.
- 2026-12-23T18:40Z blocked: Waiting for the results of Kit run 51407557066 and the landing. Check by 19:31 UTC.
- 2026-12-23T19:02Z Read the arm64 unit log of 51407557066 on 3703f545c. Files passed 368 checks. The missing-helper case skipped because the helper was available. The x86_64 build has started.
- 2026-12-23T19:31Z At 19:31 UTC the last shared answer still showed the x86_64 unit job in progress after about 22 minutes. The two previous full x86_64 unit jobs ran 21 min 51 s and 22 min 27 s. Asked Kit once about that job. Check the result again by 19:41 UTC.
- 2026-12-23T19:33Z unblocked
- 2026-12-23T19:33Z Read both unit logs from 51407557066 at 3703f545c. On each Linux target Files passed 368 checks and skipped the one for a missing picture helper. All five app suites passed 427 checks per target. Sent Kit the approval to land. Compare the Files tree on main before closing.
- 2026-12-23T19:33Z checked: Review against the Kit contract. Keep the dialog design in T659 and verify any production change on both Linux targets before landing.
- 2026-12-23T19:33Z blocked: Waiting for Kit to land the approved joint tree on main.
- 2026-12-23T19:34Z unblocked
- 2026-12-23T19:35Z done

## Result

Open and Save apply the app’s chosen file types and report the selected filter. The visible dialogs remain in T659.

Landed in 48a5164ec. The Files tree at 4412a5210 matches run 51407557066 on both Linux targets.
