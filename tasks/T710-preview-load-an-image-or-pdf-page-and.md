---
id: T710
title: Preview — Load an image or PDF page and cancel superseded work
status: done
owner: Preview window agent
area: apps
created: 2026-12-23
updated: 2026-12-23T11:12Z
parent: T103
---

## Goal

Build the document loading logic for the viewing app under apps/preview. Use the shared Kit picture interface from T681. Keep the document independent of window dimensions, launch permissions and the design in T643.

A late load must never put the previous page under a new title. Never modify an original. Use generated documents and a controlled decoder while the shared helper is being prepared.

## Done when

- [x] Request the selected page at the requested display size. Keep the original size and page count with the matching result.
- [x] Exercise changing documents, turning pages rapidly and closing during a request. Handle unsupported, locked or damaged files and release unneeded resources.
- [x] Review with the Kit interface and verify that the app workspace still builds offline. Land the checked nonvisual change separately from layout decisions.

## Log

- 2026-12-23T10:08Z started: Preparing the nonvisual document loader in its own branch. Checking the current Kit contract and offline workspace inputs before binding generated documents.
- 2026-12-23T10:09Z Kit supplied a draft picture request and result in #4813. Each page result includes the original dimensions and page count. Keep a file open through cancellation until the outstanding request settles. Use generated input while Kit confirms the interface.
- 2026-12-23T10:09Z Use the revised draft from Kit. Keep the OpenFile object alive. Pass an explicit list of formats and whether the work is in the background. The first picture can supply the document dimensions if they reach Kit T668 before the window appears.
- 2026-12-23T10:09Z Kit updated the draft in #4816. Hold an OpenFile, request foreground containment for one page in display pixels and supply the full format list. Use the result for the page count and original size. No separate probe or helper launch.
- 2026-12-23T10:11Z The private workspace installs offline from the existing cache. Its lockfile adds just Preview and its local link. The initial controller typechecks.
  - Two active requests per process let the latest page start while cancellation settles. A waiting selection belongs to its window and holds no file. Testing that changing a document cannot reuse its previous picture or page count.
- 2026-12-23T10:12Z Seven generated-input cases pass on the controller. A second viewer completed its own page during five rapid turns in the first. The late picture was released, and no open file closed while its borrower was active.
  - The tests use real files opened read-only in an isolated fixture, the real decodedImage call, a controlled picture reader and a stand-in for the native pixel store.
- 2026-12-23T10:13Z checked: Request the selected page at the requested display size. Keep the original size and page count with the matching result.
- 2026-12-23T10:13Z checked: Exercise changing documents, turning pages rapidly and closing during a request. Handle unsupported, locked or damaged files and release unneeded resources.
- 2026-12-23T10:13Z Local signed 092de9429 submitted for Apps review. Nine checks pass on macOS, including returning to page one after viewing another document, a changed page count and rejected reads.
  - Clean offline workspace install with scripts disabled, lock check, focused typecheck and a separate compatibility check against the agreed T681 draft and T690 OpenFile all pass. The Kit reader is still a controlled function.
- 2026-12-23T10:14Z All nine checks also passed on local arm64 Linux. The offline image resolver accepted 092de9429 with all 24 workspace links and the 125 dependency stand-ins. Source controller compatibility was checked against the agreed draft. The shared implementation is pending.
- 2026-12-23T10:14Z blocked: Local signed controller ready for Apps review. The live Kit picture call remains with T681.
- 2026-12-23T10:14Z Reviewed 092de9429, including the two local workspace lock entries and the agreed Kit interface. I read all nine passing cases on arm64 Linux and macOS. The image workspace resolver accepted the tree. A held request could not take another window’s turn or return an outdated page.
  - The tests used generated inputs, a controlled reader and a stand-in pixel store. Asked Kit for the next joint run. There is no launch entry or user document access in this change.
- 2026-12-23T10:16Z Kit accepted the change for its next joint run. Pushed the signed branch kit/t710-preview-document at 092de9429. The root test command discovers Preview through apps/* and Kit’s type check includes its source. Verify the nine results in both Linux logs.
- 2026-12-23T10:18Z blocked: Kit is running kit/joint-train-1223f at 5ef3e5bdf. Verified that it contains the reviewed Preview workspace and lockfile unchanged. Awaiting the Linux results on both architectures. Follow up at 11:03 UTC.
- 2026-12-23T10:54Z I checked 51307499335 at 5ef3e5bdf. All required arm64 jobs and macOS passed. The x86_64 build was running at 10:53 UTC.
- 2026-12-23T11:03Z The 11:03 UTC check found the x86_64 build passed and six jobs still running on 5ef3e5bdf. Asked Kit for the nine Preview cases on both architectures when finished.
- 2026-12-23T11:12Z unblocked: Checked workflow 51307499335 on 5ef3e5bdf. All 19 executed jobs passed. Both unit logs show nine Preview checks with no skips. The landed Preview tree and workspace lock match.
- 2026-12-23T11:12Z checked: Review with the Kit interface and verify that the app workspace still builds offline. Land the checked nonvisual change separately from layout decisions.
- 2026-12-23T11:12Z done

## Result

On main in 810fae12e. Preview can discard obsolete document and page loads. Both Linux targets passed against a controlled decoder. Live reading, the shared decoder, window and packaging remain separate.
