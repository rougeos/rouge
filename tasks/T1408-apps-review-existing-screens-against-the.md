---
id: T1408
title: Apps — Review existing screens against the incoming Kit window and text changes
status: done
owner: apps-coordinator
area: apps
created: 2026-12-24
updated: 2026-12-26T13:49Z
parent: T118
---

## Goal

T1350 covered the five app folders and the existing preview registrations. Check the same work against the next changes to Kit. T426 changes which window owns restored size and placement. T1363 changes how a short right-to-left name stands beside an icon.

Read the actual source on the working branches. Use the results already available in T1367 and T1371. Leave open design rounds and their pictures alone.

## Done when

- [x] Review the existing apps and registered previews. Identify which windows need stable IDs or temporary placement and whether the name adjustment makes a local alignment workaround unnecessary. Record concrete file and line references.
- [x] Separate required migrations from follow-ups for a design approval. Leave current previews unchanged. If no adjustment is needed, report what was checked and the limit of a source review.

## Log

- 2026-12-24T10:56Z The assigned session ended during automatic review before the source comparison started. No preview changed.
- 2026-12-24T10:56Z blocked: The assigned review session could not proceed. T1367 still covers Files and Preview. Coverage of all other designs remains open.
- 2026-12-26T13:39Z started: Reviewing existing window declarations and text alignment on main and in the registered designs against Kit T426 and T1363. I’ll also check when the apps read the clipboard under D247. This is a source review.
- 2026-12-26T13:45Z Read the five apps at 2d9ac087d and the source of 57 entries across all 18 registered designs. The inventory counts 65 files on main and 437 across the designs, with 223 distinct file contents overall. The snapshots, per-file checksums and reading are in the local review folder.
  - Files startFiles.tsx lines 85 and 192–195 supply an ID on first render. windowState.ts lines 450–452 delete it on close. T1490 must preserve the last placement. Preview preview.tsx lines 307–311 already opt out for content sizing, as confirmed by T1367. No other app on main creates an explicit Window.
- 2026-12-26T13:45Z T524, T658, T771 and T1133 retain the old startFiles.tsx line 121. T659 and T866 use line 150 and T875 line 144. These use only a React key. Take the designs onto the current launcher and leave these obsolete roots behind. In T797 transferWindow.tsx line 68 and T659 savePreview/files.tsx line 186 the frames are examples. Future separate transfer, chooser or Quick Look windows need isRestorable set to false. A single ordinary app window can use Kit’s default.
  - Files filesTable.tsx line 79 and T506 taskManager.tsx line 229 use Table. Store appTile.tsx lines 87–95 and T802 storageCollection.tsx lines 60–65 have ordinary labels. T1363 handles the single-line direction. T659 dialogs.canvas.tsx line 78 is a mixed-script example. No direction workaround or direct clipboard reads found. T1371 covers the Task Manager total, with an installed trial still separate.
- 2026-12-26T13:45Z checked: Review the existing apps and registered previews. Identify which windows need stable IDs or temporary placement and whether the name adjustment makes a local alignment workaround unnecessary. Record concrete file and line references.
- 2026-12-26T13:45Z checked: Separate required migrations from follow-ups for a design approval. Leave current previews unchanged. If no adjustment is needed, report what was checked and the limit of a source review.
- 2026-12-26T13:49Z done

## Result

Reviewed five current apps and 18 registered designs at 2d9ac087d, then rechecked the T771 change. T1490 covers the missing last-window placement. Keep the current launcher when adopting the seven older Files samples. Standalone temporary windows must opt out of restoration. No app adjustment to Kit’s direction handling was needed. This review covered source only.
