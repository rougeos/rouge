---
id: T965
title: Files — Follow installed apps and try a launch by ID
status: done
owner: Apps inventory agent
area: apps
created: 2026-12-23
updated: 2026-12-23T18:31Z
parent: T771
---

## Goal

Check what the Apps location in Files can do with the shared desktop list and the installed inventory. In an isolated trial, use the Kit readers and a controlled recipient for a launch. No opening programs or reading real installations.

Keep the T771 layout, T778 data access and T770 uninstall choices separate. Use T836 for the existing removal rules. A name or a directory alone must never authorize a removal.

## Done when

- [x] Exercise the proposed T869 list with aliases, a hidden entry, two identical labels, a system copy, an app with no data and a change while selected. Distinguish an empty result from unavailable information.
- [x] Try T773 activation, start, refusal, cancellation and no answer. Do not repeat a request whose result is unknown. Compare T817 inventory and T836 removal evidence across a reinstall and a changed selection.
- [x] Record the limits, tell Kit about missing pieces and return the findings to T771. Keep the installed launch and the visual design in their own reviews.

## Log

- 2026-12-23T18:27Z started
- 2026-12-23T18:27Z Found joint Kit tree 2c4d3a4c0 with the T869 names and icons reader and the T773 launch path. Its launch request and result code matches a7b913bea. The List reader matches main and still omits installation evidence. Testing the two sources independently.
- 2026-12-23T18:29Z The Kit watch received unknown, noService, empty, image only and the fuller list. The fixture had six name keys, five canonical IDs and four visible rows. Selection followed a rename and icon stamp change, cleared on disappearance and stayed clear after return.
  - Seven immediate startApp answers passed. A pre-aborted request sent nothing. A post-dispatch abort with a late success produced noAnswer once. There were eight calls to the fake host and no repeat.
- 2026-12-23T18:29Z checked: Exercise the proposed T869 list with aliases, a hidden entry, two identical labels, a system copy, an app with no data and a change while selected. Distinguish an empty result from unavailable information.
- 2026-12-23T18:29Z List preserved empty, lost reply and unavailable as separate outcomes. Changing a synthetic installation field alone produced identical List results. Files offered no removal with the current fields. With generated T818 evidence, a selection change and a replacement closed the prompt. The fake recipient refused a reinstall and a lost reply stayed blocked until a fresh read.
  - The helper emits image entries before opening other folders. Subtracting those names from two generated data IDs falsely classified both as retained until the next value. Only explicit service evidence can establish retained data. The coordinator will relay the findings to Kit.
- 2026-12-23T18:29Z checked: Try T773 activation, start, refusal, cancellation and no answer. Do not repeat a request whose result is unknown. Compare T817 inventory and T836 removal evidence across a reinstall and a changed selection.
- 2026-12-23T18:30Z blocked: Awaiting Apps coordinator review and Kit handoff for T771. Real launch and design review remain separate.
- 2026-12-23T18:31Z Reviewed the two runs against the actual helper and its image-first check. A quiet second source may never publish. Both installed apps looked removed if absence alone counted. Findings shared with Kit and OS for T770 and T807 and recorded in T771. The launch and list APIs just reached main in ccb7327f2.
- 2026-12-23T18:31Z checked: Record the limits, tell Kit about missing pieces and return the findings to T771. Keep the installed launch and the visual design in their own reviews.
- 2026-12-23T18:31Z done

## Result

The trial distinguished aliases, identical labels and missing information. It issued eight controlled launch calls without repeating an uncertain request. The desktop list can support launching, while the current service lacks the installation evidence for removal.

No real app started. The T771 design and installed check remain open.
