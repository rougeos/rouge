---
id: T3000
title: Start-up: once, the disk of everyone's folders was not mounted, and nobody could sign in
status: done
owner: agent-startup-mount
area: os
created: 2027-01-01
updated: 2027-01-01T11:11Z
---

## Goal

On one start of image 37 in main's run (53076070514, updates part K), the mount of the folder that holds all accounts failed. The account service needs it, so it never started, and that start had no sign-in. The start before and the starts after it were fine, and nothing was lost.

The test's log shows that the mount failed and not why. The same mounts side by side on the test PC did not fail: 14,695 rounds with the mount command, 951 as system units.

Find the cause by starting the image until it happens again with the reason recorded, then repair it. A start must also not stay without accounts because one mount failed once.

## Done when

- [x] The reason is known from a failed start's own journal, or it is said how many starts did not show it
- [ ] A mount that fails once is tried again in the same start, and the account service then starts
- [x] The tests print the journal of every unit that failed at a start

## Log

- 2027-01-01T05:19Z assigned: agent-startup-mount
- 2027-01-01T05:19Z started
- 2027-01-01T05:26Z Loop for a failed start is on a hosted runner (disk kept between starts, power cuts and restarts). The failed start of run 53076070514 followed a power cut (part K5). Repair written on base/startup-mount: a failed mount is tried again in the same start and what gave up on it is started; a login in tests now prints failed units' journals. Neither is proved in a VM yet.
- 2027-01-01T05:36Z Loop proved: 22 starts on a hosted runner, the 4 broken on purpose reported with their journal, 0 of 18 others failed. Now running: three 35-minute loops, FM1 against the old image (expected red), and the branch's image run with FM1 and lint.
- 2027-01-01T06:22Z 482 more starts on hosted machines, 334 of them right after a power cut: the fault did not come again, so its cause stays unknown. The search ends here.
  - From now on the tests print the journal of every unit that failed at a start, so a next time gives the reason.
  - The repair (try again in the same start, then start the account service) is written. Its test did not yet bring the fault about, so it is being repaired before the change counts as proved.
- 2027-01-01T06:22Z Start loop ended: 482 starts on hosted runners (162, 140, 180), 334 after a power cut, 0 mounts failed by themselves (the 4 made to fail in each job were seen). The hunt for the cause stops here; a login in tests now prints why if it comes again. FM1's first runs proved nothing: its obstruction ran before /var was there.
- 2027-01-01T06:28Z FM1 now fails the mounts only once /var is there and says when nothing was made to fail; it also judges the sign-in screen and the account's place in the list. FM2 keeps one mount failing and counts the tries. Both are running against the branch's image (green wanted) and main's image without the repair (red wanted). Trial files removed.
- 2027-01-01T06:40Z The cause is found. It was seen a second time in main's run 53077814891, after an ordinary restart.
  - When systemd mounts something, it first makes the folders above it. If another program makes the same folder in the same instant, systemd takes "it exists already" for an error and gives the mount up.
  - Since the last move of the base, a step of bootc makes /var/lib at that very moment of every start.
  - Shown on the test PC in a scratch folder: 1,004 mounts alone, none failed; 1,003 with a second program making the folder, one failed, with that message.
  - The repair: our mounts wait for that step. The program that would have tried again is taken out, since the cause is gone.
- 2027-01-01T06:43Z Cause found (by the coordinator): systemd makes the folders above a mount point itself, and the mount unit fails when another program makes one at the same moment; at our start bootc's early tmpfiles unit makes /var/lib just as the two folders below it are mounted. The retry is dropped. base/startup-mount-2 orders the two mounts after that unit, checked in S1; its image run and a before/after measurement are running.
- 2027-01-01T07:01Z Measured on one hosted runner, 10 starts each way: both mounts are done at 5.50 s without the new line and 5.50 s with it (medians), userspace 4.19 s and 4.18 s; bootc's unit takes about 40 ms. No ordering cycle. The S1 row is red on main's image without the line. No other program was found that makes /var/lib/rouge before local-fs.target.
- 2027-01-01T07:01Z Read whole and accepted (base/startup-mount-2, 74c00a55ba); it goes into image 39 when its run is green.
  - Checked on the test PC as well: there a second program, systemd's own for the radio switches, makes /var/lib in the same instants, which no virtual machine shows. With the mounts after bootc's step the folder is there already, so that one cannot stop them either.
  - Nobody else makes /var/lib/rouge before the mounts.
- 2027-01-01T07:54Z In image 39; its full run has started (base/fdsdk-next, 9497e81373).
- 2027-01-01T08:20Z Green on the built image (run 53102269246, test S1): both mounts are ordered after bootc's step, no ordering cycle. The same test on an image without the line was red (53102316334).
  - The second "Done when" item (try the mount again) is given up on purpose: the cause is removed, so there is nothing to try again.
  - Left: image 39 on main.
- 2027-01-01T08:20Z checked: The reason is known from a failed start's own journal, or it is said how many starts did not show it
- 2027-01-01T08:20Z checked: The tests print the journal of every unit that failed at a start
- 2027-01-01T10:02Z done
- 2027-01-01T11:11Z Image 39 runs on the M1 Air since 11:10Z: started in 20.9 s, no failed unit, both parts of the data disk mounted; image 36 is kept as the way back.

## Result

The cause is found and repaired, and it is on main with image 39.
- Two programs could make the same folder at start-up at the same moment; the disk's mount then failed with "File exists", and nobody could sign in. Shown on the test PC: 1 failure in 1003 mounts with such a second maker, none in 1004 without.
- The mounts now wait until that folder is made. A test checks the order, and it fails without the repair.
- Each test now prints the journal of a unit that failed at a start.
- Trying a failed mount again in the same start was given up on purpose: with the cause gone it would only hide the next fault.
