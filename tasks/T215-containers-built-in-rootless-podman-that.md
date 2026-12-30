---
id: T215
title: Containers built in: rootless Podman that real images run on, tested in every build
status: in-progress
owner: os coordinator
area: os
created: 2026-12-18
updated: 2026-12-29T18:21Z
blocked: Waits for the links between apps and environments (T2356): the socket is handed to a linked editor there
---

## Goal

Brick 7 of the plan (specs/os-plan.md). The owner, 2026-12-18: 'we're going to need robust, builtin container support. Probably through podman? We can discuss the details.'

It is also the ground under pillar 6 (all dev environments run in containers; no terminal on the main system) and, later, under the agents' environments (spec 05).

Where the image stands, measured on the lab desktop the same day:
- Podman 6.2.1 is in the image with crun, conmon, netavark, pasta and fuse-overlayfs;
- a signed-in user ran a container, with its storage inside the user's folder (config/xdg/data/containers) and nothing written at the folder's root;
- but accounts have no subordinate user and group ranges, so Podman falls back to a single mapping, which breaks most real images (anything that installs packages or has more than one user inside).

Nothing tests containers in a build.

To design with the owner before building:
- who containers are for first (dev environments; services of other teams; agents later),
- what the user touches since there is no host terminal (the desktop's terminal opening straight into an environment),
- compatibility with Docker's tools (the per-user API socket, compose, dev containers in editors: this is also the clean answer to editors from Flathub that today ask for host commands, T091),
- the graphics card inside a container (Nvidia through CDI),
- system-wide containers or per-user only,
- where images come from and which are trusted,
- and how container storage is counted against the space set aside for a user's folder.

## Choice

Containers are the next brick, and the task starts with your choices. Seven points, each with my lean. Answer point by point, or take the leans.

C1. Who they are for first.
Lean: dev environments. Other teams' services stay OS services (brick 5), and agents' environments come later on the same ground.

C2. What a person touches, since the main system has no terminal.
Lean: the desktop's terminal opens straight into an environment. Each account gets one default environment, made the first time a terminal is opened; more can be added.

C3. Docker's tools.
Lean: yes. Podman's per-user API socket is on, so docker, compose and editors' dev containers work against it unchanged. It is also the clean answer for editors from Flathub that ask for host commands today.

C4. The graphics card inside a container.
Lean: yes, Nvidia included, through the standard device description (CDI) that the image generates at start. Asked for per container, never given by default.

C5. System-wide containers, or per person only.
Lean: per person only for now. Nothing of the system runs in a container.

C6. Where images come from.
Lean: any registry a person names, as with Docker. A short name (ubuntu, node) resolves to Docker Hub, because every guide assumes it. No trust list of ours for now.

C7. Storage.
Lean: inside the person's folder, as today, so it counts against that person's space with no rule of its own. Deleting the account deletes its images.

What starts without waiting for you: every account gets its own subordinate ID ranges (without them most real images fail), and a container part in every build's VM tests.

1. Take all seven leans
2. I answer point by point

## Answer

- 2026-12-22T12:47Z option 1: Take all seven leans; C2: I'm not sure we'll have a "desktop terminal". The terminal will probably be scoped to a dev environment or something, and open within that scope. Or we'll ship a dev-env aware terminal. There's also the question of how UI apps will interact with dev envs. Something like VSCode: could we allow flatpak apps to run their own podman containers (with similar sandbox at least) and manage only their own containers?

## Done when

- [x] The owner's choices on the points above recorded as a decision
- [x] Every account has its own subordinate ID ranges, kept across restarts; real images run rootless (a package install inside, several users inside)
- [x] A container part in the VM suite of every build: run, build, network and published ports, a folder of the user shared in, limits, sign-out with containers running, storage inside the user's folder only
- [ ] The per-user API socket and what a sandboxed editor needs to reach it, without host commands
- [x] The graphics card in a container on the lab desktop (Nvidia)

## Log

- 2026-12-19T09:41Z From the services brick (T213): the caller check classes a process of a person's rootless container as that person when the service's socket is shared into the container (subordinate IDs are refused).
  - Whether containers get a class of their own in the rule, as a restriction, is decided here with the containers design
- 2026-12-21T23:27Z asked: Containers are the next brick, and the task starts with your choices. Seven points, each with my lean. Answer point by point, or take the leans. C1. Who they are for first. Lean: dev environments. Other teams' services stay OS services (brick 5), and agents' environments come later on the same ground. C2. What a person touches, since the main system has no terminal. Lean: the desktop's terminal opens straight into an environment. Each account gets one default environment, made the first time a terminal is opened; more can be added. C3. Docker's tools. Lean: yes. Podman's per-user API socket is on, so docker, compose and editors' dev containers work against it unchanged. It is also the clean answer for editors from Flathub that ask for host commands today. C4. The graphics card inside a container. Lean: yes, Nvidia included, through the standard device description (CDI) that the image generates at start. Asked for per container, never given by default. C5. System-wide containers, or per person only. Lean: per person only for now. Nothing of the system runs in a container. C6. Where images come from. Lean: any registry a person names, as with Docker. A short name (ubuntu, node) resolves to Docker Hub, because every guide assumes it. No trust list of ours for now. C7. Storage. Lean: inside the person's folder, as today, so it counts against that person's space with no rule of its own. Deleting the account deletes its images. What starts without waiting for you: every account gets its own subordinate ID ranges (without them most real images fail), and a container part in every build's VM tests. (1: Take all seven leans; 2: I answer point by point)
- 2026-12-21T23:27Z started
- 2026-12-22T00:52Z Coordinator: the part that needs no decision of the owner's is started with an agent on base/containers: subordinate ID ranges for every account, and a container part in the VM tests, written first and seen to fail. Nothing that depends on C1 to C7 is built. Its pushes name their jobs; the full run is batched by the coordinator
- 2026-12-22T00:57Z Started (delegated agent): worktree build/worktrees/containers, branch base/containers. Reading /etc handling, the shadow tools and the account service first.
- 2026-12-22T00:58Z What the image does today (read in the sources):
  - /etc is a transient overlay in memory (bootc setup-root-conf.toml, mount = transient); /var is a tmpfs. Anything written to /etc is gone at the next start.
  - The image ships empty /etc/subuid and /etc/subgid (freedesktop-sdk's shadow element creates them).
  - newuidmap and newgidmap (shadow 4.20.4) get cap_setuid+ep and cap_setgid+ep in freedesktop-sdk's shadow initial script; the integrity state check prints them, and swap-kernel checks they survive flattening. No setuid bit needed.
  - nsswitch.conf has no subid line, so shadow reads the two files; Podman reads them too.
  - systemd 261.5 has no support for subordinate ranges in its user database (checked its source); its UID table leaves 0x70000000 to 0x7FFDFFFF unused.
  - Sign-out ends the user's slice, but waits only for processes with the account's own ID: a container process running as a subordinate ID would not be waited for.
- 2026-12-22T00:58Z Proposal: where the ranges live and how they are given.
  - A (lean): the account service writes /etc/subuid and /etc/subgid at its start and after every change to the records, from a fixed rule on the account's ID: start = 0x70000000 + (ID - 1000) x 65536, 65536 IDs. That is spec 04's existing row ('generated each boot from a fixed rule on the UID').
  - It sits in systemd's unused block, clear of system users, dynamic users, nspawn's and nsresourced's container ranges and the foreign range, and below 2^31. It covers IDs 1000 to 5093 (4094 accounts at once); an account above that gets no range, and this is logged.
  - Nothing new is stored, so there is no new format and nothing for a rollback to misread. The same ID gives the same range after a restart, an update, a rollback, and a folder taken back in.
  - Reuse: an ID given out this boot goes to no new account until the next start (a list in /run). Outside a folder, only memory file systems can hold the old account's files.
  - B: ranges given out and stored in the machine area. Any slot can be used, but it means a new stored format and a rollback hazard, and a folder taken back in would no longer match its files.
  - C: a libsubid NSS module of ours. It needs no file, but it is a new library loaded into a program with file capabilities. Out.
  - D: systemd's user database: nothing in 261.5.
- 2026-12-22T01:07Z Each check seen to fail on today's main image: base run 50929931264, aarch64 TEST image in a local VM (os/tools/mac-vm), guest script os/tests/containers-guest.py run by hand.
  - CT1: /etc/subuid is empty; podman unshare's uid_map is the single line '0 1001 1', and Podman says: 'no subuid ranges found for user ct1 in /etc/subuid ... Using rootless single mapping into the namespace. This might break some images.' The capabilities are there: newuidmap cap_setuid=ep, newgidmap cap_setgid=ep.
  - CT2: podman build fails at its RUN step with 'chown: changing ownership of /data/by-1000: Invalid argument'. No image, no container with several users.
  - CT3: there are no ranges to compare, so the overlap checks fail; newuidmap refuses even the account's own range (it has none).
  - CT5 and CT6: no image to run, so no container is running at sign-out. The storage place and the folder's root were already right.
  - CT7: after ct2 (ID 1002) is wiped, a new account ct3 gets ID 1002 again in the same boot: today an ID is reused at once.
- 2026-12-22T01:21Z Pushed the test part alone to base/containers (0ea993d8, [skip ci]); one accounts job on main's image (base run 50929931264), parts CT: accounts run 50943830722, to see the checks fail through the real harness on x86_64.
  - Locally, the fixed service binary run in place of the image's (a drop-in in /run) passes CT1 to CT8 on the same aarch64 image, a restart included.
- 2026-12-22T01:22Z Pushed the service change (62fd3a53, [accounts]): base run 50943916461, the x86_64 image and the accounts jobs only (part CT is in the O job).
- 2026-12-22T01:34Z Accounts run 50943830722 (part CT alone, on main's x86_64 image from base run 50929931264, scripts from 0ea993d8) failed, as it should.
  - CT1 to CT8 failed for the reasons seen in the VM: no lines in /etc/subuid, a single mapping, the build's chown refused with 'Invalid argument', no image, so nothing to run or keep after the restart, and ID 1002 given again after a wipe.
  - The harness itself works: two boots in 109 s.
- 2026-12-22T02:25Z Base run 50943916461 (62fd3a53, [accounts]: the x86_64 image and the accounts jobs only) passed in 59.2 min.
  - Part CT passed in the O job (34.7 min for the whole job; CT itself 389 s with two boots). CT1 3 to CT8 had 48 checks; none failed. The short stress jobs and the verdict passed too.
  - Values seen: ct1 (1000) got 1879048192:65536, ct2 (1001) got 1879113728; podman unshare's uid_map was '0 1000 1' and '1 1879048192 65536'.
  - A layer's file chowned to 2000:3000 inside showed on the host as 1879050191:1879051191, and the container's process (1000 inside) as 1879049191.
  - newuidmap refused another account's range: 'uid range [1-65537) -> [1879113728-1879179264) not allowed'. Writing /etc/subuid was refused.
  - Sign-out with two containers up took 5.2 s and left no process. After ct2 (1001) was wiped, ct3 got 1002 and 1879179264. After the restart, the ranges and the files' IDs were the same.
  - Recorded, not judged: Podman's lock /dev/shm/libpod_rootless_lock_UID stays after a sign-out until logind lets the user go, a few seconds later. A sign-in within that time logs errors while Podman refreshes the containers that the sign-out ended; the command still runs.
  - Not done: a full run (no job named) is the coordinator's to batch. The updates suite was not run, and update or rollback with ranges was not tested in a VM.
- 2026-12-22T02:25Z Correction to the entry above: 'CT1 3 to CT8' should read 'CT1 to CT8' (48 checks in all).
- 2026-12-22T02:27Z Coordinator: the agent's report read, and the rule's file (os/accounts/src/subid.rs on base/containers, 62fd3a53). Every account gets 65536 subordinate user and group IDs from a fixed rule on its ID (0x70000000 + (ID - 1000) * 65536, in the block systemd leaves unused, 4094 accounts), nothing stored; the service writes /etc/subuid and /etc/subgid at its start and after each change. Part CT (8 groups, 48 checks) failed on main's image and passes on the branch (run 50943916461, the accounts jobs named).
  - The diff of the service's sources is with both outside harnesses now (privileged code that any local process can reach), from an empty folder outside the repository.
  - My rulings so far, for the round that follows the readings: when the list of IDs given this boot cannot be written, creating the account is refused, not logged and carried on; the numbers are a format and get a decision record; spec 26's lines on IDs and on sign-out are mine to change at the merge
- 2026-12-22T02:33Z Coordinator: both outside readings are in (kept untracked under build/containers/review). The first confirmed the arithmetic and the block against systemd 261's sources and said it would not look for ways around the isolation; the second did that reading. Checked against the code and the lab machine before ruling:
  - the account name rule already refuses numeric names, ':' and newlines when a record is read, so the injection cases are not reachable today;
  - the unit has no RuntimeDirectory, so a restart of the service does not empty the list of given IDs;
  - /var is in memory and the product's journal is volatile, so nothing outside a folder is keyed by an ID across a restart (the TEST image's kept journal is the one exception).
  - Rulings for the fix round: a stride of 0x40000 between accounts (room to grow a range later; 1023 accounts, IDs 1000 to 2022); no account is created without a range; the list of given IDs and the two files fail closed; a second lock on names in the files; sign-out treats an unreadable /proc as an error and does not wait for zombies; a check of systemd's own ranges in the guest. Declined with reasons: cleaning journals and core dumps at deletion, sparing root processes that hold a user's ID, a tag on the folder
- 2026-12-22T02:34Z Fix round on the two outside readings (the coordinator's rulings R1 to R8). Merged origin/main into base/containers. Each check that changes behaviour is written first and seen to fail on 62fd3a53.
- 2026-12-22T02:35Z Unit checks written first, run on 62fd3a53's code (only behaviour-preserving extractions: free_id, pids_in with the proc root as a parameter): 8 fail, each for its ruling.
  - R1: the_rule_is_fixed (range(1001) is 1879113728 where the stride of 0x40000 wants 1879310336), ranges_overlap_nothing, and the golden strings in two files tests.
  - R2: an_account_id_is_given_only_inside_the_block (free_id gives 2023 when 1000 to 2022 are used).
  - R5: a_name_that_could_be_misread_gets_no_line (the record named '1000' gets the line '1000:1879113728:65536').
  - R6a: a_proc_that_cannot_be_read_is_an_error (an unreadable /proc gives an empty list).
  - R6b: a_zombie_is_not_waited_for (zombie 11 and dead 12 are listed).
  - R8: range(u32::MAX) and range(999) were already None, so there is no failing check; they are added as guards.
- 2026-12-22T02:55Z Guest checks run on main's aarch64 TEST image in a local VM, with 62fd3a53's service (built with the test hook) put in by a drop-in in /run.
  - R1: CT1's lines (the dev account is 1000 there, so ct1 is 1001: 1879113728 where the stride of 0x40000 wants 1879310336), and, from the same cause, CT2's owners from the host, CT3's newuidmap control and CT6's 'a process in the range before'.
  - R3 (order) and R4, new part CT9: at the creation's first step (the test hook) the list held 1000 to 1003 and the new account got 1004; no lines for it in either file. With the list bound over by a copy (a rename onto it fails), and then with /etc/subuid bound over, every create succeeded (ct7, ct8, ct9). The files' mode set to 0600 stayed 0600 after a refresh.
  - R3 (restart), CT7: did NOT fail on 62fd3a53. After the wipe and a restart of the service the new account got 1003, not the wiped 1002: the old code already kept the list in /run and read it back. The check stays as a guard.
  - R7: passes on both (systemd's ranges from userdbctl's boundaries: container 524288 to 1879048191, foreign 2147352576 to 2147418111). The image ships no systemd.pc; userdbctl prints the compiled values, and that is the source used.
- 2026-12-22T03:04Z Fixes in, checked in the local VM with the new service: CT1 to CT9 pass (CT4 and CT8 after a reboot).
  - CT9: at the creation's first step the new account's ID (1006) was already on the list and its lines in both files. With the list blocked: 'the list of given IDs could not be written (... Device or resource busy); no account was created'. With /etc/subuid blocked: the create refused, the wipe went through, the next create refused too; after a refresh the wiped line was gone and the create succeeded. Mode 0600 repaired to 0644.
  - Unit tests: 12 of 12 in subid and procs. The 38 that fail in the OrbStack machine fail the same on 62fd3a53 (that machine has users in the account range); unchanged.
  - R4: the files are written before the point of no return (before the first step of the creation), not undone afterwards.
  - Pushed ec922995 to base/containers with [accounts]: run 50959590266.
- 2026-12-22T03:08Z Merged origin/main again (5b85fe66, T320's CI cuts). Part CT goes in short-1, the shortest accounts job after a build: 21.6 minutes in base run 50953214811 (short-2 22.0, short-3 23.6, O 24.8). CT took 389 s in base run 50943916461, before CT9 was added. With mode full it goes in O, like F4 and SV, and parts=["CT"] still runs it alone.
  - Pushed ad0c04fe with [accounts]: run 50960151244. That push cancelled run 50959590266 (ec922995) about 20 minutes in.
- 2026-12-22T04:05Z Base run 50960151244 (ad0c04fe, [accounts]): success, 55.9 min.
  - Part CT in short-1 passed, all nine checks (CT1 to CT9, 62 of 62 sub-checks), in 414 s with two boots.
  - ct1 got 1879048192 and ct2 1879310336 (stride 0x40000). After the wipe and a restart of the service, ct3 got 1002. At CT9's paused first step the new ID was already on the list and in both files. With the list blocked the create was refused. The mode was repaired to 0644.
  - Job times: short-1 32.1 min (21.6 in base run 50953214811 before CT), O 24.4, short-3 24.6, short-2 22.7. short-1 is now the run's longest accounts job by 7.5 minutes.
  - Local VM and builds deleted.
- 2026-12-22T04:07Z Coordinator's two changes, started. Merged origin/main (54 commits; nothing in accounts.yml, integrity_groups.py or ci-plan changed since the last merge, only kit.yml among the workflows).
- 2026-12-22T04:09Z The coordinator's two changes are made:
  - CT is a job of its own after a build, beside short-1 to short-3; with mode full it runs in O. The verdict now requires a result for each of CT1 to CT9 whenever CT ran. os/docs/ci.md has a table of the accounts jobs and their measured times.
  - R6d: anything started by the slice's stop goes round the ending loop again within the same 15 s, and is an error only at that bound. The loop takes a small trait, about 25 lines rearranged, so two unit tests drive it with a fake clock. 14 of 14 unit tests pass in subid and procs.
  - take() documents that an ID reserved by a failed creation stays reserved until the next start.
  - ci-plan self-test: all passed. test_harness: 40 tests OK. Pushing for the full run, no job words.
- 2026-12-22T04:10Z Full run started: 50969462672 (564f090a).
- 2026-12-22T04:17Z Added from the coordinator's organization review: rouge/accounts.bst now runs the crate's unit tests (cargo test --release --frozen) after its build, as the service skeleton's element does. The test hook's element does not run them.
  - Checked locally first, as root in a user and mount namespace with a two-line /etc/passwd and /etc/group (as in the build sandbox): 120 passed, 0 failed, 42 ignored (those need root, dm-crypt or btrfs, and say so). The 38 that fail in the OrbStack machine fail only because it has a user at 1000. No #[ignore] added.
  - Compiling the test binary after the build took 6 s there, and the tests ran in 5.7 s.
  - Pushed 7d? to base/containers with no job words; this push cancelled the full run 50969462672, about 15 minutes in.
- 2026-12-22T04:19Z Correction to the last entry: the commit pushed is 08d32e50, and its full run is 50970683384.
  - The rule of T424 reached me after both full-run pushes. 564f090a started run 50969462672; 08d32e50 cancelled it about 15 minutes in.
  - So the full run took two pushes instead of one, and I counted no runs before them. Counted once afterwards: 4 base runs in progress, mine included.
  - No more pushes from me for this round.
- 2026-12-22T04:32Z Full run 50970683384 (08d32e50) failed in the image jobs, in rouge/accounts.bst's new cargo test.
  - 119 passed, 1 failed, 42 ignored on x86_64, aarch64 and the products job alike.
  - The failure is record::tests::a_record_cannot_name_a_system_account. It expects 'root' in /etc/passwd, which the build sandbox's /etc/passwd lacks (my local namespace check had a root line).
  - That one test is marked #[ignore] with the reason, assertions unchanged: de7cf7bc.
  - The element's commands took 1:07 to 1:28, the tests themselves 11 to 16 s.
  - Before pushing, counted the base runs in progress (T424): 4, none mine (kernel-74, main, audio-dsp, kit-pins). Waiting ten minutes, then counting again.
- 2026-12-22T04:39Z Second count after ten minutes: 4 base runs in progress (kit-pins, update-back, kernel-74, main). Waiting again. Per the coordinator, main is not merged again (Linux 7.4).
- 2026-12-22T04:46Z Third count: 5 base runs in progress (audio-dsp, kit-pins, update-back, kernel-74, main). Waiting again.
- 2026-12-22T04:53Z Fourth count: 5 base runs in progress (the same five). Waiting again.
- 2026-12-22T05:00Z Fifth count: 5 base runs in progress (the same five). Waiting once more; at the sixth I push anyway, as the rule says.
- 2026-12-22T05:07Z Sixth count: still 5 base runs in progress, after about an hour of counting. Pushing anyway, as the rule allows, and saying so here.
  - Pushed de7cf7bc with no job words, without merging main again.
- 2026-12-22T05:09Z Full run: 50978105121 (de7cf7bc).
- 2026-12-22T05:54Z Full run 50978105121 (de7cf7bc): success, 43.8 min. Every job green, aarch64 included; integrity, updates, lint and accounts.
  - Accounts jobs: CT 12.3 min, O 21.5, short-1 24.4, short-2 22.6, short-3 26.2. The CT job ended first.
  - CT1 to CT9 pass, 62 of 62 checks, 424 s with two boots.
  - The unit tests ran in rouge/accounts.bst on both architectures and in the products job (119 pass, 43 ignored with their reasons).
  - The worktree is clean at de7cf7bc. Nothing else is pushed.
- 2026-12-22T05:55Z Coordinator: the full run is read (50978105121 on de7cf7bc: every job green, 43.8 min; CT1 to CT9 pass in their own job of 12.3 min) and the fix round's diff too (the rule with its gap, failing closed on the list and the two files, the second lock on names, /proc that cannot be read as an error, zombies not waited for, the ending loop that goes round again for what the stop started). Nothing to correct.
  - The merge is prepared with its record (D198), the edits to specs 04 and 26, and the plan's row; it is pushed with the desktop image's merge, one run on main for both.
  - One thing kept for later: the unit test a_record_cannot_name_a_system_account is now ignored everywhere, since the build's sandbox has no root line in its user list; it should read a list given to it instead of the system's, so that it runs again (T428)
- 2026-12-22T07:46Z Coordinator: main's run on the merge is read (50990693017, every job green, CT in its own job). Seen on the lab PC on main's published image: as the dev account, podman 6.2.1 pulls and runs a public image rootless (crun, netavark, overlay), and the account's ID map is 0 to 1000 and 1 to 1879048192 for 65536, as D198 says. The branch and its cache entries are deleted
- 2026-12-22T12:47Z answered: option 1 (Take all seven leans); C2: I'm not sure we'll have a "desktop terminal". The terminal will probably be scoped to a dev environment or something, and open within that scope. Or we'll ship a dev-env aware terminal. There's also the question of how UI apps will interact with dev envs. Something like VSCode: could we allow flatpak apps to run their own podman containers (with similar sandbox at least) and manage only their own containers?
- 2026-12-22T12:49Z checked: The owner's choices on the points above recorded as a decision
- 2026-12-22T12:49Z checked: Every account has its own subordinate ID ranges, kept across restarts; real images run rootless (a package install inside, several users inside)
- 2026-12-22T12:49Z checked: A container part in the VM suite of every build: run, build, network and published ports, a folder of the user shared in, limits, sign-out with containers running, storage inside the user's folder only
- 2026-12-22T12:49Z Coordinator: the owner's answer is recorded as D400, with a spec for containers (specs/37-containers.md) and the plan's row.
  - Six leans stand. The second is changed by the owner's remark: no terminal of the desktop is assumed; a terminal is scoped to a dev environment, or the terminal we ship knows about them.
  - The owner's question (could a Flatpak app run and manage only its own containers, in a similar sandbox) is Q181 and has a trial of its own, T475, placed before the socket is turned on: the socket is the whole of a person's power, so what it is given to is decided first.
  - Left on this task: the per-user socket for the person's own tools, and the graphics card in a container on the lab desktop
- 2026-12-22T14:29Z Coordinator: nothing running on this task now. Its trial of containers for sandboxed apps (T475) has its answer with the owner; what is left here is the graphics card's device description (C4) and removing root's API socket from the presets, both batched with the next change to the image
- 2026-12-22T18:29Z Coordinator: root's API socket is out of the presets since the desktop pin's merge (65d8a8a5, main's run in flight). Left: the per-user socket for sandboxed apps (the owner's answer on T475) and the graphics card. Read on the lab PC today for the card: Podman looks for device descriptions in /etc/cdi and /var/run/cdi and neither exists; the image has the driver's nvidia-smi, its GL, EGL and management libraries and the device nodes, but no tool that writes a description. So C4 is a small generator of ours that writes one at start on a machine with the driver, from the image's own list of the driver's files; not started, it waits behind the bricks
- 2026-12-22T22:29Z OS coordinator: no work on it today since the morning. Where it stands: the per-user socket waits for the owner's answer on containers for sandboxed apps (T475, in the inbox); the one piece that waits for nobody is the description of the Nvidia devices for containers (a small generator of ours: the image has the driver's tools and libraries but no generator and no description folder, read on the lab PC). It is next after tonight's three landings and Files, as a trial on the lab PC first
- 2026-12-26T10:17Z blocked: Both open items have a task of their own. The socket for an app linked to an environment is part of T826, which has a question with the owner. The graphics card in a container is T1562: built and tested, it waits for its second outside reading (T1487).
- 2026-12-28T11:19Z checked: The graphics card in a container on the lab desktop (Nvidia)
- 2026-12-28T11:19Z blocked: Left is the socket for an editor that is linked to an environment. It is part of T826, which is being built in pieces.
- 2026-12-28T19:17Z The design of dev environments (T826) is done and on main (specs/43). What is left here is built with its first piece.
- 2026-12-29T18:21Z blocked: Waits for the links between apps and environments (T2356): the socket is handed to a linked editor there
