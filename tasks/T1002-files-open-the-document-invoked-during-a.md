---
id: T1002
title: Files — Open the document invoked during a selection change
status: done
owner: t1002-files-invoke
area: apps
created: 2026-12-23
updated: 2026-12-24T03:02Z
parent: T644
---

## Goal

Table can select a row and invoke Open in the same turn. The Open With prototype can ignore that first request when the previous render selected another document. Preserve the exact invoked row until the current selection and controller agree.

Use existing Files controllers in an isolated nonvisual trial. Do not open actual documents or change the registered design. Kit T1001 is responsible for eligibility and the edit guard.

## Done when

- [x] Exercise invoking a different row in a single turn. Deliver only that item once. Cover an obsolete request after navigation, replacement at the same name, explicit deselection, rapid changes and unmount.
- [x] Keep single-file, folder and explicit multi-document actions distinct. Preserve exact names and T921 ordering. Avoid a second launch when a response is delayed.
- [x] Review the integration against T644 before landing and retain the installed and accessibility checks for the approved design.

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
- 2026-12-23T19:54Z Preparing a signed local copy with only the three reviewed files. The staged diff using the same seven-character object ids matches the reviewed patch byte for byte. The T644 design integration stays in separate scratch.
- 2026-12-23T19:55Z Signed local 90c955b30 on kit/t1002-files-invoke from b7b300fd6. Its three-file diff matches the reviewed patch. No push.
  - For the isolated T644 integration, keep current navigation and the six sample chooser cases. Kit’s TargetApp describes the offered apps. The draft isOpenable control remains on T1001.
- 2026-12-23T19:56Z The separate seven-file T644 design patch passed the Files typecheck on 90c955b30. The fake window now publishes its exact selection synchronously and keeps folder snapshots stable. Table forwards the invoked keys directly. The keyboard command still reads the rendered selection.
  - T860 is present in the shared Dialog. T1001 still supplies row eligibility and the edit guard separately. No design rendering, behavior checks, actual handoff or owner preview change. The signed branch is clean.
- 2026-12-23T19:56Z blocked: Awaiting coordinator review of the T644 design patch and Kit T1001 for Table eligibility. Installed and accessibility checks follow the approved design.
- 2026-12-23T19:57Z Reviewed the handoff from the T644 sample. Keep the sample listing stable and read the current selection for the invoked keys. Preserve the existing navigation commands in T967 and the multi-document operation in T921.
  - The signed change 90c955b30 remains separate from the registered preview. Kit T1001 will supply the row eligibility and edit checks.
- 2026-12-23T19:58Z blocked: The design handoff is reviewed. Waiting for Kit T1001 and the T644 design review before connecting the row action. Installed and accessibility checks remain open.
- 2026-12-23T21:17Z The default choice in T1050 needs the explicit service at the root. T1054 combines the controllers in isolation. Keep the check against the new row on its first render, even while an old launch or write is pending.
- 2026-12-23T21:26Z T1054 now includes this change on top of T1050 in ce0a8a43c. Use that version when connecting the chooser. Four cases used to lose an invocation after changing rows while an earlier request was pending. All four now pass.
- 2026-12-23T23:02Z T1001 landed. Checking the row controller against the public Table contract in T1054. The design handoff, live invocation and assistive technology checks remain separate.
- 2026-12-23T23:02Z Reviewed the T1001 contract and T644 integration. When the design is approved, use the invoked keys with the current view, keep the table eligibility predicate and keep the keyboard command on the rendered selection. The existing browser still only opens folders.
  - The T1054 controller passed against the published interface on 1d6eea856. Kit has the nonvisual change for joint verification. Retain the real Table, installed and assistive technology checks for T644.
- 2026-12-23T23:02Z blocked: Waiting for T1054 joint verification. The visible action and installed checks remain with T644.
- 2026-12-24T02:26Z T1054 is on main at cc7ecc8ab. Its x86_64 verification is still pending in 51486420154.
- 2026-12-24T02:26Z blocked: Awaiting the x86_64 result for T1054. T644 retains the visible action and installed checks.
- 2026-12-24T03:02Z Run 51486420154 on 584242e90 passed on both Linux targets. Kit reported 492 Files tests passed and one skipped per target, with no failures.
  - The apps and kit directories match the merge at b6fe0bf4e. Kit agreed to wait for both results before the next merge.
- 2026-12-24T03:02Z checked: Review the integration against T644 before landing and retain the installed and accessibility checks for the approved design.
- 2026-12-24T03:02Z done

## Result

Reviewed how the invoked row reaches Open before T1054 landed at cc7ecc8ab. The controller preserves the intended document when the selection changes. T644 retains real input, the installed check and assistive technology.

Both Linux suites passed. Kit landed the change before the x86_64 result.
