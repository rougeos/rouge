---
id: T711
title: Files — Load visible thumbnails with the shared picture reader
status: in-progress
owner: Files actions agent
area: apps
created: 2026-12-23
updated: 2026-12-23T11:26Z
parent: T524
---

## Goal

Connect the staged in-memory queue to the Files reader and Kit’s agreed picture contract. Use the real queue for both ordinary windows and dialogs. A foreground picture must not wait for a thumbnail. Do not change the design, start a decoder directly or store anything on disk.

Use generated content and a controlled Kit call until T681 exists. Keep thumbnail requests restricted to the agreed formats. Supply the same selected item to Quick Look.

## Done when

- [x] Reuse the reviewed queue, a single file type helper and the T706 reader. Keep the queue bounded across windows and mark every thumbnail request as background.
- [x] Check foreground work during scrolling, delayed cancellation, an unmodified selection and a file replaced while decoding. Discard unused results without blanking a selected picture.
- [ ] Verify against Kit T681 and land the nonvisual code on passing checks for both architectures.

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
