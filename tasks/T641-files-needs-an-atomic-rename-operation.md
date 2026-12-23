---
id: T641
title: Files needs an atomic rename operation that never replaces another item
status: done
owner: t641-rename (kit agent)
area: kit
created: 2026-12-23
updated: 2026-12-23T08:30Z
parent: T638
---

## Goal

The owner chose a reusable Kit operation for Files in T638. JavaScript rename can replace an existing item.

Given an open directory and two entry names, rename one entry only if the destination is free. For example, renaming a.txt to b.txt when b.txt exists must preserve both, even if b.txt appeared during the request.

OS confirmed renameat2 with RENAME_NOREPLACE in a real account. Preserve Linux filename bytes. Keep app permissions and report unsupported filesystems without a replacement fallback.

## Done when

- [x] Give Apps a narrow operation and an error contract for collisions, missing sources and unsupported filesystems. No new service.
- [x] Check both file and folder renames, concurrent creation, byte names and conflicts on Linux without touching real user data.
- [x] Land and tell Apps the interface and commit for T635.

## Log

- 2026-12-23T06:16Z assigned: t641-rename
- 2026-12-23T06:16Z started
- 2026-12-23T06:17Z started: Reading the framework's native bindings and the Files app to propose the design.
- 2026-12-23T06:24Z Design sent to the kit coordinator; building waits for the answer.
  - The operation is a Rust function in kit-core (fs.rs), bound in the Node module off the interface thread, exported to TSX from a small package.
  - Results: renamed, exists, missing, unsupported, invalidName, failed with the system's code. No fallback to check-then-rename.
  - macOS: proposed to bind the documented exclusive rename. No new crate: libc is already in the lock.
- 2026-12-23T06:26Z The design is accepted by the coordinator and the signature sent to the apps side: renameWithoutReplacing(directory, from, to) in a new package @rouge-kit/fs, over one Rust operation in kit-core; results renamed, exists, missing, unsupported, invalidName, failed with the system's code; one system call off the interface thread and never a check-then-rename; bound on macOS to the system's exclusive rename for previews. No new crate.
- 2026-12-23T06:26Z checked: Give Apps a narrow operation and an error contract for collisions, missing sources and unsupported filesystems. No new service.
- 2026-12-23T06:26Z The kit coordinator accepted the design: @rouge-kit/fs, renameWithoutReplacing, the Rust operation in kit-core's fs module. Building.
- 2026-12-23T06:32Z Pushed 1ef3ef1d8 to kit/t641-rename-noreplace, marked to start no workflow run: the operation in kit-core, the native binding, the package @rouge-kit/fs, their checks and the docs.
  - One batched job runs on the remote build machine: the checks, a deliberately wrong check-then-rename that the race check must catch, and one try on the slot's shared folder for the unsupported answer.
- 2026-12-23T06:33Z The first remote job (20261223-063252-3f28) was stopped by me while it waited in line, to fix how its script reports a failure. Job 20261223-063318-47d2 replaces it.
- 2026-12-23T06:36Z Remote job 20261223-063318-47d2 at 1ef3ef1d8 (Linux arm64): the operation works, with three things to settle.
  - kit-core's 13 checks of the operation pass and the package's 12 pass, 11 times over; each race ran 4,000 rounds in Rust and 1,000 through Node, about half of them won by each side.
  - A deliberately wrong check-then-rename is caught by the race check in its second round.
  - To settle: on one processor the Rust race check never lets the other writer go first, so it fails itself.
  - To settle: the slot's shared folder accepts the flag, but the missing-source and the race checks fail there; the reason is being read before anything is claimed about such folders.
  - The Files app's byte-name check fails in the slot's folder; the remote guide names that failure as the folder's, and it is run again in the container's own folder.
- 2026-12-23T06:37Z Pushed f166b17ae: the race check gives way so that it also works on one processor. Job 20261223-063707-ee4f repeats it on one and two processors and reads what the slot's shared folder answers, with the system's call alone beside ours.
- 2026-12-23T06:39Z SMB shares: the operation answers `unsupported`, as D505 already decides for a file system that cannot make the guarantee. Linux accepts the no-replace flag there and then asks the server for a rename that replaces (read in the kernel's source, not measured). NFS refuses the flag itself.
- 2026-12-23T06:39Z The shared folder keeps the promise: the earlier failures there came from my job running the deliberately wrong build, which Cargo had written over the right one.
  - Job 20261223-063809-821e ran both side by side. The right build loses nothing in 3 races of 4,000 rounds on the shared folder; the wrong build gives the same three failures as before.
  - The right build's one failure there is the byte-name check, a known fault of that folder.
  - Read in the public Linux 7.4 source, not measured: on an SMB share the kernel takes the flag but asks the server for a rename that replaces, so a file another machine creates in between can be lost. The documents say so.
  - Asked the kit coordinator whether the operation should answer unsupported on SMB. The hosted run waits for that answer.
- 2026-12-23T06:42Z The kit coordinator decided: SMB shares answer unsupported, under D505. Pushed to the branch, with the approved macOS step that runs the package's tests with the module that job builds.
  - Read in the Linux 7.4 source, not measured: SMB is the only one of the shared and network file systems read that takes the flag and passes on a rename that replaces. The list is in the Rust documentation.
  - Job 20261223-064203-25bf runs every check again at this head, and the macOS step's script as Linux can run it.
- 2026-12-23T06:43Z Job 20261223-064203-25bf at bcd69b52a (Linux arm64): every check of the operation passes.
  - kit-core 109 of 109, 14 of them this operation; the whole workspace's npm test 524 of 524 with none skipped; type-check and image resolver pass.
  - The job ended red for a fault in its own script, which cut the macOS step's first line when it copied the step out of the workflow file. That part runs again alone.
- 2026-12-23T06:47Z Job 20261223-064336-d23f: the macOS step's script passes 12 of 12 on Linux as written, and fails as it must with no module.
  - It found a real fault in the step: where Node does not load TypeScript, compiling the test failed on another runtime's modules. Fixed and pushed; the same job runs again.
- 2026-12-23T06:49Z Ready for the hosted run at c4c47ae88; the kit coordinator has the head and the counts.
  - Job 20261223-064717-1b88 passed: the macOS step's script works on Linux as written and with the test compiled first, and fails with no module.
  - The hosted run decides x86_64 and macOS. A real SMB or NFS share stays unverified.
- 2026-12-23T06:49Z checked: Check both file and folder renames, concurrent creation, byte names and conflicts on Linux without touching real user data.
- 2026-12-23T07:15Z Hosted run 51269757563 at c4c47ae88 is red in two jobs; nothing lands until both are explained: one check of macos.rename, and a compiler message that kit-macros compares word for word.
- 2026-12-23T07:18Z Both failures of run 51269757563 are read; the fix is pushed (4c0823d3c, main merged) and one remote job is running (20261223-071843-1151).
  - macOS: the same name given twice. The Mac's call succeeds there and changes nothing, where Linux answers that the name exists; the operation now answers exists on both. A second hard link of one file answers exists on both already (one allowed call on this Mac, on files made for it and removed).
  - The compiler's message: the suspect is a variant called From in the operation's own enum. It is renamed, the expected text is untouched, and the job runs the check with and without such a variant to prove it.
- 2026-12-23T07:26Z The Files work (T635) asked for a Linux native module of this branch: none is kept from the jobs. It will be told when the Linux job of 4c0823d3c has passed; that job is waiting in the remote machine's line (place 7 of 11).
- 2026-12-23T07:41Z Both failures of run 51269757563 are explained and fixed; the head for the next hosted run is 4c0823d3c. Remote job 20261223-071843-1151 passed (arm64).
  - The compiler's message: a variant called From in the operation's enum caused it. With it the check fails 3 of 3, without it it passes 3 of 3, and one unused enum with such a variant brings the failure back. The expected text is untouched.
  - The same job: the workflow's four crates 230 passed, 0 failed, 10 ignored; the package's tests 12 of 12.
  - Still open: the Mac's answer for the same name twice is fixed but has not run on a Mac; the hosted run shows it.
- 2026-12-23T07:42Z The head is now db282428f, not 4c0823d3c: main had moved and conflicted in two files, merged with both sides kept. The operation's code is unchanged. Remote job 20261223-074206-71e8 checks the new head: the four crates, the package, and the whole workspace's npm test.
- 2026-12-23T07:42Z Both failures of the first hosted run are explained and fixed (db282428f, on the newest main). Its full run is going: both processors and macOS.
- 2026-12-23T07:42Z The kit coordinator started the full hosted run on db282428f (both processors and macOS). The queued remote job 20261223-074206-71e8 is stopped at their word: it would show less, later. Nothing is pushed until the run is read.
- 2026-12-23T08:21Z The hosted run 51278620882 at db282428f, read at 08:21Z: every arm64 job and the macOS job have passed; five x86_64 jobs still run.
  - macOS: the rename's tests give 11 passed, 0 failed, 1 skipped (names that are not UTF-8). The same name twice now answers exists there, a second hard link too, and a change of case only gives renamed.
  - arm64: the four crates' tests 239 passed, 0 failed, the compiler's message among them; the workspace's npm test 524 of 524, none skipped, the rename's race included.
- 2026-12-23T08:26Z main has moved again and two files conflict with db282428f: changes.md (both entries stay) and platform.ts (main's removal of an autocorrect setting stands, the rename's lines stay). The merge was tried and type-checked in the worktree, then undone; the kit coordinator has the resolution. Nothing is pushed while the hosted run is read.
- 2026-12-23T08:29Z On main at 9503a59c; run 51278620882 green on every job, macos.rename 11 pass and 1 skipped.
- 2026-12-23T08:30Z checked: Land and tell Apps the interface and commit for T635.
- 2026-12-23T08:30Z done

## Result

An app can rename an item inside an open folder with the promise that nothing is ever replaced (@rouge-kit/fs, renameWithoutReplacing). When the name is taken, the answer says so. When the file system cannot promise it, the answer says that too, and nothing is renamed.

It holds on Linux and on a Mac, under 1,000 rounds of two programs racing for one name (run 51278620882). On main at 9503a59c.

Not tried: a real SMB or NFS share.
