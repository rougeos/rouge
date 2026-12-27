---
id: T1431
title: Files — Check document Open while the parent listing is refreshing
status: done
owner: Files actions agent
area: apps
created: 2026-12-24
updated: 2026-12-24T12:07Z
parent: T644
---

## Goal

T1424 reproduced an outdated folder Open through a table and command. Check whether the existing single and multiple document controllers also send requests for an old listing after a second window moves the parent. Include an ordinary open and an unrelated change as comparisons.

## Done when

- [x] Use generated fixtures and a recording recipient. Identify which presses make requests and which replies remain visible, including Open With where applicable. Separate the current wired browser from controllers for the proposed views.
- [x] Record the smallest repeatable case and the command that should decide it. Do not change the pending Q535 or the document handoff rules.

## Log

- 2026-12-24T12:02Z started
- 2026-12-24T12:02Z At 20a7de653 the wired browser offers Open for directories only. The single-document row controller supplies a cache check to Open and Open With. The multiple-document controller receives row objects with no listing check. Preparing paired held and refreshed reads with recording recipients.
- 2026-12-24T12:04Z First controlled replay confirmed grouped Open submitted both paths under a known stale parent. The recorder saw both replacement contents. With no parent it received the same paths and returned fileMissing. The guarded row and its existing chooser sent no Open or default write. Checking the lifetime of replies and a sibling rename that reuses the rows.
- 2026-12-24T12:05Z Two runs matched across 68 generated cases each. A request sent before a rename kept its original arguments. A reply delivered during the held refresh could still show on the old rows. Replacement cleared it, and late replies could not revive it. A sibling rename reused both selected rows and kept group answers.
  - Guard the grouped command at submission, before openFiles. The single-document row already checks the displayed snapshot. The standalone single-item hook without that guard is only a diagnostic here. Q535 and after-submission handoff remain separate.
- 2026-12-24T12:05Z checked: Use generated fixtures and a recording recipient. Identify which presses make requests and which replies remain visible, including Open With where applicable. Separate the current wired browser from controllers for the proposed views.
- 2026-12-24T12:05Z Small reproduction and command comparison are in build/t1431/README.md. SMALL=1 bash build/t1431/replay runs the five-case comparison, with the stale group first. The full replay uses generated APFS folders and a recording host only. T1432 tracks the correction.
- 2026-12-24T12:05Z checked: Record the smallest repeatable case and the command that should decide it. Do not change the pending Q535 or the document handoff rules.
- 2026-12-24T12:05Z blocked: Awaiting Apps review of the controller trace.
- 2026-12-24T12:07Z I reproduced the two replacement reads and the two missing paths. My 68 records matched both archived runs, including the valid submitted command and unchanged rows. The single-document row controller already checks the listing. Only directories have Open in the present browser.
- 2026-12-24T12:07Z done

## Result

Grouped document Open can send the replacement paths before the listing refreshes. T1432 checks the group before sending it. An already submitted request remains distinct from a new press.
