---
id: T3017
title: Files: after Undo, select what came back and keep the list's place
status: in-progress
owner: apps-coordinator
area: apps
created: 2027-01-01
updated: 2027-01-01T09:34Z
parent: T2885
---

## Goal

Seen on image 38. After items are moved to the Trash and brought back with Undo, nothing is selected, and a long list that was scrolled does not return to where it was. The person has to look for what came back.

Undo pressed while items are still moving does nothing and says nothing.

Select what Undo brought back where the folder is still shown, and bring it into view. Check D517 first: only confirmed items are selected. Base it on the branch that holds the Trash view, since both change the same place.

## Done when

- [x] After Undo the restored items are selected and in view, in List, Large Icons and Columns
- [x] Nothing is selected that was not confirmed, and another folder that is shown is left alone
- [x] Undo during a move is refused in a way that can be seen, or waits

## Log

- 2027-01-01T09:22Z started
- 2027-01-01T09:22Z Cause of the lost selection: Undo only puts the files back; nothing selects them, and the list only scrolls to a row when exactly one is selected. Undo during a move: by the code the command is already off (drawn disabled, shortcut ignored); writing tests.
- 2027-01-01T09:25Z Pushed caddf83563 on kit/t3017-undo. Undo now selects the confirmed items (same item, same place) and scrolls to the first; leaves another folder or a newer selection alone. 15 new tests failed first, then the whole Files suite passed on the Mac (968 passed, 105 skipped, native ones). Hosted runs on both processors started.
- 2027-01-01T09:32Z Head caddf83563. Hosted runs passed on both processors: gh-53119038628 (arm64) and gh-53119044324 (x86_64), 1073 of 1074 tests with 1 skipped, and Files' window check with no failure, including a new scene with 300 files in List, Large Icons and Columns. Undo during a move was already off (drawn disabled); now held by a test, no new words. Trash view Put Back left as it is. Needs the coordinator's review and landing.
- 2027-01-01T09:32Z checked: After Undo the restored items are selected and in view, in List, Large Icons and Columns
- 2027-01-01T09:32Z checked: Nothing is selected that was not confirmed, and another folder that is shown is left alone
- 2027-01-01T09:32Z checked: Undo during a move is refused in a way that can be seen, or waits
- 2027-01-01T09:33Z checked: After Undo the restored items are selected and in view, in List, Large Icons and Columns
- 2027-01-01T09:33Z checked: Nothing is selected that was not confirmed, and another folder that is shown is left alone
- 2027-01-01T09:33Z checked: Undo during a move is refused in a way that can be seen, or waits
- 2027-01-01T09:33Z Read and accepted by the coordinator: kit/t3017-undo at caddf83563, green on both processors (53119038628, 53119044324).
  - Undo selects what came back and scrolls to it. A newer selection or another folder is left alone.
  - Undo during a move was already drawn as off in the menu. Nothing changed there; a test holds it now.
  - It is built on the Trash view and opening documents, and lands after them. If those still wait for the owner when desktop 91 closes, it is carried over without them.
  - Open: a test with a search active, and a look on an installed image.
- 2027-01-01T09:34Z Added tests for a search active during Undo, and for one arriving while Undo runs (at the controller: the toolbar ignores typing while Undo runs). Each fails with the search condition removed. No fault found and nothing under src changed. Types and the Files suite pass (972 passed, 105 skipped). Head 093fd50996.
- 2027-01-01T09:34Z The two tests for a search during Undo are in, at 093fd50996. Only tests changed since the hosted runs. Ready to land after the Trash view and opening documents.
