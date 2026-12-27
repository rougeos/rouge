---
id: T178
title: Account storage: hardening pass before the first release
status: in-progress
owner: t178-room
area: os
created: 2026-12-18
updated: 2026-12-27T18:37Z
blocked: Its landing is on main (a resize that has to stop is cancelled in the file system). Its agent works on the shut-down that hangs (T2027) first; the seven items that are left come after it.
---

## Goal

The account service's folder storage (D155, on main since 2026-12-18) was merged after six reviews with a list of findings left for later.

This task is that list, taken in one pass and reviewed by an outside harness before the first release, because a mistake here loses a user's data.

## Done when

- [x] Headroom for the outer file system's own bookkeeping is enforced, or shown by a longer experiment not to be needed
- [ ] A slow growth of one folder does not fail another user's sign-in with Busy
- [ ] Shutdown and a concurrent sign-in cannot interleave
- [ ] Space left set aside by an interrupted operation is found and given back
- [ ] A folder that an outside operation keeps from opening is retried, and the user is told why
- [ ] Free space is read again after a partial growth; a shrink that ran out of time says so; a commit that fails is not followed by a read of free space as if it had passed
- [ ] The user's folder is mounted noatime (asked by the file index, T144)
- [ ] Reviewed by an outside harness, merged, and checked on the lab machine

## Log

- 2026-12-18T09:08Z assigned: os coordinator
- 2026-12-18T12:53Z From T188: a folder whose data sits in many partly used 1 GiB chunks keeps them all when closed (a shrink does not pack chunks; a balance would, and the sign-out has no time for one).
  - To measure on a used folder, and to decide whether a bounded balance belongs somewhere (at sign-in after the mount, or in the background while open)
- 2026-12-24T23:04Z assigned: t1482-direct-io
- 2026-12-24T23:04Z Item 1 comes forward: the longer experiment was made beside T1482, and it says that the headroom is needed. What loses data does not wait. A design of one page comes first; the other items stay for the pass before the release.
- 2026-12-24T23:04Z started
- 2026-12-24T23:04Z Item 1 started: design first, no code (page in build/t178/design.md).
- 2026-12-24T23:32Z Item 1: the experiment is done by hand (small partition) and the design page is written (build/t178/design.md, not committed).
  - Proposed rule: a metadata chunk's room is left unallocated, asked before a folder grows or an update is let in; no repair after the fact.
  - Waiting for the coordinator's reading before any code.
- 2026-12-24T23:59Z Item 1 built, a commit of its own on base/direct-io, not pushed: the partition keeps a metadata chunk's room free; folders do not grow into it, and an update is let in beside it.
  - Read on a 200 GiB partition: a take-back of 2 to 3 GiB empties whole data chunks, returned 15 to 45 s later; the pass uses that.
  - 186 unit tests and all 65 root tests pass on the build machine; the two new root tests are red without the change. The image tests have not run with it.
- 2026-12-25T00:01Z The reading on a 200 GiB partition is done and the change is written; the coordinator read it whole.
  - An update still fits on a full disk, at every size of disk looked at. One rare case is refused until there is room.
  - Asked back: one line in place of two rules, nothing of it in a sign-in's or sign-out's own time, and the numbers a person is told must be the ones that were asked for.
- 2026-12-25T00:15Z The correction is committed (the room is kept above the reserve; only the manager's own pass takes back; the request's numbers include the room) and pushed with T1482 on base/direct-io. 186 unit tests and the 65 root tests pass before the merge; one root test failed once on the kernel log's line count and passed alone.
- 2026-12-25T00:17Z The pause in growth after a take-back is out, a local commit on base/direct-io, not pushed while the runs go: unit tests and the two root tests of T178 pass with it. It goes out with what the outside readings bring.
- 2026-12-25T00:28Z Item 1 gets a simpler form, after an outside reading (Gemini) and a check of its points against the code and the kernel's source.
  - The rule as built leaned on folders having free space to give back, and touched six places. The room for the partition's own metadata becomes a file the service sets aside, and gives up when the metadata needs it.
  - It is tried by hand first (a new partition, an aged one, full folders, during an update), then built.
  - It leaves T1482's branch for its own, base/metadata-room, so that T1482 does not wait for it.
- 2026-12-25T01:32Z The room as a file, tried by hand.
  - New partition: deleting the file gives all of it back, in about 30 s.
  - Made first and aged by updates and folders: the two copies come back at 64 and 200 GiB (8 runs of 8). At 40 GiB with 1.5 GiB it fails in most runs; with 2.5 GiB it held in 6 of 6.
  - Made a second time on an aged partition, only when its size is unallocated: that was so in 1 run of 12, so it serves once in practice.
  - Full folder at full writing speed, and during an update: not tried yet, waiting for the coordinator's reading.
- 2026-12-25T01:35Z The coordinator's ruling on the trial: the file is the form.
  - It holds 3 GiB on a disk of 50 GiB or more, and 2.5 GiB below.
  - It is given up late, when the kernel is about to need the room, and not at half full: in between ordinary data could take what it gave back.
  - While the metadata is short no folder grows. The higher line for folders goes; it cost people room and gave nothing back.
  - Next: the same path at full writing speed and during an update, then the build.
- 2026-12-25T01:36Z Ruling on the form received: the file is given up late, folders do not grow meanwhile, the folders' line stays the reserve.
  - One more trial by hand before the build: how fast the metadata can fill, how fast the room comes back, then the whole path with full folders and during an update.
- 2026-12-25T02:00Z Trial 3 so far.
  - Fastest the metadata filled: about 160 B a 4 KiB write into a new folder image, 4 MiB/s on the build machine's disk and 37 MiB/s with the disk in memory.
  - The room comes back in about 12 s with a sync every 3 s, 30 s with one sync.
  - 40 GiB, full folders: the whole path holds with the file. The other sizes, seeds and the update case are running.
- 2026-12-25T02:29Z Ruling changed after the trial of the whole path: the file that is given up late is dropped. Its room did not come back in time in every run.
  - New form, to be tried by hand first: the room is made once, while the disk still has space to give, as metadata of the partition itself, and nothing has to be given up or watched afterwards.
  - It costs less disk than the file: 1.5 GB more than today on disks up to 50 GB, 2 GB above.
- 2026-12-25T02:57Z New form, tried by hand: the partition's metadata is given its room once, at the start, and held.
  - On 40 and 64 GiB the room is made in under 25 s with about 2 GiB written, and stays through remounts and churn.
  - At 40 GiB, full folders, full-speed writes and an update: no write failed (2 seeds each). 64 and 200 GiB are running.
- 2026-12-25T04:00Z New form, by hand at 40, 64 and 200 GiB, 2 seeds, full folders with and without an update: 12 runs of 12, no write failed. The table is with the coordinator, before anything is built.
- 2026-12-25T04:01Z assigned: t178-room
- 2026-12-25T04:01Z The new form passes all twelve trials by hand: 40, 64 and 200 GiB, full disks, with and without an update running, two series each. It is built now.
  - The room is made once, as metadata of the partition itself, and stays. Nothing watches it and nothing is given up later.
  - How much, in all: 1.25 GiB on 40 GiB, 2 GiB on 64 GiB, 5 GiB on 1 TB. It is kept in two copies, so it takes twice that of the disk.
  - A small program of its own, run at the installation, and looked at again at each start before folders open.
- 2026-12-25T04:01Z Started on the program that gives the partition's metadata its room, on base/metadata-room.
- 2026-12-25T04:09Z Metadata room: program, unit and element written on base/metadata-room; unit tests pass, and a first run under the unit's rights made a 40 GiB partition's room. Next: the trials.
- 2026-12-25T04:37Z Metadata room: ten interrupted runs on 40 GiB each ended with the right total on the next start; sizes 16 GiB to 1 TB and a 100 MB/s disk measured (26 s at 40 and 64 GiB). The full-disk trials with the program are running.
- 2026-12-25T04:57Z Metadata room built on base/metadata-room, four signed commits, not pushed. The full-disk trials with the program pass at 40 GiB (2 seeds) and 64 GiB (1 seed), with and without an update. The image test (SV15) has not run yet. For the coordinator to read.
- 2026-12-25T04:59Z The program is read and accepted: 700 lines, one dependency, run at the installation and looked at again at each start.
  - All six trials on full disks pass with the program itself. Ten runs interrupted at random moments were all put right by the next one.
  - With the room there, a start loses a few milliseconds to it and nothing is written.
  - Four small changes come before it is merged, among them a limit of 2 minutes, so that it can never hold a start for long.
  - It then joins the pieces that land together (T1521).
- 2026-12-25T05:03Z Metadata room: the four changes asked for are committed; unit, root and service checks pass, and the 40 GiB full-disk trial passes again.
- 2026-12-25T05:05Z The four changes are read and merged into the joint branch (T1521), run 51729031165. The first outside reading starts.
- 2026-12-25T05:14Z First outside reading done (Gemini): ten points taken, five not. Most of them make the program smaller and faster.
  - A start gives it at most 60 seconds; what is left is made at the next start. An installation gives it all the time it needs.
  - The test on the running system now also restarts the computer and checks that the room is still there.
  - The repeat of the trials follows.
- 2026-12-25T06:01Z The full-disk trials took 81 GB of the Mac's disk at once. From now on one test disk at a time, deleted as soon as its figures are written down, and none is started that would leave the Mac under 130 GB free.
- 2026-12-25T06:13Z Metadata room, second round committed on base/metadata-room, not pushed: empty anchors, filler only while a chunk may be taken, a 60 s limit inside the program, test disks made with the room. Unit and root tests, 40 and 64 GiB full-disk trials, five kills and the churn trial pass. Image build and SV15 not yet run.
- 2026-12-25T06:14Z The second round is read and accepted: all ten points of the outside reading are in, the trials on full disks pass again, and test disks get their room when they are made.
  - One thing is still added: on a large, slow disk that did not get its room at the installation, the program would use its full minute at every start and get no further. It will notice that and not try again at a start.
  - After that it goes onto the joint branch (T1521).
- 2026-12-25T06:15Z Metadata room: a limited run that got nowhere is no longer tried at each start, and test GB makes the room for its grown disk in a start that is not timed. Committed on base/metadata-room, not pushed. Unit tests 14 of 14 and root tests 5 of 5 pass.
- 2026-12-25T06:16Z blocked: Its first item is finished. It lands after the second outside reading, which waits for the owner's answer in T1487. The other items keep their place before a first release.
- 2026-12-25T08:34Z Metadata room: the second reading's four points done, one commit on base/metadata-room, not pushed. Unit tests 16 of 16, root tests 5 of 5, service-check and its test pass. SV15 and test GB not yet run.
- 2026-12-25T08:35Z The repairs after the second reading are read and accepted (OS coordinator, 2026-12-25). They join the pieces' joint branch (T1521) after its run in progress; test GB there makes the room through the unit, inside its own limits.
- 2026-12-26T12:17Z Metadata room, second reading: both points repaired, unit tests 18 of 18. The real-disk checks are waiting for the shared build lock (other builds, over 10 minutes).
- 2026-12-26T12:47Z Metadata room: folding in the next reading. Still waiting on the shared build lock between steps (over 15 minutes each time, other builds).
- 2026-12-26T13:13Z Metadata room: the code is ready; checks still queued behind other builds on the shared lock (load about 50, more than 25 minutes for one step).
- 2026-12-26T13:31Z unblocked
- 2026-12-26T13:31Z The second outside reading is done. Its points are being repaired by this task's agent. Then the branch base/joint-1 gets its last full run and lands.
- 2026-12-26T13:35Z Metadata room: still queued for the shared build lock, over an hour now.
- 2026-12-26T13:46Z Metadata room: still queued for one of the two open build slots (over two and a half hours in all).
- 2026-12-26T13:49Z The coordinator has read the repairs of the second outside reading whole, before their commit, and accepts them. They are merged into the joint branch when the tests now queued have passed.
- 2026-12-26T13:52Z Metadata room: still waiting for a build slot (two open, many builds waiting by polling; over three hours in all). Nothing else is left to do but the checks.
- 2026-12-26T14:28Z Metadata room: both readings folded in, one commit on base/j1-room, not pushed. Unit tests 22 of 22, root tests 6 of 6, installer unit test and service-check pass; each repair taken out makes its test fail. Image build, SV15 and test GB not run.
- 2026-12-26T14:29Z The review's points are repaired and joined into the joint branch (68b4de609), read whole.
  - A start that wrote and gained nothing is recorded, and not repeated at every start of the same version. It is tried again when more is free.
  - The installer and the disk builder now stop, or say so, when the room could not be made in full.
  - 22 unit tests and 6 on a real disk pass. The first real run on the test PC comes with the joint branch's image.
- 2026-12-26T15:01Z The joint branch is in its last full run before the merge (51965011710), with every repair of the readings in it.
- 2026-12-26T16:41Z In the first joint branch. Its full run 51968231346 passed for this piece; the branch lands when the update tests, repeated after a correction of one test, are green (51975267137).
- 2026-12-26T17:36Z checked: Headroom for the outer file system's own bookkeeping is enforced, or shown by a longer experiment not to be needed
- 2026-12-26T17:36Z Item 1 is on main: the partition's own bookkeeping has its room and keeps it (SV15). The first run on a real disk with data comes with the test PC's next image.
- 2026-12-26T19:00Z First real run on the test PC. At its start the room was 1 of 5 GB: the signed-in account's file held the rest of the disk. After a sign-out gave the space back, a second run made all 5 GB within its ten seconds.
  - A disk that the installer writes gets its room at once; this one is older.
- 2026-12-26T20:40Z blocked: What is left here (fewer writes of the disk's own records at once, and the remaining points) touches the same files as T1557, which is being repaired. It goes on after that has landed.
- 2026-12-27T07:08Z unblocked
- 2026-12-27T07:08Z Goes on, with a new first item. In one of eleven test runs a person's folder turned read-only on a completely full disk in heavy use, and its last writes were lost.
  - The change under test has nothing to do with it, so main has the same fault. First the test has to show the system's own message, then the cause, then a proposal.
- 2026-12-27T07:11Z Started: a folder turned read-only once under a full disk in heavy use (accounts S-C, run 52062606156).
  - The test reported no kernel line. Likely why: it asked the journal, which stores nothing while the partition is full. Fixed in the test (reads the kernel's buffer, and proves it with a mark); local commit on base/room-ro, not pushed.
  - Next: repeat the case on hosted runners from a test-only branch.
- 2026-12-27T07:42Z Read-only folder under a full disk in heavy use: reproduced on a hosted runner, with the kernel's lines, and the cause found.
  - The test now reads the kernel's log itself; the journal had missed the mark in 2 of 3 runs.
  - Proposal for the coordinator written (not code). Nothing landed.
- 2026-12-27T07:49Z The cause of a folder that became read-only is found, and shown again on a hosted machine.
  - On a full disk in heavy use, making a person's folder smaller took longer than its time, and the service ended the running program with a signal. The file system took that for a fault of its own and went read-only.
  - The repair is being built: a shrink that has to stop is cancelled in the file system, no longer ended by a signal.
  - The test now reads the kernel's own lines, also while the disk is full.
  - It changes how folders shrink, so both outside readers see it before it lands.
- 2026-12-27T07:58Z Building the change on base/room-ro: a shrink that has to stop is cancelled in the file system, no longer ended by a signal (a folder could become read-only on a full disk in heavy use).
  - Upstream, looked up in general terms: the kernel repaired a neighbouring case in 2020 (44d354abf33e); the wait seen here is still there in master; no repair found. Reporting it is the owner's call.
- 2026-12-27T08:13Z The root tests stood still from 07:47Z to 08:13Z: they asked for a build slot from the Mac's side, where the lock cannot work, and would have waited for ever.
  - They start again inside the build machine. The lock now refuses such a call at once.
- 2026-12-27T08:28Z A shrink that has to stop is cancelled in the file system, no longer ended by a signal. A folder could become read-only on a full disk in heavy use.
  - base/room-ro pushed (4dbf3fab1), runs 52081457357 and 52081457322 going. All 75 root tests and 290 unit tests passed on the build machine.
  - Next: the repeats on hosted runners with the run's image. Not landed: two outside readings first.
- 2026-12-27T08:33Z Read whole: the cancel in place of the signal (4dbf3fab1). Accepted as it stands.
  - All 75 root tests and 290 unit tests pass; 24 of 24 cancelled shrinks leave the folder writable, at its size and whole.
  - Both outside readers are reading it. The repeats on hosted runners follow the image of its run.
- 2026-12-27T08:43Z Both outside readers have read the change. The cancel itself is right. How it is carried changes once:
  - Each resize runs in a small program of the service's own, which holds the folder and cancels the resize when it is told to stop, also when the service has died.
  - A few small points beside it. The repeats on hosted runners go on, since the kernel's side stays the same.
  - Next: one push, one short reading of the difference, then it lands.
- 2026-12-27T08:59Z The new test with a program writing beside the shrink hung: its writer was not stopped when the test's body ended. Found by the apps coordinator from the length of the job. The agent ends it, reads why the body ended, and gives each of these tests a limit.
- 2026-12-27T09:00Z Why that test's body ended: beside the writer, one shrink that was told to stop ended with "no room" and not with "cancelled". Read in the kernel's source by the coordinator: no fault of the cancel. The kernel forgets the request when a chunk ends, finds no room for the next, and gives the folder its old size back.
  - The service will read "no room" after its own stop like a cancel, so that nobody is told their disk is full when they are not.
  - The test checks the size and every file in that case too.
- 2026-12-27T09:17Z Each resize now runs in a small program of the service's own, which cancels it when it is told to stop; review points repaired. Committed on the work branch; all 78 root tests and 290 unit tests pass on the build machine. Image tests and repeats to come.
- 2026-12-27T09:27Z The new form is read whole and accepted: each resize runs in a small program of the service's own, which cancels it when it is told to stop.
  - An outside reader read the difference and found the design right; five small review points are being repaired.
  - The hosted repeats are dropped: 48 of 48 shrinks on the build machine ended rightly, and the image tests now end the service during a shrink.
  - One push follows, with the accounts' tests; it lands by itself, before the joint branch.
- 2026-12-27T09:32Z Pushed the work branch: each resize runs in a small program of the service's own; review points repaired. Waiting for the image tests.
- 2026-12-27T09:34Z The five review points are repaired (5c05266ba), read and accepted; no further reading.
  - Run 52088590563 holds the accounts' tests, one of which ends the service during a shrink.
  - The join with main is made (base/room-ro-land, b01e0384c, clean merge, all local checks pass). Its full run starts once main's image is saved, and is the one it lands on.
- 2026-12-27T09:57Z The landing run is 52091337789 on base/room-ro-land (b01e0384c, the repair joined with main): a full one. Read to its end, it lands by itself.
- 2026-12-27T10:32Z Image tests of the pushed head: the new case (the service ended during a shrink) passes, and so does Part C. GB3, GB4 and GB6 are red because the test still looked for the old process name; a one-line repair is committed on the work branch, not pushed.
- 2026-12-27T10:41Z The branch's run 52088590563: S-C-died, S-C and GB9 pass. GB3, GB4 and GB6 red by the test, which looked for the old program's name; repaired, and that part runs alone on the landing run's image (52096122239).
- 2026-12-27T10:56Z Part GB alone on the landing run's image (52096122239): GB1 to GB9 pass, and every interruption (sign-in, restart, kill, three power cuts, a switch-off) met a resize under way, with all files whole and the scrubs clean.
  - The landing run 52091337789: 536 pass, and only GB3, GB4 and GB6 were red, by the test that is repaired since. It lands when the repeats of T2027 have shown that the hanging shut-down is not its doing.
- 2026-12-27T11:12Z Lands on main: a resize that has to stop is cancelled in the file system and no longer ended by a signal. The landing run and part GB's own run are read. The shut-down that hung once (T2027) came back in none of six repeats; it is not proven to be another cause, and the search goes on there.
- 2026-12-27T12:52Z blocked: Its landing is on main (a resize that has to stop is cancelled in the file system). Its agent works on the shut-down that hangs (T2027) first; the seven items that are left come after it.
- 2026-12-27T13:34Z A fault in this task's own test, found and repaired (on the eleventh joint branch, 27 December 2026).
  - The test ends the service during a shrink, up to five times until one hits. A second try measured the free space with the first try's 1 GiB file still there, asked for a piece of 0 bytes, and stopped with its own file gone.
  - It showed for the first time in run 52114071232: the first shrink had ended by itself, for want of room, before the service was ended.
  - Nothing was lost: the file was the test's own, and it had deleted it.
  - Now each try begins with an empty folder, and data that cannot be written is said plainly.
- 2026-12-27T16:10Z S-C-died, red on run 52126695458 with nothing tried: in all five tries the shrink was refused for room before the kill came (the folder had not shrunk; on that machine it was small, so little was free below the data).
  - Prepared on base/shrink-died, not pushed or run yet (after the twelfth is on main):
  - the data is sized by the folder, so the file system does not refuse the shrink;
  - the folder's reads are slowed until the service is ended, and it is ended when the resizer and the file system both say a shrink runs;
  - a run in which no shrink was cancelled reports unjudged (not tried), neither pass nor fail.
- 2026-12-27T17:13Z Root test a_request_does_not_wait_for_a_resize_that_nobody_waits_for, red on main (52137629692), base/desktop-41 and base/log-and-session (same test, 3 of 16 finished runs since the resize program landed): the test was too narrow, not the service.
  - A creation takes room back from the folder; the pass it had stopped then grows the folder by a piece, which rightly ends the mark, and the test asked for the mark afterwards.
  - Shown on the build machine: a growth forced there fails the old test with the same message; the new one passes.
  - The new test still fails if a stopped shrink is counted as refused, and if it leaves no mark (both shown).
  - 19 of 20 passed there; the other run lost the new folder's device node in the test's own setup (seen once, not looked into).
  - Committed on base/shrink-died (4fc65eabf). Twenty repeats on the runner: run 52143262404, from a test-only branch.
- 2026-12-27T17:27Z S-C-died with the new try, run 52138067777: the shrink was caught at the first try (cancelled, 0.16 s after the service ended), the folder writable and whole.
  - The limit on the folder's reads did not take and is removed again (613aba116): the catch comes from the data sized by the folder and from the file system saying a resize runs.
  - On a much faster machine a run can still end unjudged (not tried).
- 2026-12-27T17:41Z Run 52143262404: the corrected root test passed 20 of 20 on the runner, and the whole accounts-root run is green (55 tests in the main part).
- 2026-12-27T18:37Z Lands with the thirteenth joint branch. Its full run, 52138384319, is green: 63 jobs, 407 tests, 402 passed and 5 that only record. The test of a shrink that has to stop is steadier with it.
