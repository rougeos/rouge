---
id: T3017
title: Files: after Undo, select what came back and keep the list's place
status: done
owner: apps-coordinator
area: apps
created: 2027-01-01
updated: 2027-01-01T16:33Z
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
- 2027-01-01T11:26Z To get it into desktop 91, the change is being brought onto main by itself, without the Trash view and without opening documents, which wait for the owner.
- 2027-01-01T11:28Z Brought onto main by itself, without the Trash view or opening documents: 3320fd1b64 on kit/t3017-on-main. Types and the Files suite pass (889, 104 skipped); the new view tests fail without the change. A trial merge with kit/t3033-quit is clean, types and suite passing on the result. Hosted runs on both processors started: gh-53131975563, gh-53131980985.
- 2027-01-01T11:33Z Read and accepted by the coordinator, on main’s base: kit/t3017-on-main, 3320fd1b64. Handed to Kit for desktop 91.
  - Green on both processors with a real window: 53131975563 and 53131980985.
  - It merges cleanly with the windows that come back after Quit (T3033), and the joined tree passes Files’ tests.
  - Left: an installed image.
- 2027-01-01T11:59Z In desktop 91, which Kit closed at 48317fb163. Its full check is running. It comes to people with image 41.
- 2027-01-01T13:10Z On main with desktop 91 (761176395b), green on both processors. It comes to people with image 41, where it is looked at.
- 2027-01-01T15:33Z Seen on image 41, x86_64 hosted (run 53157703254): from a folder of 90 files scrolled down, after Delete and Control-Z the three files are selected and the list is where it was, in list, icons and columns. Undo from the top of the list brings them into view. Not seen on arm64.
- 2027-01-01T16:33Z done

## Result

After Undo of a move to the Trash the items that came back are selected and in view, in List, Large Icons and Columns. Seen on an installed image 41 on x86_64, in a folder long enough to scroll.
