---
id: T1343
title: Files — Carry a browser selection into Copy To and Move To
status: done
owner: Files session agent
area: apps
created: 2026-12-24
updated: 2026-12-24T10:26Z
parent: T797
---

## Goal

T1173 checks the folder chosen for a transfer. The caller still needs to supply the selected rows, cancel a choice that has gone stale and surrender the work to the queue once it accepts the group.

Connect these in a browser controller. Keep the current window, controls, keyboard commands and desktop dialog protocol unchanged. Use generated data only.

## Done when

- [x] Confirm an ordered visible selection once with the existing local chooser. Try two rapid presses, an old handler, a changed selection, folder or listing, a cancel and an explicit close before admission. Do not dispatch a partial group.
- [x] After admission check that closing a browser or changing its selection leaves the jobs and speeds with the shared queue. Keep other windows independent. Verify types, structure and targeted tests on both Linux targets.

## Log

- 2026-12-24T08:42Z started
- 2026-12-24T08:44Z FolderCache already checks the caller signal, both listings and directory stamps immediately before group admission. The queue gives each admitted job its own signal. I will bind only the pending choice to its browser and test each side of that boundary.
- 2026-12-24T08:48Z Mounted two SQLite-backed browser controllers with T1173’s real chooser. Three focused macOS checks passed. Rapid actions produced one choice, changing a selection and changing back retired it before render, and close during destination preparation submitted nothing. With controlled source evidence and producer, the queue kept the two rates after close. Linux admission coverage still to add.
- 2026-12-24T08:53Z Five focused Mac checks now pass, including cancel, explicit close and loss of a selected source while the destination read is held. I rehearsed four further admission checks with ordinary generated filenames, Mac directory handles and controlled Kit replies. The first rehearsal caught inconsistent directory identities in the fixture. Comparing against the open handles fixed the fixture, after which all four checks passed. Linux byte names and native directory handling remain for the joint run.
- 2026-12-24T08:54Z checked: Confirm an ordered visible selection once with the existing local chooser. Try two rapid presses, an old handler, a changed selection, folder or listing, a cancel and an explicit close before admission. Do not dispatch a partial group.
- 2026-12-24T08:54Z Ready for review on kit/t1343-files-transfer-selection, base ab898fbd2. The complete unstaged patch is build/t1343/review.patch, SHA-256 1a06d250fc812234c1c8b37630f1c532d642a902028c3a7ad419f6268ae233ae.
  - Run bash build/t1343/replay for Typescript, structure and six focused suites. 188 passed, 52 skipped on the Mac. Two jobs continued at 10 and 20 bytes per second after selection change and close.
  - The separate Mac rehearsal with controlled Kit replies and text filenames passed all four cases. Linux raw names and native path handling remain unchecked on both architectures. No UI, protocol, commit or push.
- 2026-12-24T08:54Z blocked: Pending Apps review and joint verification on both Linux architectures.
- 2026-12-24T08:57Z I replayed the exact patch on ab898fbd2. All 188 applicable tests, controller structure and types passed. The four additional rehearsals also passed with generated ordinary names. Real byte names need the Linux runs.
  - Signed c1cc6dbac and sent to Kit after T1339. A request uses the current selection in visible order. A queued transfer keeps its own lifetime and rates.
- 2026-12-24T08:57Z blocked: Waiting for the two Linux runs and Kit landing. T797 controls and the native window trial are separate.
- 2026-12-24T09:03Z Shared Linux arm64 check on d7ea8942f passed all 396 tests, Files type checks and structure checks across 43 sources. The four group cases used the byte name and its literal spelling on disk. The final move replies came from a controlled host.
- 2026-12-24T10:26Z unblocked
- 2026-12-24T10:26Z Verified afc070f36 on main at 076c9059f. The Apps tree matches de37be97c. The x86_64 checks finished after landing. T1354 records the jobs and Files window checks on both Linux targets.
- 2026-12-24T10:26Z checked: After admission check that closing a browser or changing its selection leaves the jobs and speeds with the shared queue. Keep other windows independent. Verify types, structure and targeted tests on both Linux targets.
- 2026-12-24T10:26Z done

## Result

A browser can start Copy To and Move To with its current selection. Once accepted the queue owns the transfers, including their speeds. T1381 handles an interrupted choice in the same folder. Landed in afc070f36.
