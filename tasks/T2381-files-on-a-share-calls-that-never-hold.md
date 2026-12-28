---
id: T2381
title: Files on a share: calls that never hold up an app when the server is gone
status: in-progress
owner: t2381-dead-share
area: kit
created: 2026-12-28
updated: 2026-12-28T18:58Z
blocked: The plan is on main (kit/docs/proposals/shares.md). Building it, the process beside each app, comes after the 66th build and waits for the base's answer on who ends the wait of a killed process at sign-out and before sleep.
parent: T104
---

## Goal

When the server of a shared folder goes away, a program that reads there waits, for seconds or for minutes. An app must not stand still meanwhile.

Agreed with the base system for T104: calls on a share run in a process of their own, one for each connection, which can be left behind. An app uses `@rouge-kit/fs` for them and not `node:fs`. Which path is on a share comes from the base's state file, never from a look at the disk.

When that process does not answer within a limit, the call ends as interrupted and the app goes on. Further calls on that connection are refused at once until the state says otherwise. An app never looks at the folder to draw a row.

Files has to use `@rouge-kit/fs` there.

It begins once the base's design of T104 is settled.

## Done when

- [ ] An app that reads a folder on a share whose server is gone goes on drawing, and the call ends as interrupted within its limit
- [ ] Further calls on that connection are refused at once until the base says that it is back
- [ ] A share that hangs does not hold up a disk of the computer or another share
- [ ] Checked on Linux against a server that is stopped, with a check seen red without the change

## Log

- 2026-12-28T14:56Z Kit coordinator: for the proposal in T104, what the framework and the portal take on.
  - A document on the computer still opens while another app's request waits on a dead share: this is checked here, in the portal's own check with a folder that never answers, and once more on the image with the real share (T104's trial).
  - The chooser gives an editor a folder only where the app asks for a folder, by the ordinary request for one. Choosing one film gives that film alone, and never its folder.
  - An editor that saves by putting a new file in place of the old one gets no silent way around that. The chooser says nothing by itself; the app has to ask for the project folder.
- 2026-12-28T14:57Z assigned: t2381-dead-share
- 2026-12-28T14:58Z started
- 2026-12-28T15:02Z Piece 1, from reading and from a check that is there: a dead share does not hold up other apps' documents in our portal.
  - The step `disks` of desktop/portal/test/dialogs.py has a real file system that never answers; green on main today (run 52317363487): the second app's local file in 7 to 8 ms with one and with three dead folders.
  - Where it would stand still is Files, the dialog's own program: one process, four threads for file calls. Not possible today, since Files shows no shares; piece 2 is the repair.
  - Limits, told to the coordinator: four looks at a time (one server with four shares is four); shares never in the external disks' file; a folder on a share is refused by the portal today.
  - Next: the step opens the folder as Files does, and the fault is put back.
- 2026-12-28T15:05Z The portal's check: a document asked for beside a dead folder has its own line now, also when it never comes to Files (75008a1e1). A trial with the fault put back runs on a branch of its own, kit/t2381-trial, in one job.
  - Correction: the framework sends the folder as a handle that only leads there (O_PATH), as the check does. Nothing had to change for that.
- 2026-12-28T15:08Z Piece 2: the plan is written, kit/docs/proposals/shares.md on kit/t2381-dead-share (108da4b15). Nothing of it is built or tried.
  - A small process beside each app, one a connection. A look ends as interrupted, a change as not begun or not known, a save never early.
  - Open first: when a server is slow and not gone; whether an ended process stays until its data has arrived.
- 2026-12-28T15:15Z Piece 1: green, and seen red. With one and with three dead folders another app's document is given in 7 ms; with the look put on the thread that serves everybody, the line for it turns red.
  - Jobs 161818252115 and 161822105752; the step passed 35 of 35 in each of three clean runs.
  - The dead folder is a stand-in for a share: a real file system that never answers, not the network client.
  - Next: a program for the base's test server (an ended process, a rename in steps, a lost answer, reading back). It is tried on a runner first.
- 2026-12-28T15:27Z The portal's whole job is green on the change of its check and the two sentences on shares (f602264e0): job 161827658197, 599 lines passed, none failed. Not judged there, as on main: the two steps with the framework's half.
  - The program for the base's test server came to its end on a runner, against Samba, with mistakes of its own; they are repaired and it runs again.
- 2026-12-28T15:39Z The program for the base's test server is ready and with the base, after a run on a hosted runner (Linux 7.0, Samba 4.19; job 161831528422: 28 right, none wrong, 29 only told, on each of two shares).
  - A killed process that had written to a share stays until the server is back; one that only read ends at once. The image's newer kernel is still to be tried.
  - A new name given by a link is never taken twice, 1,000 of 1,000 on each share; the rename that is asked never to replace lost a file in nearly every try.
  - Not seen: the comparison after a wait that was ended by force. The plan has the results (section 10).
- 2026-12-28T15:40Z 9eb400ed7 goes into the 64th: the portal's check, the two notes on shares, the plan.
  - The branches kit/t2381-trial and kit/t2381-portal must never be merged: both cut the desktop workflow down to one job. They stay where they are; nothing starts on them by itself.
  - Asked Apps whether a file's rename in steps is good enough for D505, with what was tried and what was not.
  - Waiting for the base's run of the trial program on the image, about an hour.
- 2026-12-28T15:41Z Apps has decided: no rename in steps on a share. D505 asks for one step in which the server refuses a name that is taken. Rename and Move stay off there; no more trials of the steps are needed.
  - The plan says so (sections 5 and 10).
- 2026-12-28T16:17Z Apps has confirmed: Rename and Move stay off on a share, for files and for folders, until one operation does the whole rename and refuses a name that is taken. The plan says so already.
  - On the image the trial program came to its end on both shares, 28 right and none wrong. A killed process that had written stays until the server is back there too; after a wait ended by force the server had all, a part or nothing of a save.
  - Still to come: sign-out and sleep with such a process, and one that closes its files before it is killed. Then the plan gets its last text, from main after the 64th.
- 2026-12-28T17:14Z The last case is in, 12 runs on the image: a process that closes its files before it is killed stays as well. My expectation was wrong.
  - A killed process that wrote to a share holds up sign-out and sleep until the server is back. Nothing in Kit can change that; who ends such a wait is a question for the base, and is in the plan.
  - The plan's text with the image's results is written (branch kit/t2381-plan, not pushed yet). It goes onto main as one commit after the 64th.
- 2026-12-28T17:17Z On main with the 64th build (642944739). The plan and the check of the portal. Left: the calls themselves, and the plan's last text.
- 2026-12-28T17:18Z The plan's last text is one commit on main: branch kit/t2381-plan, a7c89588c, only kit/docs/proposals/shares.md. The portal's check, the two notes on shares and the plan are on main with the 64th.
  - Asked the base who ends the wait of a killed process at sign-out and before sleep, with the figures.
  - Not done, and a task of its own: the process beside each app. So none of this task's Done when items is true yet.
- 2026-12-28T18:58Z blocked: The plan is on main (kit/docs/proposals/shares.md). Building it, the process beside each app, comes after the 66th build and waits for the base's answer on who ends the wait of a killed process at sign-out and before sleep.
