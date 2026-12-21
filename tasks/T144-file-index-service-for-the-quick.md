---
id: T144
title: File index service for the quick launcher's file search (D174)
status: in-progress
owner: os coordinator
area: os
created: 2026-12-18
updated: 2026-12-18T22:41Z
blocked: parked: the owner's direction of 2026-12-18; may move to the desktop layer (specs/os-plan.md)
---

## Goal

A service of the base system that indexes the files of a signed-in user so that the quick launcher (D174) finds a file on disk at once.

Design first:
- what is indexed (names only at first, or contents too),
- where the index lives inside the user's encrypted folder so that it is never readable while the user is signed out,
- how changes are followed without scanning (and what a scan costs in battery and disk when one is needed),
- what is left out (other users, system files, caches, app-private data, network shares such as SMB),
- how apps' sandboxing applies to results,
- and the query interface the desktop calls with its speed target.

## Choice

File search for the quick launcher: the design is measured (1 million files: a query answers in about 1 ms, the index is ready 20 ms after sign-in, and following changes costs almost nothing).

Six product choices are yours. 1) Search inside files, or names only?

Lean: names now, contents later as a separate index that never sits in the typing path (contents are what makes Spotlight slow). 2) What one or two typed characters show:
lean, apps and recently used files first, then the best files whose name or a word in it starts with those letters. 3) Removable drives:
lean, not indexed at first. 4) Hidden files, .git internals, node_modules and build folders:
lean, .git internals and node_modules left out with a setting to include them, other hidden files indexed but ranked last (search results only; the Files app still hides nothing). 5) Fuzzy matching (letters in order with gaps):
lean, over apps and recent files always, over all files only when little else matches (over everything it takes 11 to 14 ms, above the target). 6) The promise:
lean, 10 ms worst case on the index's side at 1 million files on the slowest laptop we support, 5 million as a stretch.

1. All six as you lean
2. As you lean, but search inside files from the start
3. I will answer them one by one

Lean: 1

## Answer

- 2026-12-18T10:22Z option 3: I will answer them one by one; 1. Names now, content later. 2. Yes to your lean suggestion. 3. Yes. 4. We won't support hidden files, but yes, we should have rules to include known useless files. 5. Yes. 6. Yes, that sounds good. We also need to make sure we nail the UI interactions. There's nothing worse to go down to the 2nd result, press enter, and have an async result that changes the list and opens a different thing than what was on screen when pressed (what Siri does in macOS in 2026).

## Done when

- [x] A design with measurements of the candidates on a large folder (time to first index, cost of following changes, query time), put to the owner where it is a product choice (Q168)
- [ ] The index service in the image, per user, inside the user's folder, with tests
- [ ] A query interface the desktop's launcher uses, meeting the agreed speed

## Log

- 2026-12-18T05:18Z The owner, the same day: "Spotlight these days on mac is extremely slow, we'll have to design the whole thing for speed speed speed from the ground up."
  - Speed is the first constraint of the design (D174): targets with numbers, measured in every build, and a source that cannot answer within the target is not added to the list
- 2026-12-18T05:46Z Handed to an agent by the coordinator (brief names the task; own worktree and branch, never main)
- 2026-12-18T05:46Z started
- 2026-12-18T05:59Z Prototypes under build/file-index (untracked): Rust tool with a home-folder generator, a getdents walker, a btrfs tree-search catch-up, fanotify and inotify probes, five name-index candidates and an IPC round-trip bench.
  - Test bed in the OS build machine: a LUKS2 image (4096-byte sectors) holding btrfs with user, apps and config subvolumes, mounted as spec 26 does
- 2026-12-18T06:26Z Measured on 1.08M entries (84k folders) in a LUKS2+btrfs image, loaded shared build machine:
  - full walk as the user, names only, cold 1.0-1.1 s on 8 threads, 2.2-3.2 s on one (587 MB of metadata read),
  - warm 0.22-0.31 s. btrfs tree search since generation N+1 (root only) followed by re-reading only the changed folders gave a table identical to a fresh walk after 10,000 mixed changes (creates, deletes, renames, a folder rename):
  - cold 1.0-2.0 s and 300 MB for 10,000 scattered changes, 0.28 s for 1,000, 0.07 s for 100, under 1 ms for none
- 2026-12-18T06:26Z fanotify: a filesystem mark needs root and must go through the top-level mount (EXDEV through the user subvolume, EPERM unprivileged; mount marks refuse name events), confirming spec 09. 10,000 changes gave about 17,000 events, no overflow;
  - a listener that opens each folder from its handle, stats the name and appends a journal record used 0.10-0.20 s of CPU per 10,000 changes.
  - Events of other subvolumes (apps) arrive too and are dropped by the subvolume id in the handle. relatime makes folder reads change inode transids: the catch-up filters by ctime, and noatime on the user folder is proposed
- 2026-12-18T06:45Z Name index candidates on 1.08M entries (quiet machine, 9 threads): plain parallel scan of the 23 MB lowercased name buffer p50 0.6-2.2 ms, p99 1.2-2.9 ms for 1-, 3- and 8-character queries (all matches scored, top 50 kept);
  - trigram postings (0.5 s build, 26 MB as delta varints) p50 0.02-0.26 ms, p99 0.8-1.2 ms for 3+ characters; SQLite FTS5 trigram 5.9 s build, 115 MB, 117 ms for 1-2 characters;
  - tantivy 3-gram 2.2 s, 37 MB, p99 10 ms for 3 characters; fuzzy (nucleo) over all names 11-14 ms p50, 22-30 ms p99.
  - At 5M entries (table replicated): trigram p99 5-6 ms, scan 3+ chars p99 5-7 ms, 1 char 10-15 ms.
  - Query round trip: Unix seqpacket socket about 1 us, D-Bus through the broker 236 us p50 and 350-440 us p99. inotify: 89,448 watches, about 10 MB unreclaimable kernel memory (113 B each) plus the pinned folder inodes
- 2026-12-18T06:51Z Real 5M-file tree (5.4M entries, 424k folders): cold walk 5.5-15.3 s on 8 threads (2.9 GB read), warm 1.5 s; catch-up with nothing changed one ioctl.
  - Design written to build/file-index/design.md (untracked) for the coordinator: names-only table plus trigram postings in memory, kept in ~/config/cache;
  - fanotify through a root feed shared with envd's change record; btrfs generation catch-up as the repair path;
  - Unix socket limited to the shell by cgroup; proposed targets and six product questions for the owner.
  - Test file system and trees removed; prototype sources and run scripts left under build/file-index. Round one finished; not ticked
- 2026-12-18T06:52Z Round one read by the coordinator (design in build/file-index/design.md, not tracked; nothing in the image).
  - Proposed: names only, under ~/user, one flat table in memory with trigram lists beside it, stored in ~/config/cache inside the user's encrypted folder;
  - changes followed by one fanotify mark per user file system while signed in (root: a small feed, the same mark spec 09 plans for the change record) and repaired after a crash or overflow by a btrfs catch-up by generation, checked exact against a fresh walk twice;
  - no periodic walk, no inotify.
  - Measured on a 1.08 million entry folder set up as spec 26 does, in a shared build VM (not real hardware): query of 3 or more characters p50 0.02 to 0.26 ms, p99 about 1.2 ms;
  - 1 or 2 characters 2.2 / 3.6 ms; 5 million p99 about 5.6 ms;
  - first index 1.0 to 1.1 s cold walk plus 0.5 s; ready at a later sign-in in about 20 ms;
  - following 10,000 changes 0.10 to 0.20 CPU-seconds; 46 MB table plus 26 MB lists.
  - A Unix socket round trip is about 1 microsecond against 236 for D-Bus.
  - SQLite FTS5 and tantivy were slower to build and larger for names; fuzzy matching over every file is 11 to 14 ms p50, over the target.
  - Proposed targets: p50 2 ms and p99 10 ms at 1 million files on the index's side, first index 5 s per million, ready in 100 ms at a later sign-in, 0.5 CPU-seconds per 10,000 changes, no wake-ups when nothing changes.
  - Coordinator's calls: binary protocol on the socket for queries and Varlink for status; the service is a user unit in session.slice;
  - the root feed is one mark per user file system read once, placed with envd when envd is built;
  - noatime on the user's folder is adopted and goes into the account service after T050 lands (a read no longer rewrites metadata, which the catch-up and snapshots both want);
  - agents' access stays open with the same question for rouge-who.
  - Not measured: real hardware (the lab machine and a slow laptop), compressed lists' query time, applying events to the table, names in other scripts. Six product questions go to the owner
- 2026-12-18T06:52Z asked: File search for the quick launcher: the design is measured (1 million files: a query answers in about 1 ms, the index is ready 20 ms after sign-in, and following changes costs almost nothing).
  - Six product choices are yours.
  - 1) Search inside files, or names only? Lean: names now, contents later as a separate index that never sits in the typing path (contents are what makes Spotlight slow).
  - 2) What one or two typed characters show: lean, apps and recently used files first, then the best files whose name or a word in it starts with those letters.
  - 3) Removable drives: lean, not indexed at first.
  - 4) Hidden files, .git internals, node_modules and build folders: lean, .git internals and node_modules left out with a setting to include them, other hidden files indexed but ranked last (search results only; the Files app still hides nothing).
  - 5) Fuzzy matching (letters in order with gaps): lean, over apps and recent files always, over all files only when little else matches (over everything it takes 11 to 14 ms, above the target).
  - 6) The promise: lean, 10 ms worst case on the index's side at 1 million files on the slowest laptop we support, 5 million as a stretch.
  - (1: All six as you lean; 2: As you lean, but search inside files from the start; 3: I will answer them one by one)
- 2026-12-18T10:22Z answered: option 3 (I will answer them one by one); 1. Names now, content later. 2. Yes to your lean suggestion.
  - 3. Yes. 4. We won't support hidden files, but yes, we should have rules to include known useless files. 5. Yes. 6. Yes, that sounds good.
  - We also need to make sure we nail the UI interactions.
  - There's nothing worse to go down to the 2nd result, press enter, and have an async result that changes the list and opens a different thing than what was on screen when pressed (what Siri does in macOS in 2026).
- 2026-12-18T10:23Z The owner's six answers recorded as D175 (names first, contents later; hidden files not searched and known useless folders left out by rules, which is the coordinator's reading of the fourth answer; removable drives not at first; fuzzy over apps and recent files; 10 ms at worst at 1 million files),
  - with the owner's rule for the launcher:
  - what is on screen when Enter is pressed is what opens.
  - Round two starts: the spec from the measured design, and the service
- 2026-12-18T10:23Z checked: A design with measurements of the candidates on a large folder (time to first index, cost of following changes, query time), put to the owner where it is a product choice (Q168)
- 2026-12-18T10:24Z Round two started by a delegated agent: worktree build/worktrees/file-index on branch base/file-index from origin/main (8622f1e6).
  - Plan: spec 33, then the index crate, the user unit and query socket, the VM test, and following changes
- 2026-12-18T10:52Z Round two: crate os/file-index written (index with compressed trigram and word-start lists, folding, rules file, walk, store, query socket with peer check, Varlink status, root helper for the btrfs tree search, follow-up of changes, speed bench).
  - 22 unit tests pass in the build machine.
  - Bench at 1,005,676 names (31,223 not ASCII) in the loaded build VM: p99 per kind 0.8 to 5.8 ms (fuzzy pass budgeted at 4 ms), 98 MB in memory with compressed lists against 167 MB plain, build 1.2 to 2.0 s, load 0.16 s.
  - End to end on a loop btrfs with a test user's unit in session.slice: walk 0.1 s for 220k entries, a 100,000-change burst caught up in 0.48 s warm (19,890 folders listed again), helper refuses a caller outside the index unit
- 2026-12-18T10:59Z Committed 99189996 on base/file-index and pushed:
  - crate os/file-index, element rouge/file-index.bst (unit tests run in the element's build), user unit in session.slice,
  - root helper rouge-file-changes (socket-activated, CAP_SYS_ADMIN and CAP_DAC_READ_SEARCH only, answers only the caller's own index unit), spec 33, speed check in base.yml (fails above 25 ms p99), VM part FI (FI1 to FI6) run with part O.
  - Found by measuring: btrfs tree search misses uncommitted changes, so each catch-up also stats the busy folders. Waiting for the branch's run
- 2026-12-18T11:02Z Pushed 3bbf263b (a fix to the FI1 check, early, cancelling 50281178215); waiting for run 50281492877
- 2026-12-18T11:33Z Run 50281492877: both images built (element's 22 unit tests pass in the build), lint passed. Speed check on GitHub runners at 1,005,676 names: worst p99 4.2 ms (arm64) and 4.4 ms (x86_64), bound 25;
  - 1 char p99 0.60/0.46 ms, 3 chars 1.8/1.7, fuzzy 4.2/4.2 (budget 4 ms), load 0.06/0.09 s, burst of 100,000 changes applied in 0.53/0.49 s. Waiting for the accounts jobs (part FI runs with O)
- 2026-12-18T11:49Z Run 50281492877: accounts O failed in FI1, FI2 and FI6 (FI3, FI4, FI5 passed; Flatpak F tests passed).
  - Cause: the root helper refused every index, because its liveness check (signal 0 through the caller's pidfd) gets EPERM without CAP_KILL and read that as 'gone'.
  - Fixed (only ESRCH means gone), proved with the helper limited to the unit's two capabilities in the end-to-end script; pushed, new run
- 2026-12-18T12:42Z Run 50289110468 on base/file-index (18c9d5d7) passed, every job: images on both architectures with the element's unit tests, lint with the speed check, integrity, updates, accounts short-1 to short-3 and O.
  - FI1 to FI6 all pass in the VM:
  - files made before and after sign-in found, hidden and excluded not, Open names a row of one answer, another user, app.slice, a Flatpak-named scope and a real Flatpak app refused, the helper refuses everyone but the index unit (root included), nothing readable after sign-out, right after a power cut.
  - A file in a new folder deeper than the top two levels waits for btrfs's commit (recorded in FI2). Round two done on the branch; not marked done (coordinator's).
  - Build machine's test user and files removed
- 2026-12-18T12:49Z Round two read by the coordinator (branch base/file-index, run 50289110468 green, FI1 to FI6 pass; on CI runners with a million names the worst p99 is 4.4 ms): not merged yet.
  - Two outside reviews (Astra 6.3 for correctness, which again declined the security part; Gemini for security and correctness) would both hold it.
  - Among the findings: a failed first walk is saved as a valid empty index; a catch-up can advance past changes it did not apply;
  - nested subvolumes and snapshots confuse folder identity;
  - the root helper trusted a descriptor from its caller and followed a link, held a slot before checking its peer and bounded neither its work nor its answer;
  - the stored index is read without bounds or checks and written where a planted link could redirect it. One fix round asked, with direction for each and a test per finding, then the merge
- 2026-12-18T12:50Z Round three started: the two outside reviews read whole (5 must-fix and 7 should-fix from one, 14 must-fix M1 to M14 and 9 should-fix S1 to S9 from the other).
  - Merged origin/main into base/file-index (conflicts in flatpak-repo.sh, accounts.py and accounts.yml resolved: part O now runs O,FP,F4,FI)
- 2026-12-18T13:07Z Round three: rewrote walk (openat2 beneath the root, boundaries by device and inode 2/256, unfinished walks reported, marked folders kept hidden), follow (up to 64 rounds, unfinished reported, sliced apply), store (Store handle, hostile-input load, exclusive no-follow save with sync, same-fs check),
  - peer (fail closed without pidfd, exact app id), helper (peer checked at accept, opens the user's folder itself and checks the mount, per-user slot, limits, RFC2),
  - serve (no save of unfinished walks, future generation refused, Open checks identity and passes an O_PATH descriptor, seq reuse is an error, no thread per refused caller).
  - Compiling next.
- 2026-12-18T13:09Z Round three: 45 unit tests pass in the build machine.
  - The new benchmark of queries during a catch-up (100k changes applied in 2 ms slices under the write lock) found a real fault: the writer took the lock again at once and starved readers (a query waited 226 ms).
  - Fixed with a 0.5 ms pause between slices; now p99 3.4 ms, max 3.7 ms during the burst; the ordinary p99 4.1 ms against 25 ms.
- 2026-12-18T13:25Z Round three committed and pushed (5d36befa on top of the merge of main, 88a6b6f1): every must-fix of both reviews with a test;
  - 45 unit tests; speed check worst p99 4.1 ms, queries during a 100k burst p99 2.7 ms;
  - end-to-end on a btrfs mapping named home-<user>: catch-up of 100k changes 0.26 s and equal to a fresh walk (239,999 entries), nested subvolume found by name only, Open after a rename Gone, helper refusals one message, helper seccomp on.
  - The end-to-end found two faults the unit tests could not (RestrictSUIDSGID blocks openat2; a nested subvolume's listing inode collides with a real folder's) and both are fixed.
  - Waiting on the base run.
- 2026-12-18T21:00Z Stall found by the coordinator at 21:00Z:
  - the round-three run (50304712241 on 5d36befa) had ended in failure at about 14:25Z (every job green but accounts O: FI1, FI5 and FI7 fail; FI7 with a traceback in the test's own subvolume-create call), and the agent was still waiting for a notification that never came, six and a half hours.
  - Agent stopped and restarted with the failure and the job's log. A watch on the tasks that have agents at work now wakes the coordinator when one has no log entry for 100 minutes
- 2026-12-18T21:01Z Run 50304712241 (5d36befa): every job green but accounts O, where FI1, FI5 and FI7 failed, all three faults of the test, not the service: FI1 read the status before the first catch-up had set how changes are followed;
  - FI5 found a file path in the user's journal, from systemd-run logging the new rename test's command line;
  - FI7's subvolume ioctl failed in Python (bytes over 1024 refused), so the folder was an ordinary one.
  - Merged origin/main, fixed the guest script ([skip ci]), started the accounts O job against that run's image: 50387463551.
- 2026-12-18T21:43Z Accounts O job 50387463551 (round three image, fixed test scripts): FI1 to FI7 all pass.
  - Its one failure, O29, is main's new T188 test meeting the older image (the merge of main brought the test, not the image): not this branch's.
  - Started a base run on the head commit c35ecbd9 (main merged, test fixes): 50394461206.
- 2026-12-18T22:40Z Base run 50394461206 on c35ecbd9 (main merged, test fixes) green in every job, FI1 to FI7 included.
  - Spec 33's status line now says built, tested and parked, in the owner's words (may move to the desktop layer); committed with [skip ci] (text only).
  - Round three finished; nothing further started, as directed.
- 2026-12-18T22:41Z Round three finished (run 50394461206 on c35ecbd9 green in every job, FI1 to FI7 pass; every must-fix of both outside reviews closed, each with a test).
  - Parked by the coordinator on the owner's direction of 2026-12-18 ('Things like the search index can wait, and can even be part of the DE layer rather than the core OS layer'): kept on branch base/file-index, not merged, nothing new started;
  - see specs/os-plan.md
- 2026-12-18T22:41Z blocked: parked: the owner's direction of 2026-12-18; may move to the desktop layer (specs/os-plan.md)
