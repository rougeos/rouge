---
id: T710
title: Preview — Load an image or PDF page and cancel superseded work
status: in-progress
owner: Preview window agent
area: apps
created: 2026-12-23
updated: 2026-12-23T10:12Z
parent: T103
---

## Goal

Build the document loading logic for the viewing app under apps/preview. Use the shared Kit picture interface from T681. Keep the document independent of window dimensions, launch permissions and the design in T643.

A late load must never put the previous page under a new title. Never modify an original. Use generated documents and a controlled decoder while the shared helper is being prepared.

## Done when

- [ ] Request the selected page at the requested display size. Keep the original size and page count with the matching result.
- [ ] Exercise changing documents, turning pages rapidly and closing during a request. Handle unsupported, locked or damaged files and release unneeded resources.
- [ ] Review with the Kit interface and verify that the app workspace still builds offline. Land the checked nonvisual change separately from layout decisions.

## Log

- 2026-12-23T10:08Z started: Preparing the nonvisual document loader in its own branch. Checking the current Kit contract and offline workspace inputs before binding generated documents.
- 2026-12-23T10:09Z Kit supplied a draft picture request and result in #4813. Each page result includes the original dimensions and page count. Keep a file open through cancellation until the outstanding request settles. Use generated input while Kit confirms the interface.
- 2026-12-23T10:09Z Use the revised draft from Kit. Keep the OpenFile object alive. Pass an explicit list of formats and whether the work is in the background. The first picture can supply the document dimensions if they reach Kit T668 before the window appears.
- 2026-12-23T10:09Z Kit updated the draft in #4816. Hold an OpenFile, request foreground containment for one page in display pixels and supply the full format list. Use the result for the page count and original size. No separate probe or helper launch.
- 2026-12-23T10:11Z The private workspace installs offline from the existing cache. Its lockfile adds just Preview and its local link. The initial controller typechecks.
  - Two active requests per process let the latest page start while cancellation settles. A waiting selection belongs to its window and holds no file. Testing that changing a document cannot reuse its previous picture or page count.
- 2026-12-23T10:12Z Seven generated-input cases pass on the controller. A second viewer completed its own page during five rapid turns in the first. The late picture was released, and no open file closed while its borrower was active.
  - The tests use real files opened read-only in an isolated fixture, the real decodedImage call, a controlled picture reader and a stand-in for the native pixel store.
