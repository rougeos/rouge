---
id: T3104
title: Menu under an app's name: Show All once left the windows hidden in a check
status: in-progress
owner: kit-coordinator
area: kit
created: 2027-01-01
updated: 2027-01-01T22:43Z
---

## Goal

On main's own run of desktop 93 (53186183235, group behaviour-9, arm64) the part app-menus was red once. The same part was green on x86_64 in that run.

The first thing that went wrong is a step that the check does not look at. After "Hide Writer" by a held press, the check brings another app's window to the front and chooses Show All from the menu under its name. The two hidden windows stayed hidden. Six checks after it failed because of that.

Either a press on a row of this menu can be lost, which a person would meet too, or the check presses before the menu is ready.

## Done when

- [ ] The cause is shown by a run that fails for it and a run that does not, not supposed
- [ ] If the press was lost for a person too, it is repaired; if only the check was too fast, the check waits for what it means and says so where it fails

## Log

- 2027-01-01T19:45Z started
- 2027-01-01T19:45Z started, on kit/t3104-show-all from kit/joint-94: first the run's log, then a step that says what it did
- 2027-01-01T19:48Z The run's log, read: Show All after the held press did nothing and nothing looked. The times of the lines fit one story: both windows stayed hidden, and the check's own way of putting a window in front gives a hidden window the keyboard, so later steps did not even wait. The step is now checked and says what it did (4daf127fac); six hosted loops of that part run on arm64, three under load.
- 2027-01-01T20:33Z Not repeated: 1,559 rounds of that part on arm64 in six hosted loops (53190268210 to 53190331825), 600 of them with every processor kept busy; Show All after the held press worked every time. One x86_64 run follows, with the new check broken on purpose.
- 2027-01-01T22:00Z Not repeated through the step that failed either: 1,240 more rounds on arm64 (53201427346 to 53201462164), 840 under load.
  - A Show All that does nothing (broken on purpose, 53195705781) leaves another state than main's run showed: the third window is not minimized there. Main's state is what follows if the second app's window did not get the keyboard before Command-M. Why it did not is not known.
  - A wait I added for it had no cause shown and is taken out. The branch only looks at the two steps and says what they saw; the cause is still open.
- 2027-01-01T22:42Z Kit run 53206108887 at the branch's head 13b3813f9e: every behaviour group passed, the menu check's among them. Its one red job is a plan test on a file of the base (a setup part that is not in the list of readers of apps/), not of this branch.
- 2027-01-01T22:43Z Correction to the entry on the further rounds: 739 of the 1,240 were under load, not 840. All 1,240 ran with the wait that was later taken out, so they say less about the step that failed than their number suggests.
  - The x86_64 run: 133 rounds, none failed (53195705781).
