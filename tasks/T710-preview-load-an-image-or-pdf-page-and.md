---
id: T710
title: Preview — Load an image or PDF page and cancel superseded work
status: in-progress
owner: Preview window agent
area: apps
created: 2026-12-23
updated: 2026-12-23T10:09Z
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
