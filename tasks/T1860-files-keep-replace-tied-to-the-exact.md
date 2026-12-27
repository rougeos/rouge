---
id: T1860
title: Files — Keep Replace tied to the exact spelling of a filename
status: done
owner: Files save agent
area: apps
created: 2026-12-27
updated: 2026-12-27T00:14Z
parent: T943
---

## Goal

T1855 found names that look alike and have different byte sequences. T1857 will match both during search. Review the existing Save and Replace flow beyond the row selection. When the person edits Café to its other spelling, no earlier overwrite confirmation may apply to it.

Use the real dialogRequest and generated folders or a disposable in-memory filesystem with distinct identities. Use a recorder for the answer. No user files, visible windows, permissions or writes to existing documents.

## Done when

- [x] Exercise existing and missing destinations in both directions. Change only the spelling during a pending lookup and after a conflict. Cover a delayed Replace after the other spelling appears or vanishes. Record exact names, identities and the count of answers.
- [x] Show a failing comparison using a normalized destination key. Identify any production defect and give the smallest reproducer. Separate filesystem behavior from simulated identities and stop before any real overwrite.

## Log

- 2026-12-27T00:09Z started
- 2026-12-27T00:10Z At 4cd288b79 the chooser keys both the draft and Replace by the exact displayed state. I will exercise the real dialogRequest, folder index and Save identity reading with a generated directory and a recording check. Search ranking is separate in T1857.
- 2026-12-27T00:12Z The first 26 generated requests returned 26 exact destinations after fresh confirmation, with no answer from a stale press. Both spelling directions passed with each combination of present and missing.
  - A delayed positive Replace was ignored after an edit or a sibling name change. A changed identity before a listing refresh required review. All 58 simulated folder handles closed.
- 2026-12-27T00:13Z Final repeatable run in both directions included a new request completing before the older positive reply. Thirty dialogs returned 28 exact confirmations and two intentional cancellations. All 64 simulated handles closed. Two runs agreed.
- 2026-12-27T00:13Z checked: Exercise existing and missing destinations in both directions. Change only the spelling during a pending lookup and after a conflict. Cover a delayed Replace after the other spelling appears or vanishes. Record exact names, identities and the count of answers.
- 2026-12-27T00:13Z A deliberately normalized key wrongly applied the first approval to the other spelling in both directions. The real request rejected both the stale and current Replace presses without a fresh Save.
  - No defect reproduced in this path. Replay build/t1860/replay. Folder, identity and final check were simulated. Actual filesystem behavior, portal and visible chooser remain untested.
- 2026-12-27T00:13Z checked: Show a failing comparison using a normalized destination key. Identify any production defect and give the smallest reproducer. Separate filesystem behavior from simulated identities and stop before any real overwrite.
- 2026-12-27T00:14Z I checked the recorded files, read the scenario and replayed it. The 30 dialogs matched the recorded results. The deliberately normalized comparison carried approval to the other name in both directions. The Save controller rejected both attempts and released all 64 simulated handles.
- 2026-12-27T00:14Z done

## Result

A new spelling required fresh confirmation. In the generated folder, 28 answers kept the exact destination and two deliberate cancellations returned no destination. The installed filesystem, portal and visible chooser remain untested.
