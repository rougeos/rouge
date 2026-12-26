---
id: T1408
title: Apps — Review existing screens against the incoming Kit window and text changes
status: in-progress
owner: apps-coordinator
area: apps
created: 2026-12-24
updated: 2026-12-26T13:39Z
blocked: The assigned review session could not proceed. T1367 still covers Files and Preview. Coverage of all other designs remains open.
parent: T118
---

## Goal

T1350 covered the five app folders and the existing preview registrations. Check the same work against the next changes to Kit. T426 changes which window owns restored size and placement. T1363 changes how a short right-to-left name stands beside an icon.

Read the actual source on the working branches. Use the results already available in T1367 and T1371. Leave open design rounds and their pictures alone.

## Done when

- [ ] Review the existing apps and registered previews. Identify which windows need stable IDs or temporary placement and whether the name adjustment makes a local alignment workaround unnecessary. Record concrete file and line references.
- [ ] Separate required migrations from follow-ups for a design approval. Leave current previews unchanged. If no adjustment is needed, report what was checked and the limit of a source review.

## Log

- 2026-12-24T10:56Z The assigned session ended during automatic review before the source comparison started. No preview changed.
- 2026-12-24T10:56Z blocked: The assigned review session could not proceed. T1367 still covers Files and Preview. Coverage of all other designs remains open.
- 2026-12-26T13:39Z started: Reviewing existing window declarations and text alignment on main and in the registered designs against Kit T426 and T1363. I’ll also check when the apps read the clipboard under D247. This is a source review.
