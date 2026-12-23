---
id: T765
title: Preview — Read pictures and PDF pages through the Kit decoder interface
status: done
owner: Preview window agent
area: apps
created: 2026-12-23
updated: 2026-12-23T12:40Z
parent: T103
---

## Goal

Use Kit T681 in the Preview controller after the T738 document source. Replace the sample interface with the actual shared result types and default reader. Retain deterministic tests that supply a controlled reader.

Keep the original untouched and release handles and decoded pictures at the right time. An app running low on picture memory must not imply that the document is damaged. Keep the design round, actual decoder in the image and Flatpak support separate.

## Done when

- [x] Use the Kit result, format list and reader. Verify a real call in an environment without the helper, with no fallback decoder. Keep the T738 source and T710 page behavior intact.
- [x] Cover noRoom and cancellation while changing pages. Release only owned resources, never show stale content, and avoid an unbounded retry loop. Report remaining platform gaps.
- [x] Review the app changes, workspace lock and tests, then land after T681 and T738 with both Linux architectures green.

## Log

- 2026-12-23T11:26Z started: Checking T738 and Kit T681’s actual picture interface and aligning error handling with Files. Keeping the integration separate from the sample and image.
- 2026-12-23T11:28Z A static import now uses Kit readPicture by default, including its format list, result and request size. T711 confirmed the same ownership model. A noRoom result carries no blame on the input and the same view does not automatically retry. A new page can load.
  - Typecheck, the offline lock comparison and 15 Mac tests passed against Kit 35738c8dd. This includes a real readPicture call without a decoder, a late canceled page and noRoom. The T690-only native test skipped for lack of a matching module. Rechecking with Kit’s new 086279893 and queuing one arm64 slot shared with T758, bounded by 11:39:07 UTC.
- 2026-12-23T11:29Z Kit 086279893 passed the same typecheck and 15 Mac checks. The native-only test remains skipped locally. The production default returns unsupported off Linux. Both controlled cases used the actual Kit format list and request shape. A late success after cancellation released exactly once and did not replace the newer result.
  - The Preview app and lock each add only the pictures workspace dependency. The app commit will stay above T738 alone. Its verification copy includes the complete T681 workspace. No fallback, packaging or design change.
- 2026-12-23T11:29Z checked: Use the Kit result, format list and reader. Verify a real call in an environment without the helper, with no fallback decoder. Keep the T738 source and T710 page behavior intact.
- 2026-12-23T11:29Z checked: Cover noRoom and cancellation while changing pages. Release only owned resources, never show stale content, and avoid an unbounded retry loop. Report remaining platform gaps.
- 2026-12-23T11:29Z Signed local commit a2979665c on kit/t765-preview-pictures above abb3474af. The combined verification checkout matches the exact clean merge with 086279893 at tree b37b0824f. SSH signature present. Git lacks a local allowed-signers list for independent trust verification. No push.
- 2026-12-23T11:30Z Kit’s standard reuse tool verified the matching module from 3d21dd205, run 51318229177. All 16 Preview tests now passed on macOS with no skips in the isolated merge. This includes the generated regular-file open and the no-helper picture response. No local build.
- 2026-12-23T11:30Z Reviewed a2979665c and checked that it merges with 086279893 into b37b0824f. Four Preview paths including the lock update. With the matching prebuilt module the macOS log shows 16 passes and no skips. This covers the unsupported response on macOS and controlled page changes. The image helper and packaged launch remain unproven.
- 2026-12-23T11:30Z The shared arm64 slot is still queued after two minutes. One bounded request covers T765 and both T758 byte-name cases, with separate logs and exit codes. The Mac suite is complete.
- 2026-12-23T11:35Z The shared lock opened after about 415 seconds. My test sandbox targeted a log folder on its read-only root, so setup stopped before any check. Corrected the mount inside its temporary area and resumed within the same deadline.
- 2026-12-23T11:39Z Linux arm64 completed at 11:39:01 UTC, seven seconds before the grouped deadline. The corrected sandbox waited 196 seconds for the slot. All three checks exited 0 in three seconds. Preview passed 14 of 16, skipping only the native module and the no-helper environment cases. Both passed on the Mac.
  - The actual packaged Linux helper, Flatpak launch support and the two hosted targets remain integration checks. T711 will carry the combined branch for review.
- 2026-12-23T11:40Z blocked: Reviewed the separate Preview and combined app runs. Submitted 0c180092d to Kit for the shared T681 run. Waiting for the Linux workflows and dependencies.
- 2026-12-23T11:52Z Kit started joint workflow 51324320934 at 11:46 UTC. Verified that cf5e0f863 includes 0c180092d, T681 with its timeout, T102, T726 and the test correction in e4e4e9a0d. Both app trees match the submitted source. Check the individual results by 12:31 UTC.
- 2026-12-23T12:38Z Read 51324320934 on cf5e0f863. All 19 executed jobs succeeded, seven skipped. Both Linux targets passed 130 Files and 15 Preview cases with one configuration skip in each app. The corrected folder eviction check passed in both logs. Waiting on the Kit dependencies before integration.
- 2026-12-23T12:40Z checked: Review the app changes, workspace lock and tests, then land after T681 and T738 with both Linux architectures green.
- 2026-12-23T12:40Z done

## Result

Landed in 84ca90ec9 after T681 and T738. The Preview source matches cf5e0f863. Both Linux jobs passed 15 checks and skipped the no-helper case, covered separately on the Mac. T701 still needs the packaged app and helper.
