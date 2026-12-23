---
id: T1002
title: Files — Open the document invoked during a selection change
status: in-progress
owner: t1002-files-invoke
area: apps
created: 2026-12-23
updated: 2026-12-23T19:49Z
parent: T644
---

## Goal

Table can select a row and invoke Open in the same turn. The Open With prototype can ignore that first request when the previous render selected another document. Preserve the exact invoked row until the current selection and controller agree.

Use existing Files controllers in an isolated nonvisual trial. Do not open actual documents or change the registered design. Kit T1001 is responsible for eligibility and the edit guard.

## Done when

- [ ] Exercise invoking a different row in a single turn. Deliver only that item once. Cover an obsolete request after navigation, replacement at the same name, explicit deselection, rapid changes and unmount.
- [ ] Keep single-file, folder and explicit multi-document actions distinct. Preserve exact names and T921 ordering. Avoid a second launch when a response is delayed.
- [ ] Review the integration against T644 before landing and retain the installed and accessibility checks for the approved design.

## Log

- 2026-12-23T19:48Z started: Examining the current Files controllers and T644 selection guard in isolation. No registered UI changes or real document opens.
- 2026-12-23T19:49Z T644 checks the invoked file against the prior render’s selection. On main, T925 requires an already submitted handoff to finish unless explicitly canceled. Only unsubmitted actions may be dropped on navigation. T921 already owns an explicit group and its ordering.
  - The trial will bind one invoked row to the window state returned after selection and compare it to the visible row on commit. It will leave the separate group command alone.
- 2026-12-23T19:49Z Keep T925 behavior once the file has been submitted to an app. Only a request still waiting for the matching selection may be dropped automatically.
