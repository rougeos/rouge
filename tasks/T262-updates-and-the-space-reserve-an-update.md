---
id: T262
title: Updates and the space reserve: an update asks the account service for the room it needs
status: in-progress
owner: coordinator
area: os
created: 2026-12-19
updated: 2026-12-21T23:55Z
---

## Goal

An update always finds the room it needs on the disk.

Found on 2026-12-19 (T214's measurement, after the update test went red on a branch that added 49 MB to the image):
- the account service gives a signed-in person's folder all the free space above the system reserve (D155),
- the reserve is the smaller of 4 GiB and an eighth of the partition,
- and bootc refuses to stage an update unless the whole compressed image's size is free (2.0 GB today, although an update of a few files fetches 45 MB).

So on a 16 GiB disk every update is refused once someone is signed in, and on any disk every update will be refused the day the compressed image passes 4 GB.

D155 already says a system update that needs more than the reserve gets it when the service takes space back; nothing asks the service to.

## Done when

- [x] Before an update is staged, the room it needs is asked of the account service, which takes it back from open folders (D155), and the update goes on;
  - a test: a 16 GiB disk with a person signed in updates
- [ ] The reserve has a floor that follows what an update of the running image needs, so that a small update needs no taking back; the rule and its numbers are in spec 31
- [ ] What bootc requires against what it fetches is written down with the measurement, and whether asking only for what it will fetch is something to raise upstream is put to the owner (we do not file it ourselves)
- [x] The update test's disk goes back to a size chosen for a reason, and each update case's free space before the update is in its evidence

## Log

- 2026-12-21T00:51Z Coordinator: measured in the desktop's run 50492398636 on the 24G disk: the TEST image is 1.87 GiB compressed;
  - the smallest free space right before an update is 2.87 GiB (the F cases, with the test account signed in), against 16.8 to 17.3 GiB in the cases with nobody signed in.
  - So about 1 GiB of image growth is left before updates are refused on that disk
- 2026-12-21T09:46Z started
- 2026-12-21T09:46Z Coordinator: started, with the delivery agent. Shape asked for: one update command of ours (the one T265 extends) whose first steps are to compute what the updater will refuse without and to ask the account service for that room; a root-only method on the account service that takes space back from open folders; the reserve's floor proposed with measurements. First thing to measure before anything is built on it: whether a mounted folder can be made smaller while its owner is signed in, at what cost, and what a power cut in the middle leaves. Branch base/update-room
- 2026-12-21T09:51Z Delivery agent: plan, on branch base/update-room (worktree build/worktrees/update-room, from origin/main 43875937).
  - What bootc refuses without (read at our pin, v1.17.6, bootc_composefs/update.rs do_upgrade then deploy.rs check_disk_space_composefs): statvfs of the composefs objects folder, f_bavail times f_bsize, must be at least the sum of the sizes of every layer in the target's manifest (compressed, all layers, those already on the disk included; no minimum kept free). What it then writes is only the objects it does not hold yet, uncompressed.
  - The command: rouge-update, in /usr/bin, Python, in the product image (python3 is there: machine-secret uses it). Its steps are a list that T265 can add to: find what the update needs (the target manifest through skopeo inspect, the same sum bootc makes, plus a margin), get that room (the account service), hand over to bootc upgrade. A unit and a timer of ours call it; install.md's update step becomes rouge-update.
  - The service method: one op, room, root only (the socket is already 0600 in a 0700 folder; the op also reads SO_PEERCRED and refuses any caller that is not user 0). It holds a floor of free space for as long as the caller keeps its connection open (the reply first, then the service waits for the caller to close; a ceiling bounds it): every plan uses max(reserve, the floor) while held, so the open folders give back down to it now and do not grow into it during the fetch. Nothing written to disk; a restart of the service drops the floor. When the folders cannot give enough (they hold that much data) it says so with the numbers and nothing is held.
  - Measured first, before any of this is built: in a VM on the Mac, main's published aarch64 disk on a 16 GiB disk, a person signed in and writing, the folder shrunk under them (the service already does this to keep its reserve): the time, what the writer sees, and a power cut in the middle of a shrink that moves chunks (the files' checksums, the folder's check, the partition's space after).
- 2026-12-21T10:05Z Failing form seen on main's image, before anything is built (2026-12-21 10:05 UTC):
  - main's aarch64 TEST image of base run 50765496408 (d3345665), in a VM on the Mac on a 16 GiB disk (mac-vm make --size 16G), dev signed in, its folder open at 8.38 GB.
  - Partition 16,104,030,208 B; free 2,003,558,400 B against a reserve of 2,012,217,344 B (an eighth): everything above the reserve is the folder's.
  - bootc switch ghcr.io/rougeos/rouge-dev:latest: 'Insufficient free space for ghcr.io/rougeos/rouge-dev:latest (available: 2.0 GB required: 2.1 GB)', exit 1, after 1.3 s, nothing fetched.
  - The 2.1 GB is the sum of the 103 layer sizes of the target's arm64 manifest (skopeo inspect: 2,137,320,344 B), as read in bootc's source.
- 2026-12-21T10:09Z Measured (1 of 2): a signed-in person's folder shrunk while they write. VM on the Mac (main's aarch64 TEST image, 16 GiB disk), dev signed in, folder 7991 MiB holding 2 GiB of data in its later chunks (5 files of 1 GiB written, the first three deleted).
  - A writer as dev: 16 MiB files of random data, each written then fsync'd, its sha256 logged (fsync'd), one every 0.5 s.
  - The reserve eaten three times by 1.5 GiB (a file allocated on the partition, outside the folders): the service's loop took it back each time, as built today.
  - Shrinks: 7991 to 6434 MiB in 1.95 s, 6434 to 4884 MiB in 2.48 s, 4884 to 3346 MiB in 0.73 s.
  - What the writer saw: no error during any shrink; a write took at most 0.47 s, during the first shrink (median 0.03 s).
  - After the third shrink the folder had 278 MB free and the writer filled it: 37 plain 'No space left on device' at write(), from 10 s after the last shrink, none before.
  - All 70 files written read back identical; scrub of the folder clean; no btrfs or loop error in the kernel log; rule_gap 0.
  - Next: a power cut in the middle of a shrink that moves data.
- 2026-12-21T10:17Z Measured (2 of 2): a power cut in the middle of a take-back. Same VM; before each round the folder back to about 7.9 GiB holding 2 GiB in its highest chunks, a writer as dev (16 MiB files, fsync'd, one every 0.3 s), then 1.9 GiB of the reserve eaten so that the service shrinks the folder; QEMU killed through its monitor (quit: what the guest had not flushed may be lost) a set time after the shrink's btrfs program appeared.
  - Round 1, cut 0.5 s into the shrink (it was relocating): after the restart the folder's file system was at its old size (8336179200 B: the shrink was not committed), its image still allocated in full; the sign-in opened it, and the service's loop shrank it again 7 s after start (7950 to 6073 MiB in 2.72 s, relocating two block groups) and gave the space back.
  - Rounds 2 and 3, cut 1.2 s and 2.0 s in: the shrink had already completed and its tail been punched before the cut; the folder came back at its new size.
  - Every round: the two 1 GiB files and every file the writer had logged as written read back identical (9, 14 and 23 files), scrub clean, device error counters 0, rule_gap 0, what the open folder holds on the partition equal to its image (no leak).
  - Not caught: a cut between the shrink's commit and its punch (the window is milliseconds); by the design it leaves the tail allocated until the next shrink, as round 1 left the whole image.
  - So: a folder can be made smaller while its owner is signed in and writing, at about 1 to 3 s per 1.5 to 2 GiB here, with writes delayed to at most 0.5 s and none refused, and a cut in the middle leaves it consistent at one size or the other. Building on it.
- 2026-12-21T10:18Z Measured: what bootc requires against what it fetches and writes (same VM, dev signed out so that the update could pass; bootc switch from main's image of run 50765496408, sealed with the VM's own throwaway keys, to ghcr.io/rougeos/rouge-dev:latest, which differs from it in its two sealed layers).
  - Required by bootc's check: 2,137,320,344 B free (the sum of all 103 layers of the target's arm64 manifest, compressed).
  - Fetched: 213,588,781 B received on the VM's network card, in 14 s.
  - Written on the partition: 484,589,568 B (df used before and after, each after a sync); of it 423,029,101 B in /sysroot/composefs (du). Plus the new UKI on the ESP, which is a separate partition.
  - So it asks for 4.4 times what it writes here. The other way round for an update that changes everything: the image's store takes about 4.4 GB on disk (/sysroot/composefs before the update: 4,407,570,921 B) against 2.1 GB compressed, so the check does not even cover a full update; the reserve and the take-back carry that.
  - For the owner (third Done-when item): asking bootc to check only what it will fetch, or what it will write, is an upstream question; nothing filed.
- 2026-12-21T10:23Z Built (not pushed yet): the room request in the account service, tried in the VM with the service binary of the branch put over the image's (a bind mount, the VM only).
  - room 3,500,000,000 B with dev signed in (folder 7520 MiB, 2.7 GB of files): answered in 0.02 s, the folder shrunk to 6061 MiB, the partition at 3,564,220,416 B free; held 20 s, nothing grew into it.
  - What the person sees: their folder's free space went from 5.18 GB to 3.65 GB while the floor was held, and was back (7540 MiB, 5.20 GB free) 4 s after the connection closed (the service's next tick).
  - room 14,000,000,000 B: refused at once, nothing held: 'NoRoom: ... the partition has 2016522240 free, and the open folders can give back 4391436288 while each keeps 804257792 free'.
  - As dev: the socket refuses the connection (Permission denied); the request also checks the caller's user ID from the socket (SO_PEERCRED) and takes only 0.
  - Headroom for the coordinator's point: a take-back for an update leaves each folder at least min(5 % of the partition, 2 GiB) free, and never less than min_free (256 MiB): the 'warning' level of spec 31 section 3, so an update never puts a signed-in person into a warning. 804 MB on the 16 GiB disk. While a floor is held, the loop's own take-backs keep that headroom too.
  - Unit tests: room_for_an_update_leaves_each_folder_its_headroom, a_held_floor_is_kept_from_the_folders_until_it_is_dropped (cargo test on the build machine, pass).
  - Next: rouge-update, its unit and timer, the guide, then the update tests at 16 GiB.
- 2026-12-21T10:26Z rouge-update tried end to end in the VM (the branch's service binary and command put over the image's): booted on rouge-dev:latest, 16 GiB disk, dev signed in, 2,037,493,760 B free.
  - First the failing form again on this state: bootc switch to rouge-dev:304bb097...-aarch64 refused, 'available: 2.0 GB required: 2.1 GB'.
  - Then rouge-update --to the same image: it asked for 2,405,758,683 B (2,137,323,227 for the layers, 256 MiB kept above); the service took 415 MiB back from dev's folder (7520 to 7105 MiB) and answered; bootc staged the image (digest sha256:ee57dd51...), exit 0, 14 s in all.
  - During the fetch the loop took 271 MiB more as bootc wrote (7105 to 6834 MiB); the floor was released when the command ended, and the folder grew back within a second (to 7070 MiB: the new version's files now take their part of the disk).
  - dev's free space during: 4.74 then 4.46 GB, against 5.18 GB before; after: 4.70 GB.
- 2026-12-21T10:29Z Pushed base/update-room at 7ef9b5a4: rouge-update (os/files/update, element rouge/update.bst in the product), the room request (os/accounts), the update test's disk at 16 GiB with R1 to R3 in part MS (--room ours,kernel,kernel), I2 and lab/update.sh through rouge-update, the install guide's section 7. Waiting for its base run (ends by 65 minutes, then one question to the coordinator).
- 2026-12-21T10:40Z Run 50780653104 failed in 7 min: the product image's account service (built without the test hook) did not compile (Duration imported only with the test hook in own.rs). Fixed in 0b35dc61, checked by building the service three ways on the build machine (product, test hook, homed). Run 50782347336 started; waited for with an end of 65 minutes.
- 2026-12-21T11:06Z Run 50782347336: both images built; lint (x86_64) failed on one thing: the service check's list of names the base uses did not cover rouge-update.service and .timer. Fixed in a local commit (os/files/services/users: reserved rouge-update); not pushed until the run's tests end, so as not to cancel them.
- 2026-12-21T11:30Z Run 50782347336 (0b35dc61), 50.7 min: everything passed but the two lints (the reserved name, fixed) and R3; on the 16 GiB disk:
  - R1 pass: dev signed in, 2,004,983,808 B free; bootc switch alone refused ('available: 2.0 GB required: 2.0 GB'); rouge-update --to ours asked 2,280,373,265 B, took 328 MiB back from dev's folder (8084 to 7756 MiB), staged the layout's digest in 3 s, which ran after the restart; 15 s after, nothing held and the folder grown again.
  - R2 pass: dev's files leave 810 MB free in the folder; rouge-update exits 3 with 'There is not enough free space on this computer for the update. It needs 2.3 GB free. With the files of the person signed in (7.7 GB), only 2.0 GB can be made free. Delete files ...'; nothing staged or held, folder unchanged, 38,914 B received.
  - F-hang and F-noroot pass with lab/update.sh going through rouge-update (dev signed in, 2.00 GB free before each, 328 MiB taken back).
  - S, M and I pass on the 16 GiB disk (I2 through rouge-update).
  - R3 fail: no cut made, because the take-back did not move any data (the folder's data lay below the new end), so it lasted milliseconds and the watch did not see it. Now the data is written at the top of the folder (a file allocated below it, then deleted), as in the Mac measurement. Pushed with the lint fix: 7c26a995.
- 2026-12-21T12:17Z Run 50791044970 (7c26a995) green, 44.8 min, every job. On the 16 GiB disk with dev signed in:
  - R1, R2, F-hang, F-noroot, I2 pass as in the run before.
  - R3 pass: dev's folder held 1 GiB at its top; the power was cut 0.3 s after the take-back's resize was seen; after the restart dev was signed in, the folder at its old size (8,478,785,536 B: the shrink was not committed), the data read back identical, scrub found no errors, rule_gap 0, nothing held, nothing staged; rouge-update then took 337 MiB back (8086 to 7749 MiB) and staged the layout's digest.
  - Each update case's free space on the root before the update is in its evidence (2.00 to 2.08 GB on this disk).
  - Docs commit cc48faa5 ([skip ci]: the R tests and I2 in install.md) pushed after the run.
- 2026-12-21T12:18Z checked: Before an update is staged, the room it needs is asked of the account service, which takes it back from open folders (D155), and the update goes on;
- 2026-12-21T12:18Z checked: The update test's disk goes back to a size chosen for a reason, and each update case's free space before the update is in its evidence
- 2026-12-21T12:18Z Proposed to the coordinator (second Done-when item, not built): the reserve's floor.
  - Rule: reserve = max(min(4 GiB, P/8), min(N, P/4)), where P is the partition and N is the need rouge-update last computed for an image it staged (its layers plus 256 MiB), kept by rouge-update in one root-owned file.
  - 16 GiB disk: the reserve goes from 2.01 GB to 2.28 GB (N for today's x86_64 TEST image). The folder gives up 0.27 GB for good, and an update of the same size needs no take-back.
  - 24 GiB disk (rouge-install's minimum, partition 23 GiB): P/8 is 3.09 GB, above N (2.28 GB x86_64 TEST, 2.41 GB arm64 dev), so nothing changes.
  - 32 GiB and up: the 4 GiB cap (4.29 GB) holds until the compressed image passes about 4.0 GB; from then the floor follows the image.
  - It needs the one small piece of state the room request avoided; the other choice is no floor, relying on the take-back, which was measured at 3 s and 330 MiB moved on this disk.
  - Done-when items 1 and 4 checked: R1 and every update case's free space before the update, run 50791044970.
- 2026-12-21T12:22Z Coordinator: the agent's report and run 50791044970 (7c26a995, green, 44.8 min) taken in; the service's diff and rouge-update read line by line.
  - Sound as far as I read: one thread per connection, so a held request blocks nothing else; the hold is in memory only and dropped with the connection; root is read from the socket; every plan that gives folders space uses the held floor.
  - My points for the fix round, with the outside readings': (1) a folder that is busy for a moment counts as giving nothing, and the person is then told to delete files: that must be 'busy, try again', retried by rouge-update; (2) bootc's check is the compressed sum, but a full image change writes about twice that: what a person sees when the partition runs out during the fetch is bootc's raw error, which goes to T265 with the other failures of the updater; (3) --to IMAGE reaches bootc without a '--'.
  - Both outside readings started (the service's diff, space.rs whole, serve_one, rouge-update), from an empty folder outside the repository, the project's name replaced; their first lines read: no instructions file loaded, the scratch folder as working folder.
  - The reserve's floor (item 2): my ruling is no floor. The take-back took 3 s and moved 330 MiB, a floor would cost a file that the update command writes and one more rule in the reserve, and it helps only disks under 24 GiB. Item 2 is closed as not needed in that form; spec 31 says so
- 2026-12-21T12:30Z Coordinator: both outside readings are in (round 1), and my rulings are written for the agent.
  - Both confirm that a shrink cannot take a folder below its data, that a killed caller releases its hold at once, that the caller check is right, and that machines that never update see no change.
  - The faults that matter: rouge-update asks for room before it knows there is an update (on an up-to-date machine every check shrinks and regrows the folder, and a full folder is told 'not enough space for the update' with no update); a full folder is refused sign-in while a hold lasts; the loop restores the held floor as bootc writes and moves a person's data again and again; with two people the take-back equalises and shrinks one far more than needed; busy is reported as 'delete files'.
  - The design is made smaller to answer several at once: a hold makes the room once and then only stops folders growing; account operations come before an update.
  - Fifteen fixes, each with its check first; five points left out with the reason. The second reader's harness cut most of rouge-update out of its prompt, so that file was read in full by the first reader and by me only.
  - One loss, mine to prevent: another agent of mine emptied the session's shared scratch folder at the end of its work, which removed the second reader's output; its findings were already read and are carried in the rulings
- 2026-12-21T12:32Z Fix round 1 started (the coordinator's rulings: the smaller design, F1 to F15; no floor on the reserve).
  - origin/main merged into the branch (1668d84e): base.yml keeps main's paths and concurrency lines with this branch's name; updates.py keeps main's power-cut part P beside R.
  - Way of working: each F gets its check first, seen to fail on the branch as it is, then the fix; the check for each F is named in this log.
- 2026-12-21T12:36Z F1, seen failing on the branch as it is (VM on the Mac, 16 GiB disk, dev signed in, the branch's service and command put over the image's):
  - rouge-update --to the very image the machine runs (ghcr.io/rougeos/rouge-dev:304bb097...-aarch64): it asked for 2,405,758,683 B, took dev's folder from 7106 to 6692 MiB, then bootc said 'Image specification is unchanged.', exit 0.
  - So every check on an up-to-date machine shrinks a signed-in person's folder.
  - Also read there: skopeo inspect's Digest is the index's digest for a multi-architecture tag (rouge-dev:latest: 179e581e... against the arm64 entry 04b32110...); for a single-manifest tag it is the manifest's own (ee57dd51..., what bootc status shows booted). So the fix reads the raw manifest and picks this machine's entry.
  - bootc switch accepts -- before IMAGE ('bootc switch -- -x' fails on the reference, not on the arguments): F13 passes --.
  - F8, measured (same VM, before any change): dev's folder with 2 GiB of random data written at its top (a file allocated below it, then deleted), a room request for the partition's free space plus 2 GiB: answered in 2.37 s, the folder 7118 to 5006 MiB in one shrink of 2.36 s.
  - Earlier on this VM: 1.5 GiB in 0.73 to 2.48 s.
  - So the room request gets one deadline of 25 s for its whole take-back (each shrink gets what is left of it), 5 s under the 30 s a sign-in waits for the space lock: a sign-in during a take-back waits and goes on; a take-back that reaches the deadline answers Busy, keeping what it took, and rouge-update asks again.
- 2026-12-21T12:39Z F3, seen failing on the branch as it is (same VM): a second account r4, its folder filled to 2 MB free and signed out (the sign-out could not shrink it: the folder stays at 2548 MiB with 2 MB free).
  - Then a room request for everything the open folders could give (less 192 MiB) held open, and r4 signed in during the hold.
  - r4 signed in after 1.5 s with 204 MB free (level urgent), less than min_free (256 MiB), and could not grow while the hold lasted: the growth it needed was counted against the floor (F3 b). dev's folder was shrunk once more for it (3112 to 2984 MiB).
  - r4 could delete a file; after the release both folders grew (1.30 GB free each).
  - (a), a refusal NoDiskSpace, needs a folder under 32 MiB free after the take-back; with no slack left in the hold it is the same code path.
- 2026-12-21T12:52Z F1 to F15: the checks written first and seen to fail on the branch as it is, then the fixes (local, not pushed).
  - Rust unit checks, one per finding (space.rs and own.rs): f2_while_held_the_loop_does_not_chase_the_updates_writes, f3_a_sign_in_during_a_hold_gets_what_it_needs, f4_a_plan_reads_the_holds_once, f5_the_take_back_only_shrinks_and_only_what_is_needed, f6_rounding_does_not_refuse_room_that_exists, f7_busy_and_failed_are_not_a_shortage, f9_a_shrink_keeps_the_headroom_of_what_was_written_since, f10_the_headroom_is_out_of_warning, f11_free_exactly_at_the_need_is_taken_back_a_little_more, f15_a_hold_ends_at_its_ceiling_whatever_its_connection (space), f15_a_caller_that_sends_while_holding_is_released_at_once (own).
  - Against the branch's behaviour (the new functions given the old bodies): 10 of 11 failed; f4 passed, as expected: the fault was two reads of the holds inside one function, which no check can catch without a pause point between them, not worth building; the fix removes the second read (one Floor per plan).
  - After the fixes: 21 of 21 (cargo test on the build machine, space and own), and the service builds three ways (product, test hook, homed).
  - rouge-update self-test: 42 new checks (F1, F7, F12, F13, F14), all failing against the branch's command (missing functions, the old answer format, a fake account service on a socket in a temporary folder); after the fixes 0 failed.
  - F8 has no unit check: its check is the measurement logged above and the deadline.
  - F1, F2 and F3 seen passing in the VM with the fixed service and command:
  - F1: rouge-update --to the image the machine runs: 'This computer already runs this version (sha256:ee57dd51...)', exit 0, no room request in the service's log, dev's folder unchanged (4783603712 B before and after). After staging, the same command says it is already staged, exit 0, no request.
  - The index case: rouge-update --to ghcr.io/rougeos/rouge-dev:latest (an index) resolved this machine's entry, sha256:04b32110..., and bootc staged exactly that digest: bootc records the platform manifest's digest, which is what F1 compares.
  - F2: during that update the folder was taken back once (7130 to 6640 MiB, 0.02 s), then grew by 115 MiB that the take-back had made above the floor, and was not shrunk again while bootc wrote (before the fix: 271 MiB more taken during the fetch); 4 s after the release it was back at 7126 MiB.
  - F3: r4's folder full (6.7 MB free), a hold in place, dev's folder already under its headroom: r4 signed in, the space it needed taken from dev down to min_free ('dev: 2651 -> 2544 MiB (for what r4's folder needs)'), 147 MB free, and r4 deleted a file.
  - F3, what it does not reach: r4 got 147 MB, not min_free (256 MiB), because a sign-in reads its folder's free space from the superblock, which said more than statfs did. That estimate is the first reader's finding 3, older than this change, left to its own task by the rulings.
  - F13: rouge-update --to '' is a usage error (exit 2).
- 2026-12-21T12:54Z Round 1 pushed: 513b5698 (the fixes, R1 checking F1 and F2, a new R4 for F3, install.md), then origin/main merged (ab497115, naming [updates] [accounts] [lint]: a selective run). Run 50805086923; waited for with an end of 65 minutes.
- 2026-12-21T13:41Z Run 50805086923: the x86_64 image took about 46 minutes (13:00 to about 13:40 in its build step; 17 to 22 minutes in this branch's earlier runs), so the tests started at 13:40 and end after the 65-minute mark (13:59).
  - The wait goes on to the tests' end (about 14:05); the cause of the slow build is to be read from the job's log once the run ends.
- 2026-12-21T13:59Z Why run 50805086923's x86_64 image took 45 minutes (read from its job log): bootc.bst was built again, 20 minutes, twice the usual image.
  - The 'own elements' cache entry restored was own-x86_64-rouge-own-10e594cd (by prefix), which did not hold bootc as main patched it for T270 (e7d151f4, merged in with origin/main).
  - So the first run of a branch after merging a main that changed bootc pays for bootc once; the next run of this branch should restore its own entry.
  - Not mine to change; noted for the coordinator's list of bottlenecks.
- 2026-12-21T14:06Z Run 50805086923 (selective: updates, accounts, lint; x86_64) passed, 70.8 min, 45 of them the image (bootc rebuilt, logged above).
  - R1 pass: rouge-update staged ours (taken back dev 8084 to 7728 MiB once); the folder's four samples while held were all 7728 MiB, never shrunk again (F2); after the restart, rouge-update with nothing new: 'This computer already runs this version', RC 0, no room asked, dev's folder 8293187584 B before and after (F1).
  - R2 and R3 pass as before.
  - R4 pass (F3): r4's folder full (6.7 MB free) and signed out; a hold from the guest of 5.12 GB (dev taken back 4065 to 1072 MiB); r4 signed in during it in 1.3 s, 224 MB free, taking 'dev: 1150 -> 888 MiB'; deleted a file; the hold released.
  - R4 printed the test account's recovery key from create (a throwaway VM's): now filtered out, 750cb441.
  - Final push for the merge: origin/main merged again (08835a9f), no job named, so a full run.
- 2026-12-21T14:55Z Full run 50818047838 at 08835a9f (no job named) passed every job in 48.5 min: image x86_64 21.8 min (its own cache entry this time), aarch64 44.0, lint both, integrity 7 groups, accounts 4 parts, updates F, I, MS, P.
  - R1 to R4 pass; R4's log no longer holds a recovery key.
  - Round 1 is ready for the coordinator's review and the two outside reviews. The spec 31 and D155 text is proposed in the report, not written.
- 2026-12-21T14:58Z Coordinator: fix round 1 read. Full run 50818047838 (08835a9f, no job named) green, every job, 48.5 min; R1 to R4 in it.
  - My own reading of the service side as it stands (the holds and the floor, the take-back, the room request, the rebalance pass, a sign-in's first half): the rules hold as far as I can follow them. A shrink's target is raised to the folder's data plus what it keeps, read just before the shrink; between the reserve and a held floor nothing is given or taken; a refused request drops its hold.
  - The agent's extension of F3 read: a sign-in during a hold that the reserve cannot serve takes what it needs from the other open folders down to min_free, shrinks only. Accepted in principle: account operations come first. Its cost: another signed-in person can be brought into the warning level by a full folder's sign-in during an update.
  - One small fault of my own finding: in the room request a failed read of the partition's free space counts as 0 free, so the take-back asks every folder for all it can give and the verdict reads NoRoom or Busy where it is a storage error. To fix with the readings' findings.
  - Confirmation readings started with both outside harnesses, from empty folders holding only their prompts: the service side and the update command each to the security reader (two prompts of 70 and 34 KB, so that nothing is cut this time), both together to the correctness reader
- 2026-12-21T15:07Z Review round 2 started: rulings G1 to G3, H1 to H5, U1 to U5 read with the three readings. origin/main merged first (96f30a63).
- 2026-12-21T15:07Z Coordinator: the confirmation readings of round 1's result are back (both harnesses; the update command read in full by the security reader this time, nothing cut). The first reader again said it did no search for ways in; not worked around.
  - What they confirm: only root can ask for room (the kernel's record of the caller); a hold is dropped on every error and on a killed caller; nothing typed or served by a registry reaches a shell; commands run by full path with fixed arguments; the punch comes only after the resize is committed and read back.
  - What they found, checked by me in the source for three of them: the room request waits for folders' locks while it holds the space lock, against the lock rule in the same file, so a sign-in can wait past its 30 s and be refused; while a hold lasts every folder keeps the larger headroom, which refuses an account's creation and stops the reserve's recovery; a full folder's sign-in can be refused with NO hold when the plan drops the move as too small (older than this branch); errors of storage reported as no room; a person writing during a shrink can end under what was to be kept; the staging command has no end, and bootc outlives a killed update command.
  - Second round, so the form was questioned before a third: the piece is needed (without a hold the next tick gives the space back), but it carried special cases the rules do not need. This round removes them: a hold changes one thing only, optional growth below the held floor; the minimum a folder keeps is the ordinary one always; a sign-in's need is served the same with or without a hold.
  - One addition, from a measurement of round 0: bootc's check asks 2.1 GB where a full change writes 4.4 GB, so the request gains an optional want (2.25 times the layers' sum), aimed at and never a reason to refuse.
  - Rulings in build/update-room/review-2/rulings.md (untracked). No third outside round of the whole piece: one small reading of this round's diff, and findings outside it go to tasks.
  - Fix round 2 started
- 2026-12-21T15:13Z Round 2, before building: two points where a ruling meets the code, said here first.
  - The CI cases asked for H1 and G3 cannot be made in the update test's VM. H1: in the running service a listed folder's lock is held without the space lock only in the instant between a sign-out's forget and its lock, and every long holder of a folder's lock (the loop's resizes, a sign-in) holds the space lock too, so the room request waits for that lock whatever H1 does. G3 with no hold: the refusal needs a donor whose move is within the band (81 MiB on the 16 GiB disk) yet can give the 32 MiB a sign-in needs once its punch rounds to 64 MiB, with the partition within a few MiB of its reserve; I found no fill of that disk that is repeatable.
  - So both are root tests in the crate (space::root, real kernel on the build machine, as the earlier space tests): H1 holds a signed-in folder's lock from a thread and asks for room (Busy in under 2 s); G3 uses a 200 GiB sparse test partition, where the band is 1 GiB and the case is exact. Also root tests for H2 (a resize that fails for another reason; a donor that can give nothing, and the refusal's numbers), H3 (a write landing between the plan and the resize, through the slow-btrfs wrapper the earlier tests use) and H5. R1 to R4 stay in CI.
  - G3 'up to three passes while they make progress, so that a donor that gives nothing does not end it': built as one take-back driver for both the sign-in's need and the room request. A donor that gives nothing, is busy or fails is left out of the later passes; the passes go on while the last one shrank something or left a donor out. The room request's verdict comes from the same driver: Busy when a folder was busy, time ran short or the three passes were used while still giving; NoRoom only when a pass found no donor that could give, every folder measured, time left.
  - H1 'a folder that is busy is answered Busy at once': the room request does not wait for it, takes back from the others, and answers Busy (not NoRoom) if the room is still short.
- 2026-12-21T15:26Z Round 2 stage A: each check written first and run against the branch as it is (new functions given the branch's behaviour), all failing as expected. Unit tests on the build machine; root tests there on the real kernel (space::root, in a private mount namespace).
  - G1: g1_a_hold_does_not_raise_what_a_folder_keeps (unit).
  - G2: g2_growth_starts_above_the_held_floor (unit: the rebalance's line and the sign-in's optional room).
  - G3: g3_a_sign_in_takes_what_it_needs_with_or_without_a_hold, g3_the_need_is_rounded_up, g3_a_donor_that_gives_nothing_does_not_end_the_passes (unit); g3_a_full_folder_signs_in_where_the_plan_alone_gives_nothing (root, 200 GiB sparse partition, no hold: before the fix the full folder signed in with 0 MiB free, nothing taken from the other folder, which had 1 GiB free).
  - H1: h1_a_busy_folder_is_left_out_and_said (unit); h1_a_busy_folder_is_answered_busy_at_once (root: before the fix the request waited 8.3 s for the folder's lock, then took back and held).
  - H2: h2_out_of_passes_or_time_is_busy_not_no_room, h2_a_partition_that_cannot_be_read_is_failed, h2_a_folder_being_closed_or_out_of_time_is_busy_not_failed (unit); h2_a_resize_that_fails_for_another_reason_is_an_error (root: an I/O error read as Ok), h2_a_refusal_says_no_more_than_can_be_made_free (root: every resize refused for room; the refusal said 403 MB free plus 1.79 GB to give, for 941 MB asked).
  - H3: h3_a_folder_found_under_what_it_keeps_is_grown_back (unit); h3_a_write_during_a_shrink_is_given_its_room_back (root: 256 MiB of random data written by the btrfs wrapper just before the resize; 256 MiB free after, 512 to keep). Zeros first passed: the folders are mounted compressed.
  - H4: h4_bytes_after_the_first_line_of_a_room_request_hold_nothing (unit, own.rs). EINTR has no check: it needs a signal delivered during the read, not worth building.
  - H5: h5_a_room_request_may_want_more_than_it_needs (unit); h5_the_take_back_aims_at_want (root); self-test: 2.25 times the layers, and the request carries bytes and want.
  - U1 to U5: 15 self-test cases failing on the build machine (Linux; on the Mac the /proc checks cannot run): the staging's end, bootc not outliving a SIGKILL or SIGTERM of rouge-update (SIGINT already ended it: kept as a guard), manifests not a list, JSON nested too deep (RecursionError), bad and 200 KiB digests never passed to skopeo, layers past 1 TiB, the Busy window from the first Busy, the staged-different message, control characters in --to.
- 2026-12-21T15:41Z Round 2 stage B: the fixes written; the unit tests pass (33 of the space and service tests, the round's 12 new ones among them), and the self-test of rouge-update passes on the build machine (0 failed, from 15).
  - Root tests so far: H1 answered Busy in 0.0 s (it waited 8.3 s); H2's I/O error now an error; H3 grows the folder back (512 MiB free after, from 256); H5 holds 1025 MiB of a 1025 MiB want, where bytes alone gave 623.
  - One older root test changed with H2: rule 3's check before the resize (an exclusive btrfs operation) now returns an error of kind Busy instead of Ok with the size unchanged.
  - The G3 root test's set-up was wrong twice, and was fixed so that it tests the rule: the full folder was at its largest size (so no rule could give it room; its image is now lengthened while closed), and the donor's free space had to be under the band from the full folder's (or the plan alone moves it) yet large enough that btrfs's own chunks do not refuse the shrink (1.75 GiB). Seen to fail again with the old hold gate put back (0 MiB, nothing taken), and to pass without it (448 MiB taken by the need pass, 137 MiB free).
  - Found on the way, an older fault left for a task as ruled: what a sign-in needs is read from the folder's superblock, which said 119 MiB free where the mounted file system had 0; so the folder signs in with the need rounded up, not with all of min_free.
  - A trap for the next agent: the build machine can see a file just edited on the Mac as it was, so cargo did not rebuild once and a run tested the old binary. The scratch run script now waits for the same sources and touches them first.
- 2026-12-21T15:49Z Round 2 stage B committed (1ed31203) and merged with origin/main (d2b575d4; main had nothing under os/ since). Pushed naming [updates] [accounts] [lint]: run 50838317826.
  - Root tests on the build machine: all 29 pass (the round's 6 among them).
  - Unit tests: space, own and folder all pass (39). The record and steps tests fail on the build machine because a local user there has uid 1000, which the tests' sample record uses; those files are not changed by this branch.
  - os/docs/install.md: the room asked for (at least the need, 2.25 times the image if it can be had), Busy counted from the first answer, the staging's 3 h 30 min.
- 2026-12-21T16:48Z Run 50838317826 ([updates] [accounts] [lint], at d2b575d4) passed every job it ran in 52.9 min: lint, the four accounts parts, the updates parts I, P, F and MS (R1 to R4).
  - Merged origin/main again (6a3b4fa7: kit and tasks only) for the full run. A push that changes nothing under os/ starts no base run, so the full run was started by hand on the branch's head with the workflow's defaults (no lab disk, no variant): run 50849925646, everything that a push naming no job runs.
- 2026-12-21T17:36Z Fix round 2 finished. The full run 50849925646 (at 6a3b4fa7, started by hand with the workflow's defaults, because a push of only kit and task changes starts no base run) passed every job in 48.2 min: both images, lint on both architectures, the seven integrity groups, the four accounts parts, and the updates parts I, P, F and MS (R1 to R4). That is the run to merge on.
  - Still to merge: base.yml's branches line names base/update-room.
  - Not verified: the VM cases the rulings asked for G3 with no hold and for H1 (root tests on the real kernel instead, as logged before building); EINTR on the request's read (no check); the staging's end and its signal handling with the real bootc (checked with a sleeper in the self-test only).
- 2026-12-21T17:47Z Coordinator: round 2 read (1ed31203, the code of space.rs, own.rs and rouge-update, line by line) and its full run 50849925646 (6a3b4fa7, every job, 48.2 min). It does what the rulings say.
  - The one small outside reading of its diff, by both harnesses from empty folders (the first said it did not look for ways in): every ruling carried out, and four faults in the lines the round wrote, each checked by me in the source:
  - the grow-back after a shrink is not capped at what the shrink took, and a grow knows no reserve: a person who writes during their folder's shrink gets it grown past its earlier size;
  - a shrink stopped or out of its budget before a try reads as 'gave nothing', so a folder that was signing out can make the request answer NoRoom;
  - the passes say 'still giving' after a third pass that took nothing (Busy where NoRoom is true);
  - rouge-update waits without an end after it has killed the updater.
  - Rulings in build/update-room/review-3/rulings.md (local): these four fixed, each check first; six points accepted as they are; three to T265 and T354. Then one full run and the merge; no further outside reading
- 2026-12-21T22:36Z Round 3 (R1 to R4): merged origin/main into base/update-room; checks written first. Before the fixes, on the build machine: r1_the_grow_back_is_at_most_what_the_shrink_took FAILED (grows back 520 MiB for a 100 MiB shrink); r2_a_shrink_stopped_or_out_of_time_is_busy_not_nothing FAILED (a stopped shrink reads as To(size), gave nothing); r3_a_third_pass_that_took_nothing_is_not_exhausted FAILED (exhausted: true after a third pass that gave nothing).
- 2026-12-21T22:47Z Round 3 fixes written, each check seen to fail first (above) and now to pass:
  - R1: r1_the_grow_back_is_at_most_what_the_shrink_took, failed before (520 MiB grown back for a 100 MiB shrink), passes after (grow_back takes a third argument, what the shrink took). The root test h3 (a write during a shrink) also asserts the folder is not above its size before; it passed before too, as its shrink took more than the write.
  - R2: r2_a_shrink_stopped_or_out_of_time_is_busy_not_nothing, failed before, passes after (shrink_was_cut, read in take_back_shrink, used by hold_room and the sign-in's need pass; shrink_open unchanged).
  - R3: r3_a_third_pass_that_took_nothing_is_not_exhausted, failed before (exhausted: true), passes after (NoRoom).
  - R4: self-test 'U1: a program that survives SIGKILL is waited for 10 s at most, then said' failed before (no end_child), passes after; the stand-in is a process object that never ends (a real child that survives SIGKILL cannot be made in a test), the waits cut to a moment.
  - Checks: space/own/folder unit tests 42 passed; space::root 29 passed on a real kernel; rouge-update self-test 0 failed on Linux; test_harness 32 OK.
- 2026-12-21T22:48Z Round 3 pushed: base/update-room at ed10a166, run 50918034405 (a full run, no job named); waiting up to 75 minutes. build/mac-vm-room deleted (no qemu used it).
- 2026-12-21T23:33Z Coordinator: the agent on the smaller model was stopped while it waited (the owner lifted the model limit); round 3 stands as pushed (ed10a166, run 50918034405). The coordinator waits for the run and reads the difference for R1 to R4 itself
- 2026-12-21T23:55Z Coordinator: round 3 (ed10a166) read for R1 to R4, each as ruled, with its check
  - R1 the grow-back after a shrink is capped at what the shrink took; R2 a shrink stopped or out of its time is Busy for the take-back, at both places that take back; R3 the third pass is 'exhausted' only if it took something; R4 the wait after SIGKILL ends after 10 s and says so
  - the full run on it is green, every job, 65.9 minutes (50918034405)
  - merged to main with: the passage in spec 31, the refinement in D155, the updater's space check in os/docs/upstream.md as an observation, the plan's line; the VM tool's fix for two makes of one run rides along
