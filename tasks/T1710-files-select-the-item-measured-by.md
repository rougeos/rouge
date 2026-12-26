---
id: T1710
title: Files — Select the item measured by Storage and confirm the visible row
status: in-progress
owner: apps-coordinator
area: apps
created: 2026-12-26
updated: 2026-12-26T15:35Z
parent: T802
---

## Goal

Kit T1041 landed the request and reply protocol. Its example uses an in-memory browser. Connect the real Files session to the same request. T1040 and T1042 cover lookalike labels and a search hiding the intended row. Keep the Storage design in T802.

The request identifies the folder and item that Settings measured. Never rebuild a path from the displayed name. Confirm success only for the correct row in the presented Files window.

## Done when

- [ ] Use the exact folder and item identities on a generated Home. Check a changed or missing item, no proof, refusal, a second request, cancellation and an expired request. Keep the prior browser unchanged on refusal and avoid automatic retries.
- [ ] Show the item after clearing a filter that hid it. Back returns to the old search, selection and sort. Verify that a late frame or navigation away cannot confirm a different row. Preserve ordinary Open and restore behavior.
- [ ] Check active and windowless Files with the actual Kit service on both architectures. Verify the selected row and front window through the installed launcher separately. Leave the Settings action unavailable until the measurement and reply are both supported.

## Log

- 2026-12-26T15:32Z started: Tracing the Kit request, presented-frame contract, Files identity checks and navigation before integrating the service.
- 2026-12-26T15:35Z Confirmed the T1041 example opens a second window only after replying. With two windows in one commit, the first window to draw can answer for the batch. Kit T1713 covers that case before T1709. Work here is on the existing single browser.
