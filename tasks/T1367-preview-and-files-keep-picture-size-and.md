---
id: T1367
title: Preview and Files — Keep picture size and window placement with Kit step two
status: done
owner: Files session agent
area: apps
created: 2026-12-24
updated: 2026-12-26T13:25Z
parent: T1322
---

## Goal

Review all app window roots with Kit T426 at 5d01dc6e1. Preview should open at the picture’s own size under D522. A new document must never inherit the previous one’s saved window.

Keep the named Files browser restorable from the first frame as in T1322. Check transient roots and make no changes to the design.

## Done when

- [x] Use the existing Preview screen and the Kit API to opt out of saved window placement for a new picture. Check Files with the new Kit launch behavior, identify transient roots and report any remaining changes.
- [x] Verify the placement policy and initial size at the actual Window boundary. Check both Linux targets and the landing with Kit. Keep a full native restart and pending owner design work separate.

## Log

- 2026-12-24T09:32Z started
- 2026-12-24T09:33Z Reviewed the step-two placement rules and the five app packages at be8139882. Only Files and Preview declare Window roots. Files supplies a saved or reserved browser ID at first render. Preview has an unnamed window and supplies the picture dimensions, so a saved desktop size could override them.
- 2026-12-24T09:34Z A recording host saw the default placement policy on every frame of three independent Preview opens. It received a proportional content size of 864 by 540 points at both display scales and 180 by 120 for a second picture. Changed only the existing Preview Window to opt out from its first frame.
- 2026-12-24T09:36Z A recording JS host saw restoration disabled on all nine Preview frames after the change. Content dimensions matched the original. Preview types and component structure passed.
  - Files from be8139882 with Kit 5d01dc6e1 passed 20 mounted cases and two controlled restore filters. All 18 cases with a final browser ID matched the first frame. No chooser, transfer or Quick Look Window is mounted in these app sources.
- 2026-12-24T09:36Z checked: Use the existing Preview screen and the Kit API to opt out of saved window placement for a new picture. Check Files with the new Kit launch behavior, identify transient roots and report any remaining changes.
- 2026-12-24T09:36Z The Preview patch and both offline replays are ready for review. A future stand-alone chooser, transfer or Quick Look window must opt out on creation. Kit excludes windows with a parent automatically. Its two transfer examples in app-structure.md omit the flag.
  - The JS host capture verifies the request. Both Linux targets, desktop restart, native display bounds and the owner design round are separate.
- 2026-12-24T09:36Z blocked: Awaiting Apps review and the joint Kit check on both Linux targets.
- 2026-12-24T09:37Z Reviewed and signed 3e9307e71 on the T426 change 5d01dc6e1. Confirmed the previous and current requests separately. All nine frames now opt out, including the first frame before dimensions arrive. All 18 final Files IDs matched from creation.
  - Linux arm64 passed Preview types, structure and 26 applicable tests. The unsupported decoder test skips on Linux. Asked Kit to correct both examples for transfer windows.
- 2026-12-24T09:37Z blocked: Kit will include the change after T426 in the next joint build. Awaiting both Linux results and the main comparison.
- 2026-12-24T11:32Z Matched the reviewed changes to 9ea8553ea in T1373. The Apps code was unchanged through 1bd7fb761. Both targets passed 808 app tests and the same 65 Files window checks in run 51562471688.
- 2026-12-24T11:32Z blocked: Both Linux checks passed. Waiting for the Kit landing in T1373 and comparison with main.
- 2026-12-26T13:25Z Compared the actual Preview Window request at 604d05e9f to 3e9307e71 and the tested tree at e9c5898f6. They match, including initialContentSize and isRestorable set to false. Kit 39e005800 is present. Run 51946648963 passed both targets with 26 Preview tests and one absent-decoder skip each. Files passed the 65 window cases on both.
- 2026-12-26T13:25Z checked: Verify the placement policy and initial size at the actual Window boundary. Check both Linux targets and the landing with Kit. Keep a full native restart and pending owner design work separate.
- 2026-12-26T13:25Z done

## Result

Preview opens a new picture at its own size on main in 604d05e9f. This verifies the window request. A full desktop restart and the zoom design are separate.
