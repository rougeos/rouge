---
id: T763
title: Lists: the first arrow key ignores a selection the app has set
status: done
owner: t317-spell
area: kit
created: 2026-12-23
updated: 2026-12-23T15:00Z
---

## Goal

When an app sets a list's selection, the first Down jumps to the first row and the first Up to the last, instead of the row beside the selected one.

Found while searching for T697, by running the selection's code; not yet seen in a running app. By reading, it concerns the Tasks app's lists, and Files' table when it opens with a row already selected.

The list's cursor should start on the selected row. That also gives such a list our own mark on keyboard focus, in place of the default ring.

## Done when

- [x] Seen in a running app before the change: selection set by the app, one Down, the wrong row
- [x] Down and Up go to the neighbor of the selected row in List, TemplateList, Table and Sidebar; with several rows selected, from the last one touched; a selection the app changes later moves the cursor too
- [ ] A check that fails without it, a run read, changes.md, landed

## Log

- 2026-12-23T11:23Z started
- 2026-12-23T11:27Z Branch kit/t763-list-cursor from main, commit c4d38df94 pushed, no run.
  - Cause: when the app gives the selection, List and Table share a hook whose cursor starts empty, and never follows a change the app makes.
  - Sidebar and the Tasks app's own task list already go on from the selected row. A TemplateList keeps no selection of its own, so nothing changes there.
  - Now the cursor starts on the last row the app names. When the app selects something else, the cursor stays if its row is still selected, else goes to the last row named.
  - An app may give a selection back late (from a database): what the list itself told the app does not move the cursor, so a held arrow loses no step.
  - Plain Node: 8 of 8, three of them new. The running-app check (List, Table, Sidebar, two rows selected, a late app, the ring) is written and has not run.
  - Remote job 20261223-112655-282b submitted: the check with the fix and with main's code, the list parts, tsc, and pictures of both compared.
- 2026-12-23T11:37Z Remote job 20261223-112655-282b, at c4d38df94: the bug seen in a running app, and the fix holds.
  - On main's code 9 of the 11 checks fail. With the fourth row selected by the app, the first Down selects the first row in List and Table; after the app selects another, Up starts from the old place; the blue ring goes around the list (2,464 pixels). The two that pass are the Sidebar's.
  - With the fix, 11 of 11: List, Table, Sidebar, two rows selected, a selection given back 150 ms late, and the ring on the selected row with nothing drawn around the list.
  - The existing list parts (tables, range, table-in-view): 90 pass, none fail. Pictures with and without the fix: 512, none differ.
  - The type check found one error of mine in the test app, fixed in 42ac62365 (pushed). It is clean on the Mac now. On the remote machine it still names an error in image.tsx, because it sees one package under two paths there; the code is right.
  - TemplateList keeps no selection of its own, so its part of the second item does not apply.
  - Not checked: macOS, and Tasks' and Files' own windows. No run yet.
- 2026-12-23T11:38Z checked: Seen in a running app before the change: selection set by the app, one Down, the wrong row
- 2026-12-23T11:38Z checked: Down and Up go to the neighbor of the selected row in List, TemplateList, Table and Sidebar; with several rows selected, from the last one touched; a selection the app changes later moves the cursor too
- 2026-12-23T11:48Z T697 is on main, so main (4a7b87a60) is merged into the branch: head 0d88c9035, pushed. Only the two docs clashed, both entries kept.
  - On the merged tree: the type check is clean and the components' Node tests pass 71 of 71. The running-app checks have not run since the merge.
  - Ready for the coordinator's run.
- 2026-12-23T12:29Z In the coordinator's joint trains 1223p and 1223r, where it met T102's own repair of the arrows in selectable.ts.
  - The joined file is read: nothing of this task is lost, and T102's cache of the given keys works with it.
  - The joined hook, run in React in plain Node: 12 of 12.
  - The trains' runs are the coordinator's to read; this task's lines are given-selection.*, 11 of them.
- 2026-12-23T12:32Z T102's agent found a fault in this task's code on the joined tree, for an app that gives selections back late: a quick Down then Up told the app only of the Down, so it ended on the wrong row.
  - Seen as a test that fails on the join (ac1406b53). Fixed locally: the app hears of a move unless it is both what the app shows and what it was told last.
  - The components' Node tests pass 105 of 105 with it, and the type check is clean. Not run in a running app, not pushed.
  - It needs T102's version of the file, so it goes on after the train. Where it lands is asked of the coordinator.
- 2026-12-23T12:35Z The coordinator agreed: the train is not held, and the late answer's fix goes on a new branch, kit/t763-late-answer, from main once the train's tree is there. The smaller case stays as it is. Waiting for that landing.
- 2026-12-23T13:03Z The owner's report in T634 (13:01Z, the arrows after a rename that changes the order) is this task's fault, and the fix covers it.
  - Files names a row by its file name, so a renamed file is a new row. The old list kept its cursor on the name that is gone, and the next arrow started from an end.
  - In React in plain Node, a rename that moves the row: main's code goes to the first or the last row in 6 cases of 6; with this task's, to the new neighbors in 6 of 6. T102's agent found the same by itself.
  - The Files design agent takes the two files from 0d88c9035 for the owner's preview. Not tried in the running sample by me.
- 2026-12-23T13:03Z The rename case the coordinator asked for is in the tests, with the late answer's fix (a local patch until the train is on main; it needs T102's file).
  - A file renamed so that its row moves down, moves up, becomes the first or becomes the last; the rows and the selection in one render, the rows first, or the selection first; then Up, Down, and Shift with Down.
  - All four tests fail on main's hook and pass with this task's. The components' Node tests: 109 of 109; the type check is clean.
  - The Files design agent uses the pair of files from 0d88c9035 in the owner's preview: the joined pair needs a function of the React package that only the train adds.
- 2026-12-23T13:12Z T763 is on main as 64e689b6d. The follow-up is on kit/t763-late-answer at 80fc33440, from that main, pushed: the late answer's fix and the rename tests.
  - The components' Node tests pass 104 of 104 and the type check is clean. The running-app check has not run with these lines.
  - The coordinator has the head; the run and the landing are theirs.
- 2026-12-23T14:53Z The late answer's fix (80fc33440) is green on both architectures, by the coordinator's reading of 1223v; they land it. Nothing is left here for the agent.
- 2026-12-23T15:00Z done

## Result

On main as 64e689b6d and 4991ce6b. Run 51347768497, green on arm64, x86_64 and macOS, read by the coordinator; main equals the tested tree.
