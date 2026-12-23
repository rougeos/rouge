---
id: T617
title: Account storage: a cheap shrink, after the sign-out has answered
status: in-progress
owner: coordinator
area: os
created: 2026-12-23
updated: 2026-12-23T12:02Z
---

## Goal

The owner chose (2026-12-23, answering T050, decision D404) to keep the resizing of a person's folder and make it cheap, and added: 'Also, let's make sure we can do that in the background, without delaying the UI state of signing out (and handle things like signing back in and such).'

Today the account service shrinks the folder inside the sign-out, with a limit of 10 s: at 100 GiB a sign-out took 4 to 10 s and wrote 3 to 12 GiB, and one in three gave nothing back (spec 31, section 5b).

What to build, in the account service:
- the shrink reads where the folder's data ends and picks a size that will be accepted, where today it tries sizes that are refused after moving data;
- the full shrink only where it gives room to someone (another account, or an update waiting for room); otherwise only the empty end is cut, which moves nothing;
- the 5-second pass commits only after the service's own resizes;
- the giving back runs after the sign-out has answered: the person sees the sign-in screen as soon as their programs are ended and their data is flushed;
- a sign-in of the same person, of another person, a restart, a shutdown and an update that arrive during it are each handled, none waiting for the whole of it.

To settle in the design before any code, and to bring back to the coordinator: what state the folder is in between the answer and the end of the giving back (who can reach it, where its key is, for how long at most), since a folder that stays open after the screen says signed out is a change to what sign-out promises; and what a power cut in that time leaves.

## Done when

- [x] A short design is read by the coordinator before code: the folder's state after the sign-out has answered, its bound in time, and each event that can arrive meanwhile
- [ ] The three changes are built, with the lab PC's numbers of spec 31 5b measured again on aged folders of 10 and 100 GiB
- [ ] Sign-out answers without waiting for the giving back, measured; a sign-in during it works and loses nothing, in the VM tests
- [ ] A restart, a shutdown, an update and a power cut during it are each tested
- [ ] Both outside harnesses have read the change to the account service before it merges

## Log

- 2026-12-23T05:07Z Coordinator: what the desktop would read from the service while a sign-out is being finished, from the desktop coordinator (for the design, not yet agreed):
  - one state per person with a change signal and no polling: signed out, finishing, ready;
  - a sign-in asked during 'finishing' is taken and simply waits (its wish: signing back in always works, so the list of people never shows a disabled person), or else the service says it is refused so that the screen can say so;
  - no percentage or byte counts; Settings' storage page would take only 'space still being given back: yes or no';
  - a failure of the background step is a state too, with a text the service owns
- 2026-12-23T05:08Z started
- 2026-12-23T05:09Z Read D404, D155, spec 31 sections 5 and 5b, spec 26 sections 1 to 10 (sign-in, sign-out, the cut, the locks, assumptions). Now reading space.rs and own.rs for the sign-out shrink, the ladder and the 5-second pass's commits.
- 2026-12-23T05:14Z Code read: space.rs (shrink_open ladder, sign_out, rebalance_pass, start_loop, before_mount, hold_room), folder.rs close_with, own.rs signout_locked, signin, wipe, reconcile.
  - Found: each 5-second pass commits the partition twice with nothing to do (rebalance_pass's partition() and levels() -> report() -> partition()), plus once per grow.
  - Found: the cut of the empty end needs the inner file system mounted (its chunk layout and size are inside the encryption); a key-less punch of never-written ranges is possible but leaves holes the next sign-in must refill.
  - Leaning: close the person's view at the answer, finish the full shrink on a mount only the service holds, key gone within a bound; only where someone needs room.
- 2026-12-23T05:17Z Settled the shape, writing the design now.
  - The empty end's cut is done while mounted, before the key leaves, in the sign-out itself (moves nothing; estimated well under a second, to be measured). With the key gone nothing more can be given back safely.
  - A background step is needed only for the full shrink, only where someone needs room, and only for a folder nobody else holds: the person's view unmounted at the answer, the shrink on a detached mount only the service has, then the close; key gone within the shrink's budget plus the close.
  - Found: a room request during a sign-out can answer NoRoom where it should say Busy (the folder being closed is not counted); the design makes it Busy.
- 2026-12-23T05:19Z Design written, for the coordinator to read (in the untracked build folder, t617/design.md).
  - Recommended: build changes 1 and 3 and the cut of the empty end inside the sign-out first (no new state), measure what a closed folder keeps on aged folders, then the background full shrink only where someone needs room.
  - One choice for the owner: whether a folder may stay unlocked for about 10 s after the screen says signed out (only where finishing runs).
  - Seven experiments listed before code. Nothing built, nothing committed.
- 2026-12-23T05:20Z Coordinator took the design's order; now running experiments X1 to X7 on the build machine (no change to the service's code).
- 2026-12-23T05:20Z Coordinator: the design is read (an untracked draft, to go into spec 26 once its experiments are in). Its finding that decides the shape: cutting a folder's empty end needs the folder open and its key, and moves nothing, so it stays inside the sign-out (estimated under a second, to be measured); with the key gone nothing more can be given back safely. So on a machine with one account and no update waiting, nothing has to run in the background, and what a sign-out promises does not change.
  - The new state (a folder still unlocked for some seconds after the screen says signed out) exists only if the full shrink is kept for the case where someone else needs the room. Whether that is worth building depends on what the cut alone leaves on a used folder, which is not measured.
  - Order taken: the experiments first (X1 to X7 on the build machine, the decisive ones again by me on the lab PC), then what needs no choice (changes 1 and 3, the cut), then the choice about the unlocked seconds to the owner with X1's numbers.
  - Also found by the agent in today's code, to fix with this work: a folder being signed out is not counted by an update's room request, which can then answer 'no room' where it should say 'busy'
- 2026-12-23T05:20Z checked: A short design is read by the coordinator before code: the folder's state after the sign-out has answered, its bound in time, and each event that can arrive meanwhile
- 2026-12-23T05:28Z X5 done on the build machine (kernel 7.2, 3 runs x 2 cases: descriptor closed, holder killed with SIGKILL): all five questions yes in 6 of 6.
  - The view's four unmounts succeed without detaching while the copy is held.
  - btrfs filesystem resize through /proc/PID/fd/N on the copy works (shrink and grow).
  - No /proc/*/mountinfo names the mapping; a namespace made meanwhile has none of it.
  - Closing the descriptor, or killing its holder, drops the mapping's open count to 0 within 0.006 to 0.13 s; dmsetup remove succeeds; a file written without fsync is there at the next mount; btrfs check clean.
  - Raw output: build/t617/x5.log and x5.jsonl.
- 2026-12-23T05:31Z X1 running (10 GiB, half and 80 % full, 5 folders each, E9's aging). First folders, a finding already:
  - On an aged 10 GiB folder the chunks reach the file system's end (top = size; 4.4 GiB of slack inside half-used chunks), so the cut alone gives back nothing.
  - The full shrink with no time limit was refused at every size, even 165 MiB below the end, after writing 5.4 GiB.
  - The relocation model as designed (free space inside chunks counts) predicted 'accepted' for all 5 tries; all were refused. A stricter rule is being scored (X4).
  - X5 all yes; X7 and X3 running; X6 and X2 at 100 GiB and 1 TB queued for disk room.
- 2026-12-23T05:35Z Still running: X1 (two folders of ten done), X7 (idle, btrfs alone: 0.5 commits a minute). Lab script for X1 at 100 GiB, X2 and X6 written (build/t617/lab.sh). 100 GiB half full cannot be made under the 30 GiB limit here (it writes about 60 GiB into the image).
- 2026-12-23T05:45Z X1 at 10 GiB: 80 % full done (5 folders), half full 4 of 5.
  - 80 %: in 5 of 5 the chunks reach the end: the cut gives nothing, and a full shrink with no time limit gives nothing either, after writing 1.1 to 6.9 GiB.
  - Half full: the cut gives back 0 to 2.9 GiB in 0.02 to 0.05 s, writing 0.2 MiB; the full shrink then gives nothing more in 4 of 4, writing 1.3 to 6.7 GiB in 6 to 22 s.
  - The cut was never refused (all tries where the last chunk ended below the size).
  - The TREE_SEARCH reader agreed with btrfs-progs' dump-tree in every case; our mkfs (progs 7.1 here) made a block-group tree.
- 2026-12-23T05:55Z X1 done at 10 GiB (5 folders half full, 5 at 80 %), with the decisive result:
  - A full shrink below the last chunk's end was accepted in 0 of 10 folders at sign-out, after writing 0 to 6.8 GiB each; over all 50 tries, 4 were accepted (each with one chunk above the target).
  - The cut gave back everything that was given: 0 to 2.9 GiB half full, nothing at 80 %, in 0.02 to 0.06 s, writing 0.2 MiB; never refused (17 of 17).
  - Reread of E9: every shrink it accepted took about 0.02 s, i.e. moved nothing at that moment.
  - X4: the relocation model as designed is wrong in 38 of 49 (too optimistic); no rule tried beats 'refuse below the last chunk' (46 of 49).
  - X3: 18 trials at margins 0, 128, 256 MiB, metadata 92 % used or full, clean close and a forced log replay: all mounted, replayed, grew, worked; btrfs check clean in 18 of 18.
  - X6 (build machine): 12 shrinks killed while moving: ended 0.05 to 1.32 s after the kill, size unchanged 12 of 12, files intact, check clean.
  - X7 idle: the pass's commits make no commit when nothing writes (0 a minute with or without them).
- 2026-12-23T06:03Z X2: the cut at 100 GiB and on a sparse 1 TB folder (5 rounds each): never refused; resize 0.021 to 0.026 s, folder commit 0.000 s, punch 0.004 to 0.059 s, partition commit 0.006 to 0.127 s; 0.2 MiB written in the folder, 0.4 MiB on the partition; layout read 0.002 to 0.055 s. With the 17 cuts at 10 GiB: 27 of 27 accepted.
  - The lab script (X1 at 100 GiB, X2, X6) was tried on the build machine for X2 and leaves nothing behind. Now updating the design.
- 2026-12-23T06:05Z Design updated with the results (build/t617/design.md, section 0 first): recommend shape (ii) alone, the cut at the last device extent's end with no margin as change 1's whole target, the full shrink and its ladder dropped; C1 to the owner only if X1 at 100 GiB on the lab PC shows the full shrink giving back several GiB. Lab script ready (build/t617/lab.sh). Waiting for X7's last runs.
- 2026-12-23T06:12Z X7 done (build machine, 7 sets of 3 runs):
  - With nothing writing, the pass's two commits cost nothing: 0 commits in 2 minutes with or without them.
  - With light writes, settled: today's pass adds about 1.5 to 3 commits a minute (2.7 vs 0.7 and 1.3; 4.0 vs 1.3 and 1.3); without its commits it is at btrfs's own rate.
  - First rounds after the set-up are dominated by other commits (15 to 50 a minute either way): to be measured again on the lab PC with a real session.
  - All scratch images removed on the build machine; no t617 loop device, mapping or mount left. Measured disk use of the scratch: 21 GiB at one sample with both X1 runs; bounded by the partitions in use at once (at most about 28 GiB, estimate). Nothing installed.
- 2026-12-23T06:31Z Coordinator: the experiments are read against their raw outputs, and the three meant for real hardware were run by me on the lab PC (Linux 7.4.0, NVMe, nobody signed in; the test account's session is back, nothing left behind).
  - X1 at 100 GiB, two used folders half full: the cut took 0.03 s and wrote under 1 MB; the full shrink then gave back 0.1 and 1.3 GiB more, after writing 21 GB each and 17 to 19 s.
  - X2: 10 cuts of 10 accepted at 100 GiB and on a sparse 1 TB folder, 0.02 to 0.03 s each. X6: 8 shrinks killed while moving data, the size unchanged 8 of 8, 56 files read back whole.
  - Ruled: shape (ii). The sign-out only cuts the empty end, inside the sign-out; the full shrink and its tries go. Nothing is left to run in the background, no new state is needed, and the question whether a folder may stay open after the screen says signed out does not arise. D404 and spec 31 say so.
  - Next: the build, with the pass that commits only after its own resizes and the room request's race fixed
- 2026-12-23T06:33Z Coordinator: before the build, one case the experiments did not cover: a folder that was nearly full and was then mostly emptied, where many chunks stay almost empty and the cut could leave much behind. X8 compares the cut, a full shrink after it, and a balance of nearly empty chunks before it, on 24 GiB folders on the build machine
- 2026-12-23T06:48Z Coordinator: X8's first row changes my ruling. A 20 GiB folder filled, then emptied to 2.3 GiB of files scattered: the cut alone leaves 20.6 GiB held; a full shrink after it reaches 3.5 GiB in 7.2 s, writing 3.2 GiB.
  - So the cut is right for the sign-out, but something must move the last blocks down first. Being tried: the kernel's own background reclaim, and moving one block at a time while the person is signed in. D404 and spec 31 are corrected; nothing was built on the ruling.
  - A run that failed with a read-only folder was my own second run removing the first one's device (seen in the kernel's log), not the design
- 2026-12-23T07:08Z Coordinator: the way to move the last blocks is chosen, from a test on the lab PC with the disk in memory (build/t617/lab-out/x9-ram.txt)
  - The kernel's own shrink, one block at a time from the end while the person is signed in, then the former size again: 704 MiB of files in a 6.5 GiB folder end at 811 MiB held, 489 MiB written. The full shrink in one go: 833 MiB, 488 written. At 40 % full: 3,499 against 3,662 MiB
  - A step the kernel refuses for room leaves the files whole, but it had written 1.6 GiB for nothing: the step stops earlier than that point, at a margin the build measures
  - Only when another account exists and much would be given back. Sign-out only cuts, and stops a running step
  - Correction to my earlier reading: moving blocks with balance looked weak partly because my test stopped too early; fixed, it still gave back less (2,155 MiB)
  - The build starts when the owner's Mac is free; what it costs on a real disk is measured then
- 2026-12-23T07:28Z started
- 2026-12-23T07:28Z Build started (delegated agent): worktree build/worktrees/t617, branch base/signout-cut from origin/main. Reading the code and the experiments' data before writing.
- 2026-12-23T07:37Z The margin, from the 54 recorded tries and the trial's 10 steps (read, nothing run):
  - btrfs refused every size up to 1.62 times what the folder used, but for 4 tries of 41 with one block above; in the emptied folders every step at 1.93 times or more was accepted
  - so a step is started only when its new end is at least 1.75 times what the folder uses (and leaves the update's headroom free); a refused step is not tried again until the folder uses an eighth less
  - found in the trial's script: it rounded a step's end down to a MiB, which cut into the block below, so each of its steps moved two blocks, the refused one too. Rounded up, a step moves one
- 2026-12-23T07:37Z Plan of the code, all in space.rs but for one line in own.rs:
  - a step runs inside the space manager's pass, under the space lock and the folder's lock (tried); anyone who waits for the space lock (a sign-in, an update's room request, a creation) stops it, and a sign-out stops it by the leaving mark, as for any step
  - no punch in a step: the image keeps its space, so growing back is one resize; a cut between the two leaves a smaller file system in a larger image, which the next sign-in and the start-up now grow back over
- 2026-12-23T07:37Z Correction of the count above: of the 54 tries, 32 had one block above the new end; btrfs refused 28 of them. The highest size refused was 1.62 times what was used; the 4 accepted were at 1.39, 1.61, 1.65 and 1.71. All 22 with more blocks above were refused, at 1.33 or less.
- 2026-12-23T07:39Z Four tests written first and seen to fail on the code as it is (build machine, kernel 7.2):
  - a sign-out of an emptied folder tried 6 sizes, wrote 1,745 MiB in 3.6 s and gave nothing back
  - a room request during a sign-out was told NoRoom (the race of point 5 is real), and the room was there 0.03 s later
  - 10 passes with nothing to do made 10 commits of the partition
  - a file system left small by a cut stayed at 1,024 of 3,038 MiB after the next sign-in
- 2026-12-23T07:45Z Code written in space.rs and own.rs, and the first tests pass on the build machine:
  - the same emptied folder: one resize, 272 KiB written, 0.05 s (was 6 sizes, 1,745 MiB, 3.6 s)
  - a room request during a sign-out is told Busy, and gets its room when asked again
  - 10 passes with nothing to do: 0 commits (was 10)
  - a file system left small by a cut is grown back at the next sign-in, and when the service starts again
  - next: the tests of the background step (a sign-out, a sign-in and a request during it; one account)
- 2026-12-23T07:52Z The step's own tests pass on the build machine (kernel 7.2), folders of 5 GiB emptied to 0.4:
  - one step brought the end of the data from 5,179 to 603 MiB in 1.5 s, 386 MiB written; the sign-out after it kept 632 MiB
  - a sign-out during a step waited 0.02 to 0.07 s (4 moments); the space lock (a sign-in, an update) was had in 0.05 to 0.10 s (3 moments); every file whole, no kernel error
  - with one account nothing moves, unless an update was refused for room
  - unit tests: 124 of 124
  - next: the older root tests again, then the tests in the VM
- 2026-12-23T07:55Z Pushed to base/signout-cut (the service, the VM tests, the trigger line), a run with [accounts] started
  - a new VM part GB (GB1 to GB6) beside the containers' tests: one account does nothing; two accounts; a sign-out during a step and the same person back at once; another person and a restart during a step; three power cuts during a step
  - the lab script is written: build/t617/lab-giveback.py (10 and 100 GiB, its own accounts, wiped at the end)
  - the 1 TB root test: sign-in 0.4 to 0.5 s, sign-out 0.14 s, the closed folder 1,216 MiB for 159 used (limit: 2,048 more)
- 2026-12-23T08:02Z The older root tests of the space manager: 32 of 32 pass on the build machine (with the change)
  - now testing a risk found on rereading: a person who starts a fast copy while a step runs, when their folder is only as large as the step's end; it must not be told that the disk is full
- 2026-12-23T08:04Z FOUND, and it concerns the code on main too: killing a shrink while the folder is being written to can turn the folder read-only, with its last writes lost.
  - seen 1 time of 1 on the build machine (kernel 7.2): a 3 GiB copy begun during a step, the step's btrfs program killed; the kernel: 'error in merge_reloc_roots: errno=-4', 'forced readonly', transaction aborted; the sign-out said data may be lost
  - why: the kill (a fatal signal) makes a wait for room fail with EINTR in a part of the relocation that must not fail. The earlier trials killed 20 shrinks, all on quiet folders
  - on main the same kill is used for the shrink of an open folder: when its person signs out, and when its 10 s budget ends (another person's sign-in, an update's room). Not tried there yet
  - next: stop a shrink with the kernel's own cancel (btrfs filesystem resize cancel), never with a kill; the test first on both
- 2026-12-23T08:23Z The fault again, counted: a 3 GiB copy begun during a step, 6 runs of the test with the kill: the folder turned read-only once, and in 3 other runs the copy was told 'no space left' though the folder had room (while a step runs the folder is only as large as the step's end)
  - Changed: a btrfs program is never killed inside the kernel. It is paused; outside the kernel it is ended there, inside it the kernel is asked to cancel the resize
  - Changed: a step leaves 2 GiB at least to write into, and stops once the person writes fast (read from what btrfs has promised to data still in memory)
  - with both: 8 copies of 8 complete, no error; a step stops within 1.4 s under such a copy
  - running now: kill against cancel outside the service, 20 rounds each
- 2026-12-23T08:32Z The earlier line on the kill, made exact: outside the service, a kill or a cancel at a random moment under a copy, 45 rounds each: none turned the file system read-only (24 kills and 28 cancels landed inside the shrink)
  - So the read-only folder was seen ONCE, in the service's own test (kernel: merge_reloc_roots errno=-4, which is EINTR). It is rare, and these trials do not show by count that the cancel is better
  - The reason to cancel stays: it sends no signal into the relocation, and costs nothing measurable. Next: a trial that ends the shrink as the room runs out, which is when it was seen
- 2026-12-23T08:45Z The stop by the kernel's cancel, checked in the build machine: all 37 of the space manager's root tests pass (989 s), unit tests 124 of 124
  - Under a step, a sign-out waited 0.01 to 0.28 s and a waiter for the space lock 0.05 to 0.54 s (with the kill 0.02 to 0.10 s; the machine was busier this time)
  - A shrink for someone else that runs out of its time while its person's copy fills the folder: 0.3 to 5.0 s to stop, no error, everything kept
  - Part GB gains GB7: three fast copies during a step, and the service's own process killed during one. Committed, not pushed: the accounts run on the commit before is still going
- 2026-12-23T08:48Z The third trial, a shrink ended as the room runs out (25 rounds each, small files written too): no read-only folder either. In all, 33 kills and 37 cancels inside a shrink, no harm by either
  - So the fault behind the change was seen once and not again: the cancel is a precaution with a known cause (EINTR in the relocation), not a fix shown by count. The refused copy is the common fault (3 of 5 runs before the change, none since: 14 copies)
- 2026-12-23T08:49Z Correction to the last count: 11 copies were begun during a step since the change, not 14 (3 met no step); none was refused
  - The accounts run on the commit before the change (51280912992): every part passes but GB, which passed GB1 and GB2 and then stopped on 'No space left on device' as its person filled the folder: probably the fault now fixed, but the service's log of that moment was not kept, so not proven. The test now says what the folder was at that moment
  - Close protocol's root tests on the changed code: 7 of 7. Pushed, [accounts] run started
- 2026-12-23T08:54Z The lab script has had a dry run against the real service, in private mounts of the build machine (--quick, 10 GiB, 2.6 minutes): it checks, measures, wipes its accounts and puts the service back, also after an error
  - Seen there: sign-out while a step runs waited 0.08 s, the cut 0.03 to 0.32 s; three copies of 6 GiB begun during a step complete; the closed folder went from 9.2 to 3.2 GiB for 0.4 GiB used; 1 commit of the partition in 30 passes with nothing to do
- 2026-12-23T09:03Z Told to end (SIGTERM), the service now cancels a resize under way before it goes: 0.05 s during a step with the real service, 0.08 s during a shrink in a root test. Its btrfs programs no longer take the signal themselves, so without this the unit's stop would have waited for them
  - The service killed outright (SIGKILL) during a step: the step ends by itself 0.9 s later, files whole, no kernel error. Committed, not pushed while the accounts run is going
- 2026-12-23T09:28Z All root tests of the crate on the last commit: 35 of 38 pass; the three, looked at one by one:
  - A shrink that ends its work just before it is stopped was taken for a stopped one, and left the folder at its small size: a fault, corrected (its result is now read)
  - The sign-out test's files could reach the end of the folder, so that there was nothing to cut: the test's own fault, corrected
  - A close with a held flush took 36 s against the test's limit of 30, on a machine busy with other work; no resize is in that path. Being repeated
- 2026-12-23T09:34Z The accounts run on the changed code (51290711559): every part passes but GB again, now with the reason. A step told to stop took 7.2 s on the VM's slow disk, and the person's writes filled the 2.4 GiB left meanwhile: told 'no space left' with 8.7 GiB free
  - So the room a step leaves is not enough by itself where the disk is slow: the stop waits for what the relocation has in memory, which grows with it. Next: reproduce it on a disk held to 200 MB/s, then limit how much the folder may have in memory during a step (the kernel's own setting for one file system)
- 2026-12-23T09:43Z FOUND, a second fault, in btrfs itself, and main has it too: after a shrink that was stopped or refused while the folder was being written to, btrfs can go on saying 'no space left' with room to spare (seen: 4.2 GiB free and unallocated, every write refused, still refused later). Its mark 'full' is set while the size is small and not taken back when the old size returns
  - Any growth of the folder clears it (a resize down and up by 1 MiB: writes accepted again). Until then the person's disk is 'full'; signing out and in clears it as well
  - Next: after every shrink that did not succeed on a folder that stays open, a small growth; and the test for it
- 2026-12-23T09:48Z OS coordinator: the second fault is on main, so its fix goes first, as a small branch of its own (base/full-mark), with both outside readings, ahead of the rest of this task
- 2026-12-23T09:54Z Coordinator's five points taken, the mark on main first. FIRST ANSWER: yes, main reaches it, and more easily than I wrote: NO writer is needed at the moment of the shrink
  - Trial outside the service (kernel 7.2, 7 GiB, filled with 2.75 GiB and partly emptied, one shrink to what is used plus 128 or 256 MiB): refused 6 of 6, and after each the file system refused new writes with 4.4 to 5.2 GiB unallocated, still 10 s later; a resize down and up by 1 MiB cleared it 6 of 6
  - So it is the shrink's own search for room that sets the mark. A refusal for room is the ordinary end of a shrink on main (its ladder is made for it)
  - Branch base/full-mark made from origin/main; which paths of main reach it comes next
- 2026-12-23T10:12Z The mark on main, question 1 (from main's code, and two root tests that fail on it):
  - It is set by the shrink's OWN refused try, nobody has to write. It goes when a chunk is removed or the folder grows; so a ladder that ends in an accepted size usually clears it, and it STAYS when the last tries are refused or cut short
  - Paths on main that leave a folder open after such a shrink: (a) another person's sign-in, an update's request for room, an account's creation: a donor is asked again until it gives nothing, so its last shrink is refused whole; (b) the 5 s pass, when a folder over its share cannot give; (c) any of these cut at its budget (10 s) or by a slow disk; (d) a sign-out whose shrink ran and whose close then failed; (e) a restart of the service during a shrink (adopt)
  - How likely: refusals are the ordinary end there (the ladder is made for them), so (a) with a partition that stays short is close to certain; with much room free it needs a cut at the right moment
  - Seen: refused twice and then out of its time, 6 GiB folder: 96 MiB written, then 'no space left' with 4,761 MiB in no chunk. A sign-out refused and taken back: refused with 65 MiB in no chunk (small folder)
  - My first two versions of the tests PASSED on main for a wrong reason (zeros, which the folders compress away); they now write random data
- 2026-12-23T10:12Z The mark, question 3:
  - Set by a shrink that succeeded: yes, by a refused try before the accepted one, when the accepted one only cuts the empty end and removes no chunk (read in the kernel's code, 7.2 and 7.4; not shown by a test). So the fix goes by 'any try was refused or cut short', not by how the shrink ended
  - Set by our own growth on a nearly full disk: no. The image's blocks are set aside first and a refusal stops it there; the kernel's growth itself clears the mark (btrfs_grow_device) and never sets it
- 2026-12-23T10:12Z The mark, the fix (branch base/full-mark, not pushed yet): each watched folder has a flag 'a try was refused'; after a shrink with it set, under the same lock, the folder grows by 1 MiB
  - Where it cannot grow (at its capacity, partition full): down 1 MiB and back, which takes nothing from the partition. One attempt for each such shrink, never repeated; if both are refused, one plain line in the journal, the size as it was, cleared by the next growth or sign-in
  - A sign-out taken back and a folder adopted after a restart: the flag is set and the next 5 s pass does it (no allocation under the user's lock, as review 6 asked)
  - With it: 4,856 MiB written, 1 MiB in no chunk at the refusal. Whole space and folder suites running now
- 2026-12-23T10:26Z base/full-mark pushed: ca9ded2a6 is the fix alone (space.rs only, two root tests), 763d398c6 the trigger line (take it out at the merge), run with [accounts]. READY FOR YOUR READING and the two outside ones
  - Local: space 31/31, folder 8/8, unit 120/120; both new tests fail on main's code
  - To read closely: `look_again` in space.rs. It takes 1 MiB of the partition even while an update holds room; that is inside the 64 MiB the hold keeps above what was asked
  - Now the slow disk, on base/signout-cut
- 2026-12-23T10:41Z Slow disk (200 MB/s), first measures on base/signout-cut. The limit on unwritten data (384 MiB on the folder's own file system) does NOT bound the stop
  - A shrink told to stop while its person writes ended after 1.81 and 0.51 s without the limit, 4.51 and 8.60 s with it (the last one ran to its end)
  - Likely cause, being checked: the folder's loop device is buffered, so what the folder has written sits in memory a second time, as the image's pages, which that limit does not cover
  - What the limit costs the person beside a shrink: nothing I can tell from the shrink itself. The SHRINK costs them: a save of 4 MiB with its sync takes 0.02 to 0.05 s (worst 0.13) alone, 0.12 to 1.1 s (worst 2.4 to 4.4) while a shrink runs on such a disk
- 2026-12-23T10:46Z OS coordinator: base/full-mark read whole at ca9ded2a6. Right but for one fault: a folder that refuses is asked again every 5 s, and each refusal would leave it 1 MiB larger (some 17 GiB a day, from the shared partition). Back to the agent, with the test that must show it; the outside readings follow on the corrected commit
- 2026-12-23T10:47Z Coordinator's reading of base/full-mark taken: right, a folder that refuses at every pass would grow by 1 MiB at every pass. Being corrected first, with the 20-pass test; the slow-disk experiment only finishes its rounds in the meantime
- 2026-12-23T11:31Z The correction for base/full-mark is written and its test does what was asked: 20 refused passes on ca9ded2a6 leave the folder 20 MiB larger with 20 lines; now 1 MiB larger, 1 MiB more on the partition, 0 lines, and the person writes to the last MiB (5,344)
  - Rule taken: the last act is always a growth. First refusal: one piece on, remembered. Later refusals: that same empty piece off and on again. Not 'on, then off': the person who was refused may take the new piece first, and moving their chunk away can be refused, which sets the mark again
  - Kernel's code (7.2, 7.4): a shrink over an empty end moves nothing and allocates no data or metadata chunk; the mark is only set where one is looked for
  - Whole suites running before the push; one test failed there before any code of mine ran (its stand-in program ended at once), to be repeated alone
  - Waiting on the build machine: load 71 from other jobs, the suite takes over 25 minutes instead of 12
- 2026-12-23T11:37Z base/full-mark pushed again: 35d51740b, the correction alone, run with [accounts] (run 51309100750 on the first version had ended green). READY for your reading and both outside ones
  - Local on this code: unit 120/120, space 31 of 32. The one that failed (an_unreaped_program_holds_the_close_until_it_ends) stopped before any code of this change: its stand-in dd on a suspended device ended at once. Passed on ca9ded2a6; being repeated alone. The folder suite is still running, on a machine at load 50
  - The longest under the space lock, now in the comment: four resizes of 10 s (the growth had 60 s by its own budget, now 10) and once the 20 s wait for a killed program. Usually some hundredths of a second
  - Known and left: each restart of the service with a folder open may add one piece once (it forgets the lent one)
- 2026-12-23T11:42Z The failed test alone: passed 3 of 3; the folder suite: 8 of 8. So base/full-mark is through locally. Run 51322698602 going
  - Now the slow-disk experiment again, with every stop falling into a shrink that moves data
- 2026-12-23T12:02Z Coordinator: base/full-mark read whole at 35d51740b, right as it stands. The last act after a refused shrink is always a growth; a folder that refuses at every pass gets one piece of 1 MiB and never a second. Both outside readings started; the run with [accounts] is going
