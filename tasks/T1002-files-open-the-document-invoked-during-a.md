---
id: T1002
title: Files — Open the document invoked during a selection change
status: in-progress
owner: t1002-files-invoke
area: apps
created: 2026-12-23
updated: 2026-12-23T19:54Z
parent: T644
---

## Goal

Table can select a row and invoke Open in the same turn. The Open With prototype can ignore that first request when the previous render selected another document. Preserve the exact invoked row until the current selection and controller agree.

Use existing Files controllers in an isolated nonvisual trial. Do not open actual documents or change the registered design. Kit T1001 is responsible for eligibility and the edit guard.

## Done when

- [x] Exercise invoking a different row in a single turn. Deliver only that item once. Cover an obsolete request after navigation, replacement at the same name, explicit deselection, rapid changes and unmount.
- [x] Keep single-file, folder and explicit multi-document actions distinct. Preserve exact names and T921 ordering. Avoid a second launch when a response is delayed.
- [ ] Review the integration against T644 before landing and retain the installed and accessibility checks for the approved design.

## Log

- 2026-12-23T19:48Z started: Examining the current Files controllers and T644 selection guard in isolation. No registered UI changes or real document opens.
- 2026-12-23T19:49Z T644 checks the invoked file against the prior render’s selection. On main, T925 requires an already submitted handoff to finish unless explicitly canceled. Only unsubmitted actions may be dropped on navigation. T921 already owns an explicit group and its ordering.
  - The trial will bind one invoked row to the window state returned after selection and compare it to the visible row on commit. It will leave the separate group command alone.
- 2026-12-23T19:49Z Keep T925 behavior once the file has been submitted to an app. Only a request still waiting for the matching selection may be dropped automatically.
- 2026-12-23T19:51Z Reproduced an additional same-turn loss in the trial. After a fileMissing answer on one row, the next row’s first Open sent nothing. The request guard still compared against the old display after layout retired it. The first run passed 39 of 40 checks.
- 2026-12-23T19:52Z The first correction passed 40 checks. Two added stress cases then caught real gaps. A new folder listing could reuse a non-picture row, and a second invocation could arrive while busy with the reply in the same commit. Checking both the source listing and the state when invoked closes those gaps.
- 2026-12-23T19:53Z The isolated three-file patch on b7b300fd6 passes Files type checking and all 44 open tests, including 13 new cases. Real Kit JavaScript, an in-memory Files window and generated rows sent byte paths to a recording host. No app started.
  - Single-turn changes, older answers, replacements, rapid selection, explicit deselection, navigation and unmount are covered. Folder navigation and ordered T921 groups remain separate. A delayed answer cannot cause a repeated submission.
  - A different listing can discard an unsubmitted Open even when an unrelated item changed. The trial cannot identify an unseen filesystem replacement. T929 remains open and submitted work retains T925 behavior.
- 2026-12-23T19:53Z checked: Exercise invoking a different row in a single turn. Deliver only that item once. Cover an obsolete request after navigation, replacement at the same name, explicit deselection, rapid changes and unmount.
- 2026-12-23T19:53Z checked: Keep single-file, folder and explicit multi-document actions distinct. Preserve exact names and T921 ordering. Avoid a second launch when a response is delayed.
- 2026-12-23T19:53Z Sent the isolated patch to Apps for review. Integration needs the T644 sample to implement the current window getter and keep listing identity across selection renders. Keep the actual Table and installed accessibility checks for the approved design. The registered T644 preview is untouched.
- 2026-12-23T19:53Z blocked: Awaiting Apps review of the isolated controller patch and integration with T644. Installed and accessibility checks follow design approval.
- 2026-12-23T19:54Z unblocked: Reviewed the three-file trial. Preserve it on an isolated work branch and check how the existing design can provide a stable listing and a current selection. No change to the owner’s preview.
