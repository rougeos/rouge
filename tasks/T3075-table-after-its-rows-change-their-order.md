---
id: T3075
title: Table: after its rows change their order, a screen reader is told the new places
status: done
owner: kit-coordinator
area: kit
created: 2027-01-01
updated: 2027-01-01T17:50Z
---

## Goal

Task Manager sorts its rows anew as the numbers change. The screen is right, but the accessibility tree keeps old places: on the screen Task Manager, Notes, Files; in the tree Files stands before Notes. A press at the place that the tree gives for Notes selects Files.

Seen on image 40, x86_64, in many rounds of run 53160155989, with pictures before and after. The cause is not found: the Table, or the tree.

A person with a screen reader who acts by these places could pick the wrong app, and then quit it.

## Done when

- [ ] After a new order of the rows, the accessibility tree gives each row’s place as drawn, in a check that fails before
- [ ] The order of the rows in the tree is the order on the screen

## Log

- 2027-01-01T16:12Z started
- 2027-01-01T16:12Z Given to an agent (kit/t3075-row-order): first the cause, with the smallest example, then a check that is red before. A wrong app could be picked and quit by it, so it does not wait
- 2027-01-01T16:14Z Smallest example written (a Table and a List of three rows, put in another order by a button) and started on a hosted x86_64 runner, run 53164268760: what the screen, our own tree and a bus client each say
- 2027-01-01T16:37Z The simplest case does not show it (runs 53164977023, 53166360930, x86_64): a Table and a List of three rows put in another order, with rows changed or not, give places and order right to our dump and to a bus client, listening or asking afterwards
  - The run that saw it (53160155989) read our own dump, which walks the elements anew: so the drawn places themselves were old, not only the updates sent to readers
  - Now trying the real Task Manager over apps that come, go and change on a timer
- 2027-01-01T16:52Z Not shown yet by: a Table and List re-sorted (also unchanged rows, also under an open question), and the real Task Manager over a fake of apps that quit, come back and re-sort (both painters, hidden and shown again). Now: Task Manager's Force Quit question open while its rows re-sort, which is what stood before the old places in run 53160155989
- 2027-01-01T17:49Z Finding: no fault of ours. The check's own race.
  - On image 40 (run 53174039951), with dump, picture and dump timed and nothing pressed:
  - rounds compared at rest (same order 2 s apart and after the picture): 28; dump and picture agreed: 28.
  - In 8 rounds the order changed during the round, and the picture matched the dump on one side of it.
  - The check read every app's tree, Notes' too, between reading Task Manager's rows and pressing. That read makes Notes busy (0.2% to 0.5% CPU), Task Manager's next sample sorts it up, and the press at the old place lands on Files. About 1 to 2 s later it sorts back by name.
  - The Task Manager window was in front and not covered.
- 2027-01-01T17:49Z For Apps, how their check has to look:
  - find the row and press it by its element in one step, or take the dump and the press with no reading of other apps between, and then look at which row was selected by its name.
  - Checks that press by a place read earlier in a list that sorts by itself: i40s/apps.py (select_notes, and pick_and_force) on the apps' sweep branch.
  - apps/task-manager/test/check.py 'aim' presses the old place on purpose, with the order held by the pointer, which is the app's design.
  - A press through the accessibility bus's own action picks the row by its element: run 53174046554, 12 of 12 (Table and List), each row kept from before the order changed, its place moved, and that row was selected. That is what a screen reader's user does.
  - No code stays on the branch.
- 2027-01-01T17:50Z done

## Result

No fault of ours. The check read the rows, then read every app's tree, which made Notes busy for a moment, so that Task Manager sorted anew before the press.

At rest the tree and the picture agreed in 28 of 28 rounds, and a screen reader's own press picks the right row in 12 of 12, also after a new order. So there is no check that was red before, and no code changed.

Not looked at: a screen reader that remembers the order. That is T3087.
