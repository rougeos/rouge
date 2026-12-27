---
id: T1078
title: Files — Use the chooser’s visible rows for Quick Look
status: done
owner: Files session agent
area: apps
created: 2026-12-23
updated: 2026-12-24T03:02Z
parent: T659
---

## Goal

The T1077 rehearsal exposed a picture during filtering when Quick Look used the whole folder. Using the filtered listing to detect a new thumbnail revision spent a retry too early instead.

Connect the real chooser controllers so the table, folder actions and picture reader share the visible rows. Keep the original snapshot for file revisions and Save evidence. Leave showing or hiding the preview with its window.

## Done when

- [x] Share one current filtered and searched row index between navigation, previews and thumbnails. A filter change alone cannot spend the retry reserved for an updated directory. Avoid a second sort for the same view.
- [x] Cover a delayed filter, a stale picture arriving after the caller leaves and a hidden Save target needing Replace. Keep drafts and selections independent in two requests. Check types, structure and the relevant controller suites.
- [ ] Review the changes and verify both Linux targets before landing. No desktop route, new window or visual approval is part of this controller work.

## Log

- 2026-12-23T22:13Z started: Connecting Quick Look to the filtered rows used for chooser navigation. Testing delayed matching, thumbnail retries, caller cancellation and exact draft confirmation on the joint tree.
- 2026-12-23T22:14Z The joint tree already contains the folder actions and request adapter. The folder actions compute the filtered and searched rows once. I will share that result with the table and Quick Look, preserving the original folder snapshot for thumbnail retries.
- 2026-12-23T22:16Z Both negative controls failed where expected in private guest copies. The full index retained a hidden JPEG while matching. A filtered revision spent the retry on the filter switch.
  - The intended wiring passed three new tests, the first nine-suite run, Files types and structure. Replaying the combined view with the real Linux picture reader next.
- 2026-12-23T22:18Z checked: Share one current filtered and searched row index between navigation, previews and thumbnails. A filter change alone cannot spend the retry reserved for an updated directory. Avoid a second sort for the same view.
- 2026-12-23T22:18Z checked: Cover a delayed filter, a stale picture arriving after the caller leaves and a hidden Save target needing Replace. Keep drafts and selections independent in two requests. Check types, structure and the relevant controller suites.
- 2026-12-23T22:18Z The review patch passed scoped Files types, structure for 39 sources and 197 tests in nine suites. One macOS-only check skipped.
  - All 11 combined Linux replays passed with real JPEGs. All 32 handles closed. Only a fresh Replace submitted the hidden draft name and the matching folder and file identities to the controlled pin.
  - Each incorrect listing input still fails its own regression. The checked guest tree came from the exact base and review patch after a file copy failed a checksum.
- 2026-12-23T22:18Z blocked: Waiting for Apps review before signing. Joint verification on both Linux targets remains open.
- 2026-12-23T22:19Z unblocked
- 2026-12-23T22:19Z Compared all 69 Apps inputs in the test archive with the reviewed tree. Replayed 197 tests and 11 combined cases on Linux arm64. The macOS case was skipped. All 32 picture handles closed and all 26 images were released, including five retired by the test.
  - Verified the signature and exact patch at 6ab033e20 on d04917fda and asked Kit to include it in the next joint run. No window is registered yet.
- 2026-12-23T22:19Z Signed locally as 6ab033e20544f0362251f3a7acd9e284d0207c0a on d04917fda after Apps review.
  - The signatures of the commit and its parent verified with the configured public key. The committed diff matches the reviewed patch byte for byte, all three source hashes match and the worktree is clean. No push.
- 2026-12-23T22:19Z blocked: Waiting for the joint Kit checks on both Linux architectures and coordinator landing.
- 2026-12-23T22:20Z Kit confirmed 6ab033e20 is queued for the next combined run. The current build continues separately.
- 2026-12-24T02:26Z Kit landed 50b7ee925 in b6fe0bf4e while x86_64 was still building. Compared all of apps and kit with 584242e90 in 51486420154. Both directories match. The arm64 and macOS checks passed.
- 2026-12-24T02:26Z blocked: On main. Waiting for the x86_64 result of 51486420154 before closing this task.
- 2026-12-24T03:02Z Run 51486420154 on 584242e90 passed on both Linux targets. Kit reported 492 Files tests passed and one skipped per target, with no failures.
  - The apps and kit directories match the merge at b6fe0bf4e. Kit agreed to wait for both results before the next merge.
- 2026-12-24T03:02Z done

## Result

Quick Look and thumbnails in the chooser follow the same filtered rows as navigation. A retired search cannot bring back an old picture. T659 retains the visible chooser. Landed at 50b7ee925.

Both Linux suites passed. The final item remains unchecked because x86_64 finished after landing.
