---
id: T711
title: Files — Load visible thumbnails with the shared picture reader
status: done
owner: Files actions agent
area: apps
created: 2026-12-23
updated: 2026-12-23T12:43Z
parent: T524
---

## Goal

Connect the staged in-memory queue to the Files reader and Kit’s agreed picture contract. Use the real queue for both ordinary windows and dialogs. A foreground picture must not wait for a thumbnail. Do not change the design, start a decoder directly or store anything on disk.

Use generated content and a controlled Kit call until T681 exists. Keep thumbnail requests restricted to the agreed formats. Supply the same selected item to Quick Look.

## Done when

- [x] Reuse the reviewed queue, a single file type helper and the T706 reader. Keep the queue bounded across windows and mark every thumbnail request as background.
- [x] Check foreground work during scrolling, delayed cancellation, an unmodified selection and a file replaced while decoding. Discard unused results without blanking a selected picture.
- [x] Verify against Kit T681 and land the nonvisual code on passing checks for both architectures.

## Log

- 2026-12-23T10:11Z started
- 2026-12-23T10:12Z Starting on the Files integration def540fd8. Reusing the in-memory queue and tests from 4cc790eef. Kit confirmed two shared background slots in Files and a separate Quick Look opener. Will exercise T681’s proposed readPicture shape using generated results without launching a decoder.
- 2026-12-23T10:13Z The restored T524 queue and 15 tests pass against the integrated reader in an isolated copy. FolderCache and the queue now use one suffix helper and one StaleListing type. T681’s foreground and background distinction is explicit on every row request. Adding coverage for images that arrive after a row was cancelled or replaced.
- 2026-12-23T10:15Z Focused typecheck passed with the supplied T681 declarations, T690 dd484193a, T102 bf39c02c5 and the T709 source. The integrated macOS run passed 83 checks with 12 platform skips. A scratch case confirmed an active Quick Look item keeps its thumbnail during scrolling, a late result and shutdown of the queue. The new checks also verify release when retirement occurs at the handoff.
  - The arm64 Linux job has waited one minute under the shared lock. This is a controlled picture call, with no decoder process or new native build.
- 2026-12-23T10:16Z Local signed commit d67f10f08 on kit/t711-files-visible-pictures. Linux arm64 waited about 2m20s for a shared slot, then ran 95 checks in 9.49s. 91 passed with four existing native-only skips. The isolated run includes the T709 source and its extra eviction check. No workflow or push.
  - Files asks only for JPEG, PNG, AVIF and SVG thumbnails. The source retains published pictures by reference and releases late, unpublished results. The real T681 implementation, wired table and hosted verification remain pending.
- 2026-12-23T10:17Z checked: Reuse the reviewed queue, a single file type helper and the T706 reader. Keep the queue bounded across windows and mark every thumbnail request as background.
- 2026-12-23T10:17Z checked: Check foreground work during scrolling, delayed cancellation, an unmodified selection and a file replaced while decoding. Discard unused results without blanking a selected picture.
- 2026-12-23T10:18Z Reviewed d67f10f08. The two shared background slots stay occupied through cancellation until the reader returns. Quick Look can open its own file during that wait. Checked the local runs with T709 included. Linux arm64 passed 91 with four skips and macOS passed 83 with twelve skips.
  - A published image can stay with Quick Look after the row scrolls away. Late unpublished results release their pixels. The actual decoder and both hosted Linux jobs are pending.
- 2026-12-23T10:18Z blocked: Waiting for Kit T681’s real readPicture call and combined checks on both Linux architectures. The signed nonvisual work and controlled checks are ready for review.
- 2026-12-23T10:19Z Kit confirmed that this will join the first T681 workflow. Keep it local until the shared picture reader is available.
- 2026-12-23T10:24Z At integration with T681, use Kit’s actual result types in Files and Preview. T718 confirmed the two temporary declarations differ on whether a successful response must contain an image. Keep their separate ownership and queue rules.
- 2026-12-23T11:19Z unblocked: Checking the combined foreground controller, dialog cancellation and occupied thumbnail slots on the current Files views. Only generated data and controlled picture calls.
- 2026-12-23T11:20Z Existing tests cover two busy thumbnail slots plus one direct foreground open, and cancellation across browser and dialog controllers with no real queue. Neither combines a session, the current selection hook and the two occupied slots across rapid changes. Building just that case under the isolated combined tree 87ccea9e3.
- 2026-12-23T11:21Z Combined test on macOS arm64 passed with the actual startFiles session, browser state, Open and Save requests, selected-item hook, source and shared visiblePictures queues. Browser and Open document slots were held for 181 ms. All 24 browser steps and two Save document reads finished before either slot was released. Median foreground open 0.60 ms, slowest 18.10 ms.
  - At step 12, cancelling Open during an unfinished read left Save’s item, saved draft and selection intact. The 24 superseded browser opens and cancelled Open yielded AbortError. All 55 handles closed once, two late results released once each, and only the newest browser and Save requests entered next.
  - One controlled Linux run entered the shared queue at 11:21:23 UTC with a 640s bound. No UI, native decoder, persistent cache or workflow.
- 2026-12-23T11:24Z After three minutes the single Linux check is still waiting for a shared slot. The lock has no numbered queue. A 640s timeout covers the wait and test together, ending at 11:32:03 UTC. No duplicate requested.
- 2026-12-23T11:24Z Kit T757 provides an optional app-specific cache path. The T758 trial remains isolated until the platform supplies an excluded directory. Keep Quick Look independent of the cache worker and skip cache use if unavailable.
- 2026-12-23T11:25Z Kit pushed the new picture reader on kit/t681-pictures at 35738c8dd. Use it in the production path with a controlled test reader. Cover noRoom separately from a damaged file. Keep the existing thumbnail formats, two background slots and cancellation checks.
- 2026-12-23T11:26Z Kit T681 is available at 35738c8dd. Signed local merge 1d35c5175 contains its exact 15 paths on main 78b004ab1. Replacing the provisional picture contract. A direct Node import reaches Kit React’s TypeScript parameter properties. Keeping the generic queue independent and bundling the production adapter for its test with the same setup as Kit.
- 2026-12-23T11:27Z The controlled arm64 Linux trial at 87ccea9e3 acquired the slot at 11:26:27 UTC after 304s. It passed in 1.30s. Both background calls were held for 237 ms, 26 foreground calls completed with median 1.04 ms and maximum 6.42 ms. All 25 superseded opens aborted, every one of 55 handles closed once, and two late results released once.
  - This check exercised the session, hook and queue. The host supplied generated handles, controlled picture answers and explicit queue teardown. It measures handoff and lifetime, without a decoder, automatic UI wiring or real helper scheduling.
- 2026-12-23T11:27Z Reviewed the arm64 result. With two occupied thumbnail slots, 26 controlled foreground opens completed in a median 1.04 ms, slowest 6.42 ms. The two late images were released, all 55 handles closed and the independent Save survived Open cancellation. This measures opening only, before a real decoder or UI.
- 2026-12-23T11:29Z Signed 16ca99903 locally on kit/t711-pictures after main 78b004ab1 plus 35738c8dd. The change is seven Files paths plus the workspace lock. Kit unchanged. Default readPicture, typed display size and results, four thumbnail formats, two shared background slots. noRoom leaves the icon until the row leaves and returns. No published image is released while it may still be held.
  - Offline workspace dry-run, whitespace, types and Mac Files suite passed with 88 checks and 15 Linux skips. The real Kit call returned unsupported on macOS and canceled with an aborted signal. No helper was launched.
  - Merge-tree clean with T709 views and newer T681 at 086279893. Staged T709, T722, T727, T102 and the latest T726 and T681 packages separately. Only the Files cache imports overlap T722. Combined types and the held-slot case passed.
  - The larger scratch run initially saw an old kind in the T730 eviction check. Its isolated repeat and the unchanged full rerun passed with 109 passes and 23 skips. Reported the intermittent failure for review in #5228.
- 2026-12-23T11:30Z blocked: Local Kit integration, combined selection checks and the signed change are ready. Waiting on the joint hosted run with T681.
- 2026-12-23T11:30Z Reviewed 16ca99903. The existing pool owns the two background slots. A noRoom response retains the ordinary icon and does not loop. A late unpublished picture is released. Checked the isolated macOS result of 88 passes and 15 skips. The combined rerun passed 109 with 23 skips after a T730 failure that is under investigation.
- 2026-12-23T11:34Z unblocked: Preparing the local integration over T681 with the saved-name, move, views and T730 test changes. Keeping Kit and Apps commits separate.
- 2026-12-23T11:38Z Combined Files check passed with 109 checks and 23 skips on macOS using the T102 and T726 packages. The only conflict resolving T722 was the reviewed cache imports. T730 matches e4e4e9a0d.
  - Adding T765 on T738 for the same joint run, with Kit T681 still at 086279893. No further queue requests after the prior 304s wait.
- 2026-12-23T11:39Z Signed combined review head 0c180092d. It includes T681 086279893 unchanged, T722 and T727, the Files views with T730, and T765 on T738. For the joint run include T102 b68b1d7c6 and T726 1d50f40bd.
  - Both app types passed with those packages. macOS Files passed 109 checks with 23 skips including the extra controlled trial among the passes. Preview passed 15 with one native skip. All 55 generated handles closed exactly once.
  - After the prerequisites the separate app patches reproduce both app directories and their lock byte for byte. No Kit code is needed in either app patch. The workflow and Linux results remain with the coordinators.
- 2026-12-23T11:39Z blocked: Combined signed change is ready for coordinator review and the joint workflow with Kit T681, T102 and T726.
- 2026-12-23T11:40Z blocked: Reviewed the import resolution, both app trees and lockfile. Pushed 0c180092d and sent Kit the joint run requirements including the T730 correction. Waiting for the T681 workflow.
- 2026-12-23T11:52Z Kit started joint workflow 51324320934 at 11:46 UTC. Verified that cf5e0f863 includes 0c180092d, T681 with its timeout, T102, T726 and the test correction in e4e4e9a0d. Both app trees match the submitted source. Check the individual results by 12:31 UTC.
- 2026-12-23T12:15Z At 12:13 UTC the arm64 job in 51324320934 passed 130 Files cases. The no-helper fallback was skipped in this configuration. The x86_64 result remains outstanding.
- 2026-12-23T12:32Z At the 12:31 UTC check six x86_64 jobs were still running after 45 minutes. Asked Kit for one handoff. Read the passing corrected eviction check on arm64.
- 2026-12-23T12:38Z Read 51324320934 on cf5e0f863. All 19 executed jobs succeeded, seven skipped. Both Linux targets passed 130 Files and 15 Preview cases with one configuration skip in each app. The corrected folder eviction check passed in both logs. Waiting on the Kit dependencies before integration.
- 2026-12-23T12:43Z checked: Verify against Kit T681 and land the nonvisual code on passing checks for both architectures.
- 2026-12-23T12:43Z done

## Result

Landed in 5d5dad814. The independent thumbnail queue and reader, folder cache, tests and Kit picture package match cf5e0f863. Both architectures passed the cases for delayed cancellation, scrolling and changes during reads.

T767 connects the view controllers. This change adds no persistent cache and does not enable a new view.
