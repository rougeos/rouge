---
id: T113
title: In-use messages name the responsible app, across the whole system (D88)
status: done
owner: os coordinator
area: os
created: 2026-12-18
updated: 2026-12-29T19:34Z
---

## Goal

From the kit coordinator, for the OS coordinator.

D88 (owner, 2026-12-17): "We should never present dialogs like X port is already in use or Y file is in use and cant be deleted without also naming the responsible app. These messages are useless to users and frustrating."

The kit coordinator first recorded it among the desktop's guarantees (specs/15) with a kit task (T111); the owner then said: "For D88, I meant this more as an OS principle than a kit principle."

So it is yours:
- a principle for everything the system says,
- wherever it is said (the desktop, the command line, the agent manager, logs an agent reads, system services),
- and the base system is what must be able to answer who holds a file,
- a port,
- a device or a lock,
- as an app the user knows and not a process number.

Proposed for you to decide: where the principle sits in your specs (the record D88 and the question Q203 are in the kit range only because of where it was first written; take them, move them or renumber them as you see fit), and what the system offers so that every part can name the holder.

Kit's part stays T111: the framework's interface for asking and its standard error dialog, built on whatever you provide.

## Done when

- [x] The principle is in the OS specs where it belongs, and D88 and Q203 point there.
- [x] A design for how any part of the system finds who holds a file, a port, a device or a lock and names it as an app, including what is said when there is no app to name (Q203).
- [x] Checked by the coordinator and on main.

## Log

- 2026-12-18T00:26Z Taken by the OS coordinator.
  - The principle is now in the vision (specs/00-vision.md, among the owner's refinements), which is where the rules for the whole OS sit; D88 keeps its number and its record points there too.
  - Q203 stays where it is and becomes the OS coordinator's.
  - The design (how any part of the system finds the holder of a file, a port, a device or a lock and names it as an app) is queued behind the pieces in flight;
  - it leans on the app model, where each app's processes are in the app's own scope (task T091)
- 2026-12-18T00:26Z checked: The principle is in the OS specs where it belongs, and D88 and Q203 point there.
- 2026-12-18T00:26Z assigned: os coordinator
- 2026-12-18T00:35Z Design for who holds a file, a port, a device or a lock, and what is said when no app holds it: in build/guarantees-design/design.md section 1 (with T114's design), ready for the coordinator's review
- 2026-12-18T09:01Z Steps 2 and 3 of spec 32 section 8 handed to an agent by the coordinator (branch base/who): the rule from cgroup to subject, the rouge-who service with its caller check, Holders for files, mounts, ports and locks, the who-holds command, and VM tests
- 2026-12-18T09:01Z started
- 2026-12-18T09:16Z Started steps 2 and 3 of spec 32 section 8 on branch base/who: crate os/who (rule, Identify, caller check, Holders walk, sock_diag, Varlink server, client, who-holds) being written;
  - unit tests next, then element and a VM part in the accounts suite
- 2026-12-18T09:35Z Pushed base/who (464d7552): crate os/who (13 unit tests pass in a Fedora build machine; smoke-tested by hand there), element rouge/who.bst, socket enabled by preset, VM part W (W1-W9) in accounts.yml as its own job.
  - Base run 50267516791 started
- 2026-12-18T10:28Z Run 50267516791: build, lint, integrity (S1 with the new preset line), accounts O/short and updates all pass;
  - part W failed W1-W7: the liveness check used pidfd_send_signal(0), which gives EPERM without CAP_KILL for another user's process (fixed: only ESRCH means ended);
  - our kernel has no inet_diag handler (ENOENT), so ports now fall back to /proc/net; the test app's Python was run with -I, which ignores PYTHONHOME.
  - W8 (inhibitor) and W9 (cost: service median 8 ms, max 41 ms over 61 calls, 239 processes) passed. Pushed the fixes
- 2026-12-18T11:16Z Run 50276200520: everything passes but W2 (folder beneath: a working folder on a mount under the folder was not matched) and W5 (a Flatpak sandbox's copy of a mount is a slave of the host's, so not a holder: the test expected otherwise).
  - W1, W3, W4, W6, W7, W8, W9 pass; Holders costs 3-11 ms in the service (median 8). Fixed both, spec 32's ASSUMED lines corrected; pushed round 3
- 2026-12-18T12:05Z Run 50283952890: W1-W9 all pass. accounts O failed on F5 alone (the Flatpak test's clear-env sub-sandbox wrote nothing in 15 s; nothing of rouge-who is in that path, and main's run 50275257860 passed it): re-running the failed jobs to see if it recurs
- 2026-12-18T12:24Z Run 50283952890 attempt 2 passes whole (accounts O's F5 passed on the re-run: a flake of the Flatpak sub-sandbox test, not of this branch).
  - W1-W9 pass. Spec 32's cost line updated ([skip-free] docs commit 3162fc6e pushed, no build). Work done on base/who for the coordinator's review
- 2026-12-18T12:34Z First round read by the coordinator (branch base/who, run 50283952890 green, W1 to W9 pass; a Holders call costs 3 to 16 ms): not merged yet.
  - An outside review (Astra 6.3, read-only) found faults of correctness: a holder's PID can be reused before it is named;
  - a program mapping a file in a btrfs snapshot is reported as mapping the live file; a search that failed can come back as 'nothing holds it';
  - a disk's node does not bring the holders of the file systems mounted from it. It declined to judge the caller check as a security matter;
  - a second reviewer (Gemini) is reading for that, and the coordinator's own reading of the caller check and the path handling found them careful. One fix round asked, then the merge.
  - For later, batched with another kernel change: socket diagnostics are not in our kernel (ports are read from /proc/net meanwhile)
- 2026-12-18T12:35Z Review round from the coordinator (outside review by Astra 6.3): process identity across the walk, btrfs snapshots in maps, failures never reported as nothing holds it, block-device targets with their mounted file systems, and smaller points;
  - merged origin/main into base/who
- 2026-12-18T12:40Z Second outside review (Gemini, read-only) read by the coordinator: nine must-fix findings on security, most certain from the code.
  - Among them: a desktop caller in a private mount namespace can pass a descriptor whose path names a hidden host path and learn who holds things there (and an empty path matched everything);
  - the service opened .flatpak-info under a peer's own root for reading, as root, before authorizing the peer (a device node or a slow file system planted there would be opened);
  - the peer check fell back to the PID when the pidfd was not available; machine.slice and non-root units of system.slice were treated as the system and could name paths;
  - refused callers could use up a user's connection slots; reads of /proc were unbounded;
  - programs were started with no timeout. All sent to the agent with direction for each, to be closed in this round with a test per finding, then read once more by the same reviewer before the merge.
  - The first review's four correctness findings stand as well
- 2026-12-18T12:41Z Second outside review (Gemini, security) joins this round:
  - nine must-fix items (flatpak-info opened before authorization, descriptors from other mount namespaces, peer check fallbacks, machine.slice and non-root system units, refused connections holding slots, unbounded /proc reads, subprocesses without timeouts, PID reuse, unit hardening).
  - Plan: rewrite the walk around a per-process pidfd and bounded streamed reads with a deadline; authorization from cgroup first, .flatpak-info only O_PATH then checked;
  - path strings from root only; then tests in who-guest.py for each.
- 2026-12-18T12:53Z Review round, code: walk rewritten (a pidfd per process from before its /proc reads until it is named; streamed reads with a bound per line and a 10 s deadline per call; a look that could not be completed is Failed; btrfs snapshot aliases in maps need the path to lead to the file; block devices bring their partitions, layers and mounted file systems; IPv6 any-address sockets checked for V6ONLY; fdinfo locks checked against the same observation).
  - Callers: SO_PEERPIDFD only, cgroup first, root compared with the host's for non-root callers (nothing opened), machine.slice refused, path strings and device numbers from root only, descriptors trusted for a host path only if their mount is the host's and the path leads back to them;
  - refused callers answered once and closed, own pool. .flatpak-info of a target opened O_PATH and checked before any read. Unit descriptions from unit files, busctl with a time limit.
  - 18 unit tests pass in rouge-base, as a user and as root. Next: unit hardening, element, VM tests.
- 2026-12-18T13:00Z Pushed 49445304 to base/who (merged main first):
  - the review round's code, unit (user rouge-who, ambient capabilities, ProtectSystem=strict, ProtectHome=read-only, DevicePolicy=closed, ptrace filter), element (system-apps, sysusers), VM tests W10 to W16 and W9 counting checked answers only, spec 32 factual lines.
  - State for a restart: waiting for the base run, then accounts part W; next, spec list of unprivileged system units from W16's record, then report.
- 2026-12-18T13:03Z Dry runs in a Linux machine (service by hand, as root):
  - snapshot copy not taken for the live file, mapping beneath a nested tmpfs found, whole disk and partitions by node and number, IPv4/IPv6-only/dual-stack ports right, a process with 150,000 descriptors and 30,000 mappings answered in 0.25 s (debug build).
  - Found the test's partition table made one partition, not two: fixed in a local commit (4c1fdd6d) with smaller test fixes, to go with the next push after run 50300403769 reports (letting it finish to read every other W result).
- 2026-12-18T14:44Z Run 50300403769: every job green but accounts W;
  - W1 to W9 and W12 to W15 pass with the service running as rouge-who (W9: 60 of 60 checked answers, service median 20 ms, max 26; W15: 150,000 descriptors and 30,000 mappings answered in 1.6 s, memory peak 150 MB, mostly the kernel's /proc entries charged to the service).
  - W10 and W11 failed on the test's partition table (one partition), W16 on a truncated ps user name and a merged list of mount IDs: fixed in 4c1fdd6d, pushed.
- 2026-12-18T14:45Z Pushed 16223463 [skip ci]: spec 32 lists the system units that run as a user other than root (from W16's record) and the cost after the round. Waiting on run 50318491358 for W10, W11, W16.
- 2026-12-18T15:28Z Run 50318491358: every job green but accounts W; W1 to W9 and W12 to W16 pass (W16: service in its own mount namespace, test mount with different IDs there, user rouge-who).
  - W10, W11 did not run: the test read the device name from traced shell output. Fixed and pushed.
- 2026-12-18T15:30Z Coordinator's faster loop noted: a fix to test scripts only goes out with [skip ci] and one accounts dispatch against the last base run's image (parts O, where W runs);
  - the final proof stays a green base run on the head commit.
- 2026-12-18T16:12Z Run 50326825356 on f8a7856f (head is 16223463 [skip ci] spec text over it? no: f8a7856f is the head) all green: W1 to W16 pass, every other job green.
  - Review round done; left for later: transitive mount slaves, the 32-bit inode in socket diagnostics (moot while ports come from /proc/net), the PID gap between logind's inhibitor list and its pidfd, multi-device btrfs, the hand-run --socket path.
  - Ready for the coordinator's review and the reviewers' second read.
- 2026-12-18T16:12Z Correction to the last line: f8a7856f is the head of base/who, and base run 50326825356 on it is green.
- 2026-12-18T16:20Z Second outside readings of the fixed code (f8a7856f, run 50326825356 green, W1 to W16 pass), read by the coordinator:
  - both confirm most of the twelve earlier findings fixed (the peer check fails closed, nothing read under a caller's root before it is authorized, machine.slice refused, refused callers closed, the pidfd held through naming, the snapshot case, the unit as its own user) and both still hold it.
  - They agree on two: a look that could not be completed can still come back as nothing or gone (ports when one protocol's read fails, block devices whose metadata cannot be read, records that cannot be parsed, a process called gone when the look failed),
  - and the 10 s deadline does not cover the whole call.
  - Gemini adds three: a bind mount of a folder passed as a descriptor still matches the whole file system by device; one user's process with an overlong maps or mountinfo line fails everyone's calls;
  - lookups can block on FUSE or network file systems. Round three asked, with direction for each and unit tests for the failure paths; then a last reading limited to these items.
  - Settled by the coordinator: a unit of system.slice that does not run as root gets what the desktop gets, not what root gets (least privilege; none of the eight such units in the image needs more)
- 2026-12-18T16:21Z Round three started: read both round-two reviews (build/who-review/round2). Working the coordinator's six must-fix items and the small should-fix items on base/who.
- 2026-12-18T16:28Z Round three plan (state for a restart): merged origin/main at 4ae3ff5d (accounts.py/accounts.yml conflicts resolved, both sides kept).
  - Code: (1) whole-file-system match only for a host-verified mount with root / and its device;
  - (2) maps/mountinfo read as capped fields, an overlong path cut and matched by its beginning or by identity, never an error; readlink ENAMETOOLONG handled;
  - (3) lookups walk one component at a time and stop before looking into a folder whose host mount is not a local file system;
  - fs type of a held descriptor by its device (fstatfs would ask a CIFS server or a FUSE daemon);
  - (4) one Deadline per call through every collector, permits with a root reserve and a per-user cap;
  - (5) collectors return errors (sockets per family, block_family, inhibitors, maps, mountinfo, identify). Then W tests and spec.
- 2026-12-18T16:46Z Third round pushed as c3b4c4b8 (merge of main at 4ae3ff5d first): items 1 to 6 coded;
  - crate unit tests 27 pass as a user and as root in the build machine (new: whole-fs rule, family/sockets/inhibitors/maps/mountinfo strictness, gone only when ended, deadline in the middle, final check before the answer, permits with a root reserve, lookups that stop before FUSE, long fields cut).
  - Dry runs: a stopped FUSE server answers in ms, a 18 KiB maps line and 20 KiB mountinfo line fail nothing, bind mounts matched by path.
  - W11 now through dm-crypt plain; W17 to W19 added; W15/W16 assert their descriptions. Waiting on base run 50341572941.
- 2026-12-18T17:22Z Base run 50341572941 on c3b4c4b8: W1-W10 and W12-W19 pass.
  - W11 failed: block_family took sysfs's uevent file next to a disk's partitions for an error (its 'partition' child gives ENOTDIR), so every disk query was Failed, as intended for an unreadable family, but wrongly.
  - Fixed in e9e2019f (local, unit test now has the device's own files and walks the build machine's real /sys/dev/block; 27 pass as user and root).
  - Cost there: median 16 ms, max 35 over 61 calls; 150k descriptors 1.3 s / 1.1 s; memory peak 132 MB. fusermount3 is setuid root in the image, user_allow_other off.
  - Waiting for the rest of the run before pushing, so as not to cancel it.
- 2026-12-18T17:33Z Run 50341572941 ended: every part green but W (W11, the sysfs fault above). Pushed e9e2019f; waiting on base run 50350404827.
- 2026-12-18T18:19Z Base run 50350404827 on e9e2019f green (44.8 min), all parts; W1 to W19 pass, W11 through the dm layer.
  - Cost: 150k descriptors 1.3 s (its file) / 1.1 s (another file); memory peak 132 MB under MemoryHigh 192M. Round three ready for review; reported to the coordinator.
- 2026-12-18T18:31Z Coordinator asked that the build run the unit tests. Done in 0b?: who.bst runs os/who/test-count (cargo test --lib in the sandbox; skips print 'skipped: needs ...', counted; build fails below 27 run).
  - Local bst build of rouge/who.bst: sandbox is uid 0 without capabilities, own PID namespace, /tmp tmpfs, no /sys, no grep/awk/flock;
  - first run 3 tests failed for the machine (flock(1) missing, PID 1 is bwrap, root on the staging dir), fixed without skips; now 27 ran, 1 part skipped (sysfs).
  - Committed locally, not pushed: waiting for the coordinator's must-fix list to go in one base run.
- 2026-12-18T18:31Z (Correction to the previous line: the commit is 7110111c, local on base/who.)
- 2026-12-18T21:00Z Third reading (limited to round three's items): Gemini confirms the bind-mount match, the deadline, the walk permits and the strict collectors fixed, and judges the choice not to use fstatfs sound;
  - it holds on two faults the fixes opened:
  - the walk by parents for a descriptor too deep to name is repeated for every descriptor with no memory (a user with a deep folder open many times makes every folder query time out),
  - and the step-by-step lookups are repeated with no cache (a second way to time out, and a weak timing signal of whether a path exists in a folder the caller cannot enter).
  - Astra's reading did not run for two and a half hours by the coordinator's fault (its first prompt forbade the commands it reads files with; the second start waited on an open input); started again.
  - Unit tests now run in the element's build (27, with a floor), committed on the branch and held for one run with the last fixes
- 2026-12-18T21:02Z Astra's last reading read by the coordinator: the bind-mount match and the overlong records fixed;
  - one must-fix: an open regular file beneath a folder too deep to name is left out of a folder's answer, which can then be a successful empty list.
  - Sent to the agent with the last round: 'cannot tell whether this is beneath the target' becomes a third result, returned as a holder with how 'unexamined', per process, the same outcome as a process that exceeds its work budget.
  - Its other items go to the hardening list
- 2026-12-18T21:12Z Round three's last fixes pushed as d50b000a (with origin/main merged and the unit tests in the build, 7110111c): per-process budget 200,000 steps and per-user 400,000 a call, over it the process is a holder 'unexamined';
  - deep entries decided by mount, walked up once a call (memo), or 'unexamined' (Astra's must-fix);
  - host lookups cached per call with dead prefixes, and only where the covering host mount has the entry's device (Gemini 1 and 2).
  - 30 unit tests: local user 29+1 skipped (root), root 30, local bst build of who.bst 30 ran. W18 now one process per way, W20 new (heavy user vs root and desktop), W15 adapted.
  - Waiting on base run 50389230359 (usual length about 45 min).
- 2026-12-18T21:17Z Pushed d23c8dfd (test only: the W18 mapping process keeps no descriptor), which cancelled run 50389230359 about 12 minutes in, before any test.
  - A local dry run of W18 and W20's processes against the new service gave the expected answers (deep: mapped / unexamined / working folder / open; heavy processes unexamined for another folder, open for their own; about 0.4 s a call).
  - Waiting on base run 50389962686.
- 2026-12-18T21:54Z Base run 50389962686 on d23c8dfd: W1 to W19 pass;
  - W20 failed only because two of its five processes did not start (the 3,000-descriptor one hit the user unit's limit of 1,024; the mirror one, cause not recorded).
  - The budget behaved: root's and the desktop's answers in about 2 s with the three heavy processes 'unexamined'.
  - Fixed in c6a0d1dd [skip ci] (raises the limit, records why a process did not start); short W loop 50396243163 running.
- 2026-12-18T22:15Z Short loop 50396243163: W1-W19 pass; W20's mirror process did not start (Python's mmap keeps a descriptor per mapping: EMFILE at 1,024). Fixed in the next [skip ci] commit; short loop again.
- 2026-12-18T22:34Z Short loop 50399779997 on 30d94db9: W1 to W20 pass.
  - W20: root's and the desktop's answers at the same time in about 1.2 s each, the three heavy processes 'unexamined', the deep and mirror processes not named;
  - root's answer for the hostile user's folder 48 ms. W9 median 10 ms, max 13; W15 18 ms and 281 ms; memory peak 175 MB under 192 MiB.
  - Final base run on the head commit: 50402598634 (dispatched).
- 2026-12-18T22:40Z Coordinator: the owner's direction is that D88 is a principle for the system's dialogs, not a service; rouge-who is parked (not merged), to be reworked as a library later.
  - Finishing this round to green on base/who only: short loop 50399779997 green (W1 to W20); base run 50402598634 on head 30d94db9 running.
- 2026-12-18T22:41Z Direction changed by the owner on 2026-12-18: 'I don't think I said we needed a whole dedicated service for that.
  - This was more of a guiding principles for OS dialogs (like deleting a file in the files app). Do we need a whole background service for that?'
  - The coordinator's answer: no. The service was the coordinator's design, not the owner's request;
  - the principle is met by a library that a system app runs with the user's own rights about the user's own programs, and by saying 'in use by another user or the system' for the rest.
  - The last round is being brought to a green state on base/who and then parked there, not merged; the rework as a library waits, probably in the desktop layer (specs/os-plan.md)
- 2026-12-18T23:18Z Base run 50402598634 on head 30d94db9 green (W1 to W20 included). Then 'parked' status line written into spec 32 section 1.2 (owner's direction), commit [skip ci] on base/who, specs only.
  - Round finished; service not merged. Reported to the coordinator.
- 2026-12-18T23:18Z Coordinator: the last round is green on base/who (base run 50402598634 on 30d94db9, every job, W1 to W20; spec status in ad02d73c).
  - Parked there, not merged, as the owner directed: no dedicated service in the image. The branch stays (not merged, so not deleted).
  - What is worth keeping for later: the rule from a process to an app and the bounded walk, as a library a system app runs with the user's own rights (probably the desktop's layer), and the caller check for brick 5 (T213).
  - The agent's remaining hardening list is in its last report and matters only if the service form returns
- 2026-12-18T23:18Z blocked: parked on base/who (green, not merged): the principle needs no service; rework as a library later
- 2026-12-27T11:51Z Wanted again, now as a library: Kit's message "in use by …" for ejecting a disk (T2034, T111) needs the holder's name, found by the desktop's own program as the person, with no service. It starts after the trial of T2034 and lands together with the disk service.
- 2026-12-29T00:36Z Taken up again, as a library and not as a service (the owner, 2026-12-18): the desktop's own program finds, with the person's rights, which of their apps holds a disk, a folder or a file.
  - First a page with the form of the answer and examples, for the desktop's dialog (T111). Then the code.
- 2026-12-29T00:39Z First page written: the form of the answer with examples, for the desktop's dialog. A Rust crate run by the desktop's own helper, as the person. No code yet: the page goes to the desktop's coordinator.
- 2026-12-29T00:39Z started
- 2026-12-29T00:39Z The page is written: a library inside the desktop's own helper answers with the apps that hold a disk, each once, and says when it could not look at everything. It is with the desktop's coordinator; the code comes after their answer.
- 2026-12-29T00:39Z unblocked
- 2026-12-29T00:40Z The desktop's coordinator agrees; the library is being written. First version: which apps hold a folder of a disk. An app that was only handed a file there is the second piece, and a question about a single file comes when a dialog needs it.
- 2026-12-29T01:07Z The library is written (os/who), committed locally and not pushed. Its tests pass in the build machine, those with real app units, the document portal and a disk that does not answer among them. One look: 2 ms on an idle machine, about 0.1 s with 2,000 more processes. Waits for the coordinator's reading.
- 2026-12-29T01:13Z The library's commits are ready for the coordinator's reading; the repository's source checks pass with them.
- 2026-12-29T01:14Z The library is written and read: 458 lines, and one look takes a few hundredths of a second on a busy computer. A disk that no longer answers does not hold it up. After one small repair it goes on its branch, and the desktop takes it in.
- 2026-12-29T01:25Z The reading's one repair is in: a long mount list is read whole, with a test. Two local branches are ready for the coordinator to push.
- 2026-12-29T01:26Z The library is pushed for the desktop to take in: base/who-library, with what the desktop's side has to do in os/who/README.md.
  - A list of mounts of any length is read whole now. Its own workflow runs for the first time.
- 2026-12-29T01:34Z The workflow's first run was red by a test that needed a newer Python than the runner has. The test is corrected, passes in the build machine and still fails when mappings are not looked at. Ready for the coordinator to push.
- 2026-12-29T01:39Z The library's own workflow is green (run 52426303954), with the tests that mount a disk: one that does not answer, one behind a list of more than a megabyte of mounts, one seen at another place.
  - Next is the desktop's side, which builds on it.
- 2026-12-29T19:22Z Spec 32 now says what is built (the os/who library, folders on a disk) and that the service was given up; a file, a port, a lock and a device are not built. On base/papers 6aabb7ea92, for the coordinator's reading.
- 2026-12-29T19:34Z Coordinator: the spec's text on who holds a thing is read and on main. The service is given up, a library does it; a file, a port, a lock and a device wait for a dialog that needs them.
- 2026-12-29T19:34Z checked: A design for how any part of the system finds who holds a file, a port, a device or a lock and names it as an app, including what is said when there is no app to name (Q203).
- 2026-12-29T19:34Z checked: Checked by the coordinator and on main.
- 2026-12-29T19:34Z done
