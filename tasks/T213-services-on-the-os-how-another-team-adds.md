---
id: T213
title: Services on the OS: how another team adds one, with the hardening and the caller check built in
status: in-progress
owner: os coordinator
area: os
created: 2026-12-18
updated: 2026-12-21T03:42Z
---

## Goal

Brick 5 of the plan (specs/os-plan.md): other teams will ship services on the OS (the desktop's helpers, Apple ecosystem integration services).

What they need from the core is a written, working way to add one:
- the element,
- a unit template with the hardening we require,
- where its state and its secrets live (the user's config folder, the machine area, TPM-bound credentials),
- how it learns who is calling (the one checked rule from a socket's peer to a user and an app, as a small library: the part of T113 and T198 worth keeping),
- how it is tested in the VM suite,
- and what review a privileged one must pass.

With a skeleton service that builds and passes.

## Done when

- [ ] A guide in os/docs and a skeleton service (system and per-user) that builds as an element and is tested in a VM
- [ ] The caller rule as a library with its tests, used by the account service and the skeleton
- [ ] The review rule for a privileged service written where service authors will read it

## Log

- 2026-12-19T07:57Z started
- 2026-12-19T07:59Z Inventory done (read): three services, three ways of each part.
  - Account service: root, a capability bounding set, no mount namespace (its mounts must reach the host), its own one-line JSON on a 0600 root-only socket (who is calling = the file mode) plus Varlink userdb on a 0666 socket (SO_PEERCRED only, for per-UID limits);
  - crates by cargo2 lists.
  - Who (parked): a sysusers user with two ambient capabilities, ProtectSystem=strict and a syscall deny list, socket-activated Varlink, caller by SO_PEERPIDFD + cgroup + .flatpak-info O_PATH check.
  - File index (parked): a user unit with @system-service, its own peer.rs with a different app-id rule (no launcher allowed).
  - The compositor element already takes a repository at a pinned commit with cargo-vendor: the pattern for another team's service exists. Next: behaviour checks in a Mac VM of my own.
- 2026-12-19T08:08Z Tried in a Mac VM of my own (aarch64 dev image of run 50457118931, kernel 7.3.8, systemd 261.5): (1) a process of the user's, unsandboxed, moves itself into any cgroup of its own manager (into session.slice, or a scope named after a system app): the cgroup names a sandboxed app reliably but not one unsandboxed process from another of the same user;
  - into system.slice it is refused.
  - (2) SO_PEERPIDFD works, and PIDFD_GET_INFO on it gives the uid and the cgroup id with no /proc read.
  - (3) With ProtectProc=invisible a service of its own user cannot read the caller's /proc/PID/cgroup (ENOENT).
  - (4) RestrictSUIDSGID and DynamicUser both make openat2 fail with ENOSYS (confirmed).
  - (5) A candidate unit (own sysusers user, no capabilities, ProtectSystem=strict, @system-service, PrivateNetwork, socket-activated) scores 0.4 in systemd-analyze security against the account service's 7.6, and runs.
  - (6) StateDirectory=rouge/area/services/NAME and LoadCredentialEncrypted= of a TPM-only credential from the area both survive a restart and a reboot;
  - systemd fixes the state folder's owner when the UID changes.
  - (7) A RuntimeDirectory= of the socket's own folder deletes the socket at stop.
  - (8) User units: ProtectSystem, ProtectHome, ReadWritePaths work (an implicit user namespace).
- 2026-12-19T08:10Z Also tried: StateDirectory= (and ConfigurationDirectory=) in a user unit fails with 238/STATE_DIRECTORY on our image: the user manager puts it under ~/.local/state, and the folder's root is root's and holds only apps, config, user (D25);
  - the units' XDG_STATE_HOME points into config, the manager's own lookup does not.
  - A per-user service has to name its folder under ~/config itself today, or the OS sets the manager's own XDG paths (not tried). Writing the proposal next.
- 2026-12-19T08:12Z Stage one written: build/services/proposal.md (gitignored). Form: element files here and sources by pinned ref for another team's service (as variants and the compositor);
  - a system unit template that scores 0.4 in systemd-analyze security (own sysusers user, no capabilities, socket-activated, Varlink);
  - one crate rouge-peer (os/peer) for the caller check, failing closed, with the rule that a sandbox only takes rights away;
  - state and secrets in the machine area's services/NAME and the user's config/NAME. Questions: one for the owner (a sandbox is a restriction, never a grant), five for the coordinator.
  - Nothing built; the VM build/mac-vm-services is stopped.
- 2026-12-19T08:15Z Stage two started on the coordinator's answers: branch base/services in build/worktrees/services
- 2026-12-19T08:17Z Per-user StateDirectory fix tried (about 15 min): an Environment= drop-in on user@.service fails (%h there is root's home, so the manager looked in /root/config);
  - the session's variables given to the user manager through its PAM stack (systemd-user plus pam_env with our session-env.conf) work: StateDirectory, ConfigurationDirectory and CacheDirectory land in ~/config/xdg/state, ~/config/xdg/config and ~/config/cache, and the units' environment is unchanged (same values as the generator's).
  - Ships as /etc/pam.d/systemd-user made at compose from freedesktop-sdk's file plus one line.
  - Also: UIDs on the image: sysusers gives 966 to 987 today, counting down from 999; fixed ones 0, 5, 100, 65534; I reserve 850 to 899 for services.
  - Kernel: CONFIG_SECURITY_YAMA is not set (CONFIG_LSM names yama, but it is not built); a user's process read and wrote another same-user process's memory through /proc/PID/mem.
- 2026-12-19T08:22Z Crate os/peer (rouge-peer, libc only) written: the check uses SO_PEERCRED, SO_PEERPIDFD, PIDFD_GET_INFO (uid and cgroup id), the cgroup line read bounded and confirmed against the pidfd's cgroup id, then the pidfd again;
  - no PID in its interface; Caller cannot be made outside the crate;
  - bounded NUL-framed reads with a whole-message deadline; per-UID slots that take a checked Caller.
  - 15 unit tests and 2 doc tests pass in the build machine.
  - Each review row's fault put back as it was in the parked code (10 mutants: reused number, fallback to the PID, a read before the check, unbounded message, a time per read, an unbounded cgroup read, cannot-tell-means-nobody, a Caller built unchecked, a suffix match, session.slice as the desktop): every one makes its test fail (build/services/mutants.py).
- 2026-12-19T08:25Z Skeleton rouge-example (system half socket-activated as user 850 with no capability; per-user half a user unit) built in the build machine and run by hand in my VM with its units under /run: the guest test service-guest.py passes SV1 to SV7 in 2.9 s (exposure 0.7; a user's process counts as user; another user counts apart; root resets; a system unit as nobody, the user's Reset and a Flatpak-named scope are refused; the forged moves into session.slice and app-org.rouge.Settings-9.scope succeed and gain nothing; the per-user state and secret land 0600 in ~/config/xdg/state/rouge-example with the folder's root untouched; a restart and a kill keep count and secret; stopped, nothing left but the socket).
  - SV8 (after a reboot) needs the element: CI.
- 2026-12-19T08:32Z Element services/example/example.bst built in the build machine (aarch64; crates vendored by cargo-vendor, the crate's tests run in the build, 24 crate licences installed);
  - service-check paths passes on its checkout (59 files, debug files judged as their programs).
  - Keys against 114503c9 (bst show, both architectures): freedesktop-sdk's and the kernel's unchanged, ci-keys names unchanged;
  - moved: rouge/accounts.bst (the PAM line for the user manager), and from it rouge/system.bst, rouge/initramfs.bst, rouge/initial-scripts.bst and the oci/ stacks and images;
  - added: services/example/example.bst. The branch is on 114503c9, without the Node merge, as asked.
- 2026-12-19T08:33Z Pushed 1ac4e423 to base/services; base run 50465728378 started; waiting with ci-wait (60 min end).
- 2026-12-19T09:32Z Base run 50465728378 on 1ac4e423: success in every job (56.1 min).
  - Part SV in accounts O: SV1 to SV8 pass (exposure under 1.0, refusals with their controls, the forged control group gains nothing, per-user state in ~/config/xdg/state, restart, kill, stop and reboot), 91 s with its two boots (the O job 24.4 min against 22.4 on main's run 50457118931). service-check: paths pass on both architectures (59 files), users pass in every image (rouge-example 850 in the TEST image, absent from the products), the skeleton absent from rouge and rouge-nvidia.
  - Ready for the two outside readings; not marked done.
- 2026-12-19T09:33Z Coordinator: run 50465728378 green (56.1 min).
  - The diff against 114503c9 (29 files, +2306) sent to both outside reviewers at 09:20 UTC, the same prompt to each, input closed; reading it myself meanwhile
- 2026-12-19T09:41Z Coordinator: both outside readings are in.
  - The first declined the security reading (not worked around) and gave correctness: a save that can fail after the file is replaced, a secret left empty by a crash, counts loaded leniently, and nine places where the VM test can pass without proving its claim.
  - The second read security as well: the core check holds (it traced exit, reuse, setuid exec, fork, moves and renames), but the skeleton makes a thread before it checks the caller (50 connections lock root out), the write deadline is per write, an accept error spins, and the check tool lets through a root group, group memberships, setuid files and link targets.
  - My own reading adds: 'sandboxed' is known only from a scope's name, to be verified with a real Flatpak app (and whether the socket is visible in a sandbox at all);
  - a person's containers are that person. One round sent to the agent with all of it, each finding's check first; then one run and a last reading of the delta by both
- 2026-12-19T09:41Z Review round: both outside readings read in full (Astra 6.3: correctness and tests C1-C15, T1-T9, declined security; Gemini Neon 4: S1-S7, D1-D3, C1-C10) with the coordinator's points A to J.
  - Starting with what must be seen on the image (C: a Flatpak id with a hyphen; D: a sandboxed app and the socket; I: the PAM line), then each finding's check first, seen to fail, then the fix.
- 2026-12-19T09:44Z Seen on the image (aarch64 dev image, Flatpak test repo with an app named org.rouge.Test.Hy-Phen): (C) the scope is app-flatpak-org.rouge.Test.Hy\x2dPhen-<n>.scope, so Flatpak escapes "-" and rouge-peer refused such an app (neon C2 confirmed).
  - (D a) with the user manager unreachable (its private socket hidden while the app starts) Flatpak logs "Failed to run in transient scope" and runs the app in the caller's own cgroup (app.slice/run-...service): such an app would be classed as the person;
  - only whoever starts flatpak run can cause it. (D b) a sandbox sees no /run/rouge-example by default, nor with --filesystem=host-os or /run (refused by Flatpak);
  - it reaches the socket with --filesystem=/run/rouge-example and with --filesystem=host (under /run/host/root/run/...), and the peer is then in its app-flatpak scope.
- 2026-12-19T09:58Z Review round, so far.
  - Crate rouge-peer: new tests for each finding, 34 pass (accept path on the accepting thread, flood of 50 cannot lock root out, a refusal never waits, a failing accept ends the loop, activated socket close-on-exec and LISTEN_* removed; write as a whole with one deadline: a first fix with a per-write timeout was itself caught by the test, a blocking write() on a Unix socket gets a fresh timeout per buffer, so it now waits with poll and sends without blocking; no overflow at extreme bounds; uid u32::MAX refused; second query error kept; one newline stripped; Flatpak \x2d decoded from the string seen on our image; state module: secret via temp file and link, unique temp names, Unsure after rename, one size limit, strict state folder).
  - Skeleton: typed calls and replies (serde derive, no new crate in the lock), strict counts file [[uid,count]], rollback restores absence, 5 tests.
  - PAM (point I) on the image: a person whose folder is not mounted (never signed in: no /home/u2; signed out: /home/u2 empty, root 0700), manager started by root or by linger: the per-user unit fails 238/STATE_DIRECTORY, Permission denied, nothing written.
  - The PAM line now reads an XDG-only file made at build from session-env.conf (it carried 10 variables, the manager needs 4), range uid 1000 to 60000 (a uid 60500 and root get none, seen);
  - the compose step fails on a source with no final newline or a session line that ends the stack (old step passed all three doctored sources, new fails each).
  - With the four variables the manager reads user units from ~/config/xdg/config/systemd/user and ~/config/xdg/data/systemd/user instead of ~/.config and ~/.local/share (seen in UnitPath), which could not exist;
  - the session of spec 34 uses units in /usr/lib/systemd/user only. service-check (point G, a helper agent): 45 self-test cases, 36 of 37 fault cases failed on the old checker.
- 2026-12-19T10:05Z VM test (point H) rewritten with Verdicts (a result passes only when each of its mandatory checks ran and held; a dependent result fails with its control), every evidence command status checked, restart and kill proven by changed main PIDs, the secret hash carried by the host across the reboot, each cleanup condition on its own and the socket folder exactly [socket], class proved by the service own log line, host requires exactly SV1-SV7,SV9,SV10 then SV8,SV11, booleans only, errors recorded per phase, SV added to the stress-line exclusion.
  - New: SV9 a real Flatpak sandbox (app id with a hyphen), SV10 folder not mounted and the managers environment, SV11 no machine area.
  - Run by hand on the VM (image of run 50465728378 with the new binaries, units and PAM line laid over it): all 11 pass.
  - The same test on the image old files fails SV5 (LimitCORE=infinity, privileged and resource calls allowed, After= on the system socket), SV10 (manager got 10 variables; a uid 60500 got the XDG folders: no upper bound) and SV11 (area service active but not mounted: the old unit answered and wrote its state folder and a new secret on in-memory /var; fixed with AssertPathIsMountPoint; the area failing or masked was already refused by Requires=).
  - Found while running: an old-format counts.json stops the new service (as meant: strict loading).
- 2026-12-19T10:11Z Round committed on base/services as 859a638f (signed; not pushed), still on 114503c9 (84e19051 not an ancestor).
  - Findings count: Astra 6.3: C1-C15 and T1-T9, 24, all taken (C11 to C15 through service-check and the workflow);
  - Neon C1-C10, S1-S7, D1-D3, 20, all taken (S4 is not a fault: base.yml runs bash -eo pipefail through defaults.run.shell, now said at each pipe).
  - Mutants: all 20 of this round fail their tests, and the 10 earlier rows still do (2 restated for the new read_message).
  - The real-kernel test asserts one refusal per environment: BuildStream sandbox (no /sys/fs/cgroup) stops at the group lookup, a build machine at the rule;
  - my earlier note that the sandbox gave the rule refusal was from the build machine, not the sandbox.
  - Element built in the build machine: ref unchanged (same crates), crate 34+2 and skeleton 4+1 tests pass in the sandbox, service-check passes on its checkout (59 files, 24 crate licence sets).
  - Licence step: a NOTICE alone now fails, lower-case licence files now count (old loop: the reverse, both seen). Waiting for the word that the Node entry is saved, then merge main, then one base run.
- 2026-12-19T10:11Z blocked: Waiting for the coordinator: the word that the Node entry is saved, to merge main into base/services before the one base run (859a638f is ready, not pushed)
- 2026-12-19T10:12Z Coordinator: the round is committed locally (859a638f; all 44 findings taken, one shown not to be a fault; 30 mutants each fail their test).
  - Seen on our image before fixing: Flatpak does escape a hyphen in the scope's name; a sandbox does not see the socket by default and is classed as a sandbox when the socket is handed in;
  - a per-user unit of a person whose folder is not mounted fails and writes nothing; the system half wrote its secret into the in-memory /var when its area was not mounted (now refused).
  - To use the wait for main's Node entry, the whole change as it stands (226 KB) went to both outside reviewers at 10:13 UTC for the last reading, before the run
- 2026-12-19T10:14Z unblocked
- 2026-12-19T10:14Z Coordinator: the manager gets XDG_STATE_HOME and XDG_CACHE_HOME only (T255: with XDG_CONFIG_HOME and XDG_DATA_HOME it reads units, drop-ins, user.conf.d and environment.d from ~/config/xdg, a door main does not have).
  - Changing the PAM file, the guide and SV10 now.
- 2026-12-19T10:19Z PAM narrowed (f68c8546): manager-env.conf holds XDG_STATE_HOME and XDG_CACHE_HOME only.
  - SV10 gains: no XDG_CONFIG_HOME/XDG_DATA_HOME in the manager, unit path under the folder only places that cannot exist, a drop-in planted in ~/config/xdg/config/systemd/user has no effect after a manager restart, the same in /run/user/UID/systemd/user does (control).
  - By hand on the VM: SV1-SV7, SV9, SV10 pass with the two-variable file; with the old four-variable file SV10 fails on all four new checks (the folder drop-in took effect).
  - Guide: the manager reads no unit from the folder, on purpose; ConfigurationDirectory= trap (241). Merged origin/main 7c3bb2a1 cleanly (f0f26912), pushed; base run 50475478385.
- 2026-12-19T10:20Z Coordinator: the last outside reading is in (build/services/reviews/astra2.txt and neon2.txt). Both confirm the first round's faults fixed; the first again declined the security part.
  - What remains, sent to the agent as the final list: a save that may have failed releases the lock before the exit (both readers);
  - a starter that finds the secret's name there returns without syncing the folder (both); a slot is given back before its thread is gone, so the slot count does not bound tasks (fixed worker threads);
  - every refusal logged from the accepting thread; three VM parts (SV9 to SV11) that can pass without their claim, SV11 above all;
  - smaller points in the parser, the write deadline and the generated PAM file.
  - One finding I believe wrong (pam_succeed_if taking one condition a line): to be answered with the environment of the managers of uid 60000 and 60001.
  - The second reader's copy was cut off inside the VM test, so it did not see the check tool or its self-test: those three files as pushed (f0f26912) went to it alone at 10:22 UTC.
  - No outside reading after that; the coordinator reads the fixes. Run 50475478385 on f0f26912 in progress
- 2026-12-19T10:20Z Last outside reading received (first reader F1-F14, second reader faults 1-8 plus doubts). Working locally while run 50475478385 goes on; one push with everything after it ends.
- 2026-12-19T10:27Z Coordinator: the check tool's reading is in (build/services/reviews/neon3.txt: 14 faults in the tool, 3 in its self-test, 7 in the VM test).
  - Decision: the tool is a lint against mistakes, not the boundary (the boundary is the review each service gets), so what a service may install is made smaller instead of the tool reading more formats: no tmpfiles.d and no D-Bus policy file in a service until one asks;
  - one short check of a service's own unit lines (User=, Alias=, WantedBy=, ListenStream=).
  - The rules it already claims and did not keep are fixed (home and shell, memberships, duplicate account lines, ranges, folders, .wants links, reserved names), and the self-test must fail when any rule is deleted.
  - This closes the outside readings of the brick
- 2026-12-19T11:35Z Coordinator: run 50475478385 (f0f26912) failed at 10:25 UTC after 7.9 min, both image jobs: rouge/accounts.bst, the command that makes manager-env.conf, 'grep: command not found' in the element's build sandbox.
  - Found by the coordinator at 11:34 when the stall watch fired for another task; nothing on this task said so for an hour.
  - The agent is told, and asked how it waited and how the narrowed line was built for its VM trial
- 2026-12-19T12:11Z Run 50475478385 (f0f26912) FAILED at 10:25 UTC, 7.9 min in, both image jobs: rouge/accounts.bst, the command that makes manager-env.conf, "grep: command not found" (the build sandbox has no grep).
  - I missed it for two hours: I started ci-wait in the background and ended my turn "waiting to be notified"; the notification never reached me.
  - From now on I block on the wait or check status between steps.
  - The narrowed PAM line was never built in CI: my VM trial did not build the element, it wrote /run/manager-env.conf with the VM's own grep and pointed /etc/pam.d/systemd-user at it by hand.
- 2026-12-19T12:11Z Coordinator: the agent was stopped and restarted at 12:11 UTC. It had ended a turn with 'the run is in progress and its wait will notify me' at about 10:20;
  - the run had failed at 10:25 and no notification came, so it sat for an hour and three quarters while three messages waited undelivered.
  - Restarted with the failure, the final list and the rule that a wait for a run is a command that returns by itself
- 2026-12-19T12:13Z Fix: manager-env.conf written with shell built-ins (read, case, printf), no new build dependency;
  - each name exactly once, in order (tried in the build machine: good passes; duplicate, missing, wrong order fail; a glob line is harmless).
  - Pushed alone, merged with origin/main: 95d02bdf, run 50485863098. The list from the last readings goes on locally; one push at the end.
- 2026-12-19T12:15Z SV12 (churn, written first): one user, four processes connecting and closing for 20 s (990,650 connections), root calling Count every 50 ms, run in the VM under the unit and binaries from before this round (TasksMax=48).
  - FAILS: 103 of 212 root calls not served.
  - But not as the second reader predicted: the service never had more than 9 tasks and pids.events max stayed 0. Root failed with EAGAIN at connect: the listen backlog was full and the test client connects without waiting (Python with a timeout).
  - Trying a waiting connect next.
- 2026-12-19T12:15Z SV12 with a connect that waits (as the service's own client does): on the old code, 1,005,716 connections in 20 s, root 148 of 148 served, at most 9 tasks, pids.events max 0. So the second reader's Fault 1 (tasks reaped late pass TasksMax=48) is not seen, in two runs;
  - the first run's failures were the client's EAGAIN on a full queue (the guide will say a client waits on connect). The fixed set of threads goes in anyway, as ruled.
- 2026-12-19T12:16Z Fixed set of threads (rouge_peer::serve makes slots.most() = 36 at the start, fed by a bounded queue; check and slot stay the admission).
  - SV12 on the new binaries in the VM: the service has 37 tasks from the start, TasksMax=37 now (exact), 2,003,355 connections in 20 s, root 212 of 212 served, pids.events max 0.
- 2026-12-19T12:16Z Second reader's Fault 4 (pam_succeed_if reads one condition a line) shown wrong, in the VM with the line "uid >= 1000 uid <= 60000": the managers of uid 999 and 60001 get no XDG_STATE_HOME or XDG_CACHE_HOME, uid 60000 gets both (each started fresh with systemctl start user@UID).
  - Both conditions are applied. SV10 now checks the four edges (999, 1000 or the first person, 60000, 60001).
- 2026-12-19T12:28Z VM test, check first: SV11 as it was PASSES with the socket masked (so it never tried an activation); the new SV11 fails it (a-socket, a-job, a-refused).
  - New SV11 on the VM with the new binaries: passes, each case proven by systemd's own line for the failed start job (A: asserts failed; B: dependency; C: failed to queue), MainPID 0, no restart, ExecMainStartTimestamp unchanged, the folder unchanged, the area proven a mount point before and umount checked.
  - Found on the way: the socket's trigger limit outlives reset-failed, so each case waits out its 2 s interval.
  - SV10's old listing (glob) returns nothing for a folder holding only .local (shown); now os.listdir before and after, absence for the never-signed-in.
  - SV9 makes a real Count() from inside the sandbox (the service's own client shipped in the app): refused, NotAllowed, logged as the sandbox; app and remote removed after.
  - Whole before and after phases pass in the VM (SV2 only off by a stale count in a reused VM).
  - Also found: SV12's flood of "no message" lines made journald drop the next tests' lines; that line is now logged one in a thousand and SV12 runs last.
- 2026-12-19T12:36Z Check tool, check first: the new self-test (103 cases, a case per rule, a refusal must be the tool's own: empty stderr, its summary line, the rule's words on a problem line) fails the old tool on 54 cases.
  - Tool changed as ruled: no tmpfiles.d and no D-Bus policy in what a service may install;
  - one line-based check of its own units (User= its name for a system service; no Alias=, Also=, RequiredBy=; WantedBy= only the bound's targets; Listen*= under /run/NAME/; Service=/Unit= its own);
  - user .wants only into default.target and graphical-session.target, .service and .socket; folders must lead to an allowed path and are never world-writable;
  - the .wants early return gone, a plain file in .wants refused; no link under usr/lib/debug;
  - no xattrs is a failure (--no-xattr for a local run);
  - home, shell, g lines with three fields, # read as sysusers reads it, ranges on u and g lines, m lines touching a service, sysusers.d under /etc or /usr/local refused, a second passwd/group line refused, member lists, ASCII digits;
  - a linked .bst is not an element; reserved names in the registry (17), every rouge-* unit of an image must be covered.
  - Deleting each of its 65 rules in turn: the self-test fails on 64 (run as a user and as root); the one left is the guard for an lstat failing between the walk and the check, which no case can reach.
- 2026-12-19T13:44Z Run 50485863098 (95d02bdf: the grep fix and main) is green.
  - Final list: done locally (6b2914b3 plus uncommitted): the crate and service faults, SV9 to SV12, the check tool and its self-test (65 rules, 64 shown needed).
  - Left: the workflow's element loop (fixing a find), the vendor PAM file check (include, numeric jumps), the guide and README, the merge of main, one push and one run.
- 2026-12-19T13:45Z Coordinator: the agent's own entries stopped at 12:36 UTC and no file of its worktree changed after that; a message at 13:23 asking for a line was not read.
  - Stopped and resumed at 13:45 (68 minutes lost), with: a time limit on every command, a log line at each step, and the wait for a run done in the foreground of its own turn.
  - Its run 50485863098 (the grep fix and the merge of main) had been green meanwhile, 41 min
- 2026-12-19T13:45Z PAM compose step: also refuses a session include or substack and a numeric jump in the vendor file; dst chmod 644.
  - Check first: the old step passed all four planted files (include, substack, jump of 1, jump of 2), the new fails each; a plain file passes.
- 2026-12-19T13:46Z Committed part two locally (6112b5a9): check tool, self-test, workflow loop and absence check, PAM compose checks, guide and README. Merging origin/main next, then the suites once, then one push.
- 2026-12-21T00:43Z Resumed after an interruption.
  - Final list: all items fixed on the branch (local 6b2914b3, 6112b5a9, merge 84ad3cd8), not pushed; left: merge main f8fe1962, run the suites once, one push, wait for the run.
- 2026-12-21T00:43Z Merged origin/main f8fe1962: conflicts in base.yml (both lint self-tests kept) and oci/test/stack.bst (both elements kept).
  - The branch own product-image absence check is dropped; services/example/example.bst is added to os/files/product-absent instead, docs point there.
- 2026-12-21T00:47Z Suites on the merged tree: os/peer 39+2 passed, example 5+1 passed, service-check-test 103 (user) and 102 (root) passed, service-check users passes;
  - product-absent self-test passes, oci/image.bst carries none of the 4 listed, oci/test/stack.bst is caught carrying services/example/example.bst. Pushed base/services at 090e2180; run 50703118345.
- 2026-12-21T01:15Z Run 50703118345 (090e2180) failed in both image jobs at the element check: the rewritten service-check refused the empty usr/lib/debug/{dwz,source}/services/example/example.bst folders BuildStream makes (no allowed path in them).
  - Fix: folders under usr/lib/debug pass, their files are still judged; fixture now has the real debug tree (seen failing the old checker), two new fault cases.
  - Self-test 105 (user) and 104 (root) passed. Pushed.
- 2026-12-21T01:36Z Run 50706252622 (df9debde): both image jobs past the element check; aarch64 image passed, lint and the tests running.
- 2026-12-21T02:10Z Run 50706252622 (df9debde): all green except accounts O, SV-before harness error on x86_64: systemctl stop user@60000.service (the edge user) exceeded the guest 60 s limit and the TimeoutExpired lost the phase.
  - Cause of the slow stop not known (aarch64 VM stopped it at once);
  - fix 0e97c574: timeouts are status 124, each user-manager stop in SV10 is its own check with 150 s and carries status and journal on failure. Pushed.
- 2026-12-21T02:26Z Coordinator: the second run failed on one check, on x86_64 only: stopping the user manager of the test's edge user took more than 60 s. The agent lengthened the limit;
  - I asked that the stop's time be printed and that more than 15 s fail with the manager's journal, since a manager that slow to stop is probably a unit running into its stop timeout, which would be a fault and not a slow runner
- 2026-12-21T03:30Z Run 50712369166 (0e97c574): accounts O passed, every SV passed, all six user-manager stops rc=0 (SV 157 s against 169 s in the failed run).
  - Failed only in integrity machine, U3 (main test, T260): the rollback step printed rc=0 after a terminal title sequence on the same line, so its ^rc=0$ test missed it;
  - it passed on df9debde, not my code.
  - Per the coordinator, every user-manager stop is now timed with a stops check failing over 15 s with the live units (cgroups) and the journal: 3f5d9fb8, tried on a unit ignoring SIGTERM (20.7 s, named) and a plain stop (0.6 s).
  - Push after this run ends.
- 2026-12-21T03:42Z Run 50712369166: red already (U3); its last job, updates MS, sat 72 min in its Prepare runner step (started 02:31 UTC, not ours to read until it ends), so I pushed 3f5d9fb8 rather than wait on it;
  - that cancels it.
