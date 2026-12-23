---
id: T1001
title: Table — Offer Open only on eligible rows and respect an active edit
status: in-progress
owner: t642-table-pictures
area: kit
created: 2026-12-23
updated: 2026-12-23T21:45Z
blocked: Finished and reported; the branch is in the joint tree (kit/joint-e0, 0658efee2). Waits for that tree to land on main, which is the coordinator's.
parent: T947
---

## Goal

T997 found that Table offers Open to every enabled row if onOpen is set. In Browse Home a document can be selected but only folders can be opened. During inline rename a press checks isEditing, while the accessible Open calls selection and onOpen without that guard.

Check the shared control and give Files a supported way to expose Open only where it works. Keep ordinary selection separate. A folder, a selectable document with no action and a draft rename are sufficient to reproduce.

## Done when

- [x] Exercise an accessible Open during an edit and on a selectable row without an action. Keep the draft and selection intact when the action is unavailable.
- [x] Provide a shared supported pattern for rows with different actions. Confirm eligible folders still open once and let Apps know how T634, T644 and T943 should use it.

## Log

- 2026-12-23T19:46Z started
- 2026-12-23T19:46Z assigned: t642-table-pictures
- 2026-12-23T19:46Z Both faults are seen in the code. A press checks for a running edit, the action Open does not; and Open and a double press go to every enabled row.
  - What is built, agreed with both coordinators: isOpenable, a function of the row, beside isDisabled. A row that says no offers no Open, and a double press only selects it. While a cell is edited, Open does nothing.
- 2026-12-23T19:49Z Written on kit/t1001-openable: isOpenable beside isDisabled. A row that does not open is selected as before, a double press only selects it, and it is not offered Open. While a cell is edited, Open does nothing.
  - A row's action may now depend on a field, in any template list, so the answer may change under the same key.
  - A hosted job builds it and runs table-open, table-edit, table-empty, table-in-view and lists, then table-open again with four faults put in one at a time (gh-51423248997).
- 2026-12-23T20:05Z Built and checked on kit/t1001-openable, head 4212d598d0 (job gh-51423248997, hosted, arm64): 221 checks pass, 0 fail, 0 unjudged, in the parts table-open, table-edit, table-empty, table-in-view and lists; the core's template tests pass.
  - Both items are in the checks:
  - an accessible Open during an edit: the draft, the field and the selection stay, and Open works once after the edit
  - a selectable row without Open is selected as before, and a double press there only selects
  - a row whose answer changes under the same key gains and loses Open
  - Four faults put in on purpose are each caught by two checks: no look at the edit, every row offered Open, a double press that opens any row, a changed answer not sent.
  - Apps was told how T634, T644 and T943 use it: isOpenable beside onOpen.
  - Not checked: x86_64, macOS, a real screen reader.
- 2026-12-23T20:05Z checked: Exercise an accessible Open during an edit and on a selectable row without an action. Keep the draft and selection intact when the action is unavailable.
- 2026-12-23T20:05Z checked: Provide a shared supported pattern for rows with different actions. Confirm eligible folders still open once and let Apps know how T634, T644 and T943 should use it.
- 2026-12-23T21:45Z blocked: Finished and reported; the branch is in the joint tree (kit/joint-e0, 0658efee2). Waits for that tree to land on main, which is the coordinator's.
