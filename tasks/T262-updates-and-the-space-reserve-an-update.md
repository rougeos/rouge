---
id: T262
title: Updates and the space reserve: an update asks the account service for the room it needs
status: in-progress
owner: coordinator
area: os
created: 2026-12-19
updated: 2026-12-21T14:55Z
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
