---
id: T1266
title: Files — Keep the original Open press while a table row is selected
status: in-progress
owner: Files actions agent
area: apps
created: 2026-12-24
updated: 2026-12-24T05:58Z
parent: T644
---

## Goal

T1195 showed that the table can take another input before selection reaches layout. Use Kit T1198 to retain the press that requested the document. Recheck the selection and listing before sending. Old chooser actions must also see a selection change that has not rendered yet.

Keep the existing browser and design previews unchanged. Use generated rows and a recording host. No viewer, saved default or native input.

## Done when

- [ ] Hold the render across a second input and observe the original press at the Kit request with the exact file. Drop invalidated requests. Confirm that immediate actions and a new viewer choice use their own press. No activation for folders.
- [ ] Try changes of listing, selection before render, duplicate actions, cancellation and disposal. Check Files types and related tests. Record which routes still await wiring and which checks belong to Kit.

## Log

- 2026-12-24T05:56Z started
- 2026-12-24T05:57Z The new Kit Press can be captured in invoke and passed to Open after commit. The immediate call and subsequent choice should use their own input. Pausing for a narrow T1265 review correction before the recording checks.
- 2026-12-24T05:58Z Resumed after T1265. The T1198 host accepts an opaque Press on OpenRequest. The row already checks the pending window state and snapshot in layout, but an older viewer action can bypass those checks before layout. I’ll verify both paths with recording calls.
