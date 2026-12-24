---
id: T1161
title: Files — Check Quick Look when the active dialog changes
status: in-progress
owner: Files session agent
area: apps
created: 2026-12-24
updated: 2026-12-24T01:45Z
parent: T659
---

## Goal

When Files and two Open or Save dialogs show the same folder, a person may switch windows or close a dialog while a picture is loading. Check the existing controllers with delayed results and an independent selection and draft in each window.

Use generated content and controlled delivery. Keep this independent of the pending panel and chooser designs.

## Done when

- [ ] Exercise two concurrent callers with separate selection and Save draft, the shared folder and thumbnail queue, closing one request mid-read and switching the active viewer. Confirm the remaining request keeps its file, current picture, and draft.
- [ ] Count opens, cancellations and releases. Distinguish pending interface work from controller faults and give a repeatable case for any fault.

## Log

- 2026-12-24T01:43Z started
- 2026-12-24T01:43Z Combining the Kit request signal and Files chooser adapter with the same folder in two dialogs and a browser. Checking exact selection, draft and picture ownership across a late reply.
- 2026-12-24T01:45Z Kit creates a fresh AbortController per request. The replay will deliver the native protocol’s ended event to serveFileRequests and mount the chooser list from fileRequestServer. Main has the individual row and Quick Look hooks. I will compare the same cases with the signed combined dialog hook from T1098.
