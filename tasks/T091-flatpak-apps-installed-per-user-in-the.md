---
id: T091
title: Flatpak apps installed per user, in the user's folder (D167, second piece)
status: done
owner: os coordinator
area: os
created: 2026-12-17
updated: 2026-12-21T02:43Z
---

## Goal

Second in the order the owner chose for the OS work (D167).

Apps are Flatpaks, installed per user inside the user's own encrypted folder, under its apps directory;

nothing is installed system-wide by a user, and an app's data is in its own folder there (spec 03, D21 and the layout decisions it lists).

The image has no Flatpak today.

Bring it: Flatpak and what it needs as elements of the image, set up so that a signed-in user's installation and app data live in that user's folder, and prove it with real apps from Flathub on both architectures.

First step is a short plan for the coordinator: what the image lacks (Flatpak itself, its portals, bubblewrap, a D-Bus session, what freedesktop-sdk already provides), how the per-user location is set and what breaks with it, what needs a desktop and what can be proven without one, and the tests.

## Choice

Flatpak apps: our policy today covers files only (an app reaches ~/user and its own data, whatever it asks for). For everything else an app still gets what its manifest declares, as on any Linux.

Measured on our image (table in spec 03 section 5):

an app that declares the whole session bus,

or the name org.freedesktop.Flatpak,

can run any command as the user outside its sandbox,

and so read and write everything the user can,

~/config and other apps' data included (VS Code and other developer tools on Flathub declare the second, to open a host terminal).

'All devices' gives every node in /dev, /dev/kvm included. The ssh and gpg agent sockets let an app sign with the user's keys. The system bus gave no way out in the test.

What should the default be for these?

My lean is the first: the two that undo the sandbox are removed for every app with no way to grant them (the app runs without them; it fits 'no host terminal'), and the others are off until the user says yes in the permission dialog we already plan (Q141).

1. Remove the two that give the whole user (session bus as a whole, host commands) for every app; ask the user for all devices and the key agents
2. Ask the user for each of them, the two that give the whole user included, with a plain warning
3. Leave stock behaviour for now: apps get what they declare, and we revisit with the permission dialog

Lean: 1

## Answer

- 2026-12-21T02:42Z wrote: I refuse the existing Linux behavior as the default. Let's start from a "block everything" philosophy. We'll audit every permission and decide whether: A. It's acceptable to restore current flatpak behavior. B. It's acceptable to keep the permission, but the behavior should be tweaked. or C. We should remove it altogether.

## Done when

- [x] Plan reviewed by the coordinator
- [x] Flatpak is in the image as elements, on x86_64 and aarch64
- [x] A signed-in user installs an app from Flathub into their own folder and runs it; nothing is written outside the folder; a second user does not see it; tested in a VM in every build
- [x] A graphical app from Flathub draws on the lab desktop under the test compositor
- [x] Spec 03 says what was built and what is left

## Log

- 2026-12-17T23:42Z started
- 2026-12-17T23:42Z Started with the plan only (a read-only agent; no build, no branch yet), while graphics, account storage and the build-time work are still in flight
- 2026-12-17T23:48Z Plan written (read-only, gitignored build/flatpak-plan/plan.md).
  - Findings: Flatpak 1.18.6, bwrap, xdg-dbus-proxy, ostree, fuse3, portal frontend 1.22.1, polkit and the Flathub remote file are already in the image on both arches (system.bst; image scans);
  - what is missing is a runtime, the session variables, portal backends and the D108 patch (stock Flatpak can install but not run under the read-only root).
  - Replacing Flatpak needs our own flatpak element and our own portal filter (fdsdk's portal pulls its Flatpak; overlaps are fatal). remotes.d reaches only the default system installation, so Flathub must be added per user at sign-in.
  - Spec 03 puts the installation in config/cache/flatpak, not apps: question for the coordinator. Upstream PR flatpak#6230 (custom data dir, open) is a base for the patch.
- 2026-12-17T23:48Z checked: Plan reviewed by the coordinator
- 2026-12-17T23:49Z Correction: the check of 'Plan reviewed by the coordinator' at 23:48Z was a mistake by the planning agent and has been undone; the plan awaits the coordinator's review.
- 2026-12-17T23:49Z Plan read by the coordinator (build/flatpak-plan/plan.md, not tracked) and its main claims checked.
  - Correction to this task's goal, which was the coordinator's mistake: Flatpak 1.18.6, bubblewrap, ostree and the portal frontend are already in the image (freedesktop-sdk's elements);
  - what is missing is the session's variables, the patch of D108 without which no app can run under the read-only root of the folder, a portal backend, and any runtime.
  - And the installation goes where spec 03 section 4.1 puts it, config/cache/flatpak, with each app's data in apps/<id>/data: not 'under apps' as the goal says.
  - Coordinator's answers: follow the spec for the location; write the D108 patch with our layout, using the open upstream pull request only as a starting point, no root helper as a stopgap;
  - keep freedesktop-sdk's build options for now (the system helper stays until the owner has answered on shared runtimes);
  - the account service sets the variables and creates config/cache as its own subvolume so that snapshots skip it; the Flathub key comes from /usr.
  - Tests in every build use a small signed repository made inside the test, with no network; Flathub itself is a separate run on main.
  - New fact for the owner: on the Nvidia image every user downloads 391 MB of matching libraries again after each driver update unless they come with the image (Q57);
  - a spike says first whether Flatpak can use a read-only installation in the image
- 2026-12-17T23:49Z checked: Plan reviewed by the coordinator
- 2026-12-17T23:51Z Implementation started on branch base/flatpak (plan steps 1 to 4, tests F1 to F3, and the read-only installation spike)
- 2026-12-18T00:00Z D108 patch written against Flatpak 1.18.6 (FLATPAK_APP_DATA_DIR, a path template with {id}; system overrides applied to user installations).
  - Checked in a Fedora container in the OrbStack build machine, root of the folder read-only: stock 1.18.6 installs but cannot run (mkdirat(.var): Read-only file system) and ignores the system override for a user installation;
  - patched, the app runs, its data lands in apps/<id>/data, home is taken away by the system override and ~/user stays writable
- 2026-12-18T00:07Z Read-only installation spike done (build/flatpak-plan/readonly-spike.md, untracked): stock 1.18.6 lists, runs and resolves runtimes and extensions from a read-only installation in installations.d with no write except one failed repo-lock open on 'flatpak update' (not reported, command succeeded);
  - but with autodownload on, a user install downloads an extension again into the user installation even when the read-only one has it
- 2026-12-18T00:15Z Pushed 92a0049 to base/flatpak: rouge/flatpak.bst (patched 1.18.6, replaces freedesktop-sdk's), rouge/xdg-desktop-portal.bst, rouge/flatpak-config.bst, session variables in the account service, config/cache subvolume, tests F1 to F3 (part FP, run with part O).
  - Elements built locally on aarch64 (the patch applies, the binaries carry it). CI run started
- 2026-12-18T00:49Z Merged origin/main (fff26a6, the freedesktop-sdk cache lookup fix) into base/flatpak locally; pushed after the run in flight (50190740008) ends, which is past its Build start and is left to finish
- 2026-12-18T01:56Z CI run 50190740008: images on both architectures, accounts short, integrity, updates pass;
  - accounts O fails on F2 only: /tmp's time changed (a temporary file made and removed) and /var/log/audit/audit.log.
  - Fixed the check (audit log excluded as system logs; a directory that existed and holds nothing new is recorded, not judged). F1 and F3 pass on x86_64.
  - Pushed with the merge of main.
- 2026-12-18T02:33Z aarch64: image-aarch64 of run 50190740008 sealed with test keys and installed (rouge-base), part FP run on the Mac under HVF with the test scripts of 40eb1eb: F1, F2, F3 pass (344 s). /tmp listed as only touched (a temporary entry made and removed), not judged.
- 2026-12-18T03:12Z CI run 50205249767 on 40eb1eb (with main merged): green.
  - Images aarch64 and x86_64 built; accounts O with F1, F2, F3 pass on x86_64; accounts short, integrity, updates pass. aarch64 FP passed locally under HVF (earlier entry).
  - Steps 1 to 4 done on base/flatpak; ready for the coordinator's review.
- 2026-12-18T03:20Z Review 1 received (A to L); starting the round: merge main, then A, B, C, D to H, answers to I to L.
- 2026-12-18T03:20Z Steps 1 to 4 reviewed by the coordinator and by two outside reviewers (Astra 6.3 at xhigh, Gemini Neon 4 at high; they saw only the patch, the service's new file and the rest of the diff).
  - Not merged. Three blocking findings: the global override cancels only the exact entries home and host, so an app asking for xdg-cache, xdg-config, ~/apps, /home or a narrower path keeps it (fix: the reset form, with a test app that asks for all of them);
  - the user's installation sits inside XDG_CACHE_HOME, so a grant of xdg-cache would give an app the installation's overrides and every app's code (coordinator's decision: it moves to ~/config/flatpak, its own subvolume);
  - the service creates config/cache as root and fixes ownership afterwards, which a stop in between leaves root-owned for good and which a user can race (fix: create it with the user's credentials).
  - Also: template parsing accepts odd forms, uninstall --delete-data leaves folders, the sign-in unit has no time limit, a remote's filter may be reset at sign-in, and Flatpak's source is to be searched for remaining uses of the old data path.
  - Sent back for a fix round; review in build/flatpak-review/ (not tracked)
- 2026-12-18T03:24Z C: session.rs rewritten: the subvolumes are made by a forked child with the user's groups, gid, uid and umask 077 (no chown or chmod by root);
  - EEXIST then looks: an empty directory not the user's, or a snapshot's placeholder (inode 2, owned as the subvolume was, measured on kernel 7.2), is removed and made again;
  - anything else is left and reported. The unit gets CAP_SETUID and CAP_SETGID in its bounding set for the child.
  - Five root tests on a loop btrfs pass (made/present, root-owned dir and subvolume repaired, placeholder repaired, user's plain dir, non-empty dir, link and file left with the outside target untouched).
- 2026-12-18T03:33Z Review 1 round, in progress: merged origin/main (conflicts in base.yml and system.bst, both sides kept).
  - A: global override now written at build by our Flatpak (--nofilesystem=host:reset --filesystem=~/user), checked in 1.18.6 source (flatpak_context_merge drops every filesystem key of the lower layer on host-reset);
  - new test app asking for everything (F5). B: FLATPAK_USER_DIR=config/flatpak, own subvolume.
  - D, E, K in the patch (now +213/-24). G: remotes script skips existing remotes (remote-add --if-not-exists does reset the filter: read in source), timeout, one bad file stops nothing (F7).
  - I: pam_env DEFAULT always sets (Linux-PAM 1.7.3 source), no change. Local bst build of the changed elements running; then an aarch64 image with them overlaid, run under HVF, before the one push.
- 2026-12-18T04:25Z Review 1 round pushed as f1bea2a5 (merge of main c7ba012c under it).
  - Before the push, on aarch64: the CI TEST image of run 50205249767 with this round's four elements laid over it (local bst build: flatpak, flatpak-config, accounts, its test hook), sealed with test keys, part FP under HVF: F1, F2, F3, F5, F6, F7 all pass.
  - Two test fixes found that way: fwupd's own state during the test (excluded as system state), and the three portal spawns run one at a time (three at once once gave 'bwrap: Can't chdir to 0' in flatpak-portal).
  - Session.rs root tests pass on a loop btrfs (kernel 7.2). Waiting for the CI run.
- 2026-12-18T05:33Z Review 1 round: CI run 50224588994 on f1bea2a5 green (images aarch64 and x86_64, accounts O with F1-F3 and F5-F7 all pass on x86_64, accounts short, integrity incl. graphics, updates). aarch64: same tests passed locally under HVF on the overlaid image (earlier entry).
  - Answers for I to L and the list for H are in the report to the coordinator.
- 2026-12-18T05:42Z Review 2 received: four fixes (thread instead of forked child, placeholder-only repair as the user, delete-data candidates, remotes unit) plus spec text. Starting with the merge of main.
- 2026-12-18T05:42Z Fix round f1bea2a5 (run 50224588994 green) had a second outside review (Astra 6.3, Gemini Neon 4). Closed: the reset policy, the installation's place, the template parser, the generator.
  - Sent back for one small round: the helper that makes the subvolume as the user becomes a thread with the user's file identity (a forked child can be stopped by the user's own programs, which hangs the sign-in, and carries the service's memory);
  - the repair of a root-owned leftover is removed, so root never removes anything by name inside a folder; uninstall --delete-data lists only valid app IDs with a real data directory;
  - the remotes unit gets a hard kill and no longer holds the session's start.
  - Recorded for the owner with the first-launch dialog (Q141): the policy covers files only; an app that asks for the host-command interface or all devices gets them, as in stock Flatpak
- 2026-12-18T05:44Z x
- 2026-12-18T05:44Z Merged origin/main (base.yml list now in os/tools/own-elements: our three elements added there).
  - Item 1+2: session.rs now acts as the user in a short-lived thread (unshare CLONE_FS, raw setfsgid/setfsuid, umask 077, ioctl or rmdir, joined with a 10 s bound);
  - root-owned leftovers are left and reported, only the snapshot placeholder is removed, as the user.
  - Root tests on a loop btrfs (kernel 7.2): 6 pass; made subvolume is the user's, 0700, inode 256; config owned by root 0755 is refused with EACCES; unit suite 68 pass.
- 2026-12-18T05:47Z Item 3: delete-data enumeration now NOFOLLOW, and an entry is a candidate only if flatpak_is_valid_name and its data path is a real directory; patch regenerated (+218/-25, 7 files);
  - F3 adds apps/notes/data (dir), 'apps/my notes/data' (file) and a valid ID whose data is a link. Item 4: remotes unit Type=exec, RuntimeMaxSec=5min, TimeoutStopSec=10s;
  - script uses timeout --kill-after=5s 60s and -- before names; F7 now checks Type=exec and that default.target is reached before the first run ends.
  - Spec text for the recorded items written (03 sections 4.1 and 5; 04 9.3; 26 caps). The GNUPGHOME/history patch is left for step 5 (needs a second patch file and F3 changes).
- 2026-12-18T06:26Z Local aarch64 FP run on the CI image with this round's elements laid over it: F1-F3, F5, F7 pass (F3 with the new delete-data entries, F7 with Type=exec and default.target reached before the first run ended);
  - F6 ran the old service binary (the test-hook element had not been rebuilt in my cache) and its placeholder swap could not rename config while bound.
  - F6 now plants the placeholder through the service's stage mount after unbinding config; rerunning.
- 2026-12-18T06:58Z Local aarch64 FP rerun (CI image with this round's flatpak, flatpak-config, accounts and test-hook elements laid over it, kernel 7.3.8): F1, F2, F3, F5, F6, F7 all pass.
  - F6: root-owned dir and subvolume left and reported; a real restored snapshot of config gives placeholders (inode 2, empty) for both subvolumes, removed as the user and made again, u3 700 256.
  - F7: unit Type=exec; default.target reached at 50.4 s, the first run ended at 110.4 s.
  - F5's harness now starts the portal before its first Spawn (a first untyped gdbus call failed once, 'bwrap: Can't chdir to 0'). Merged origin/main again; pushed ae32cf54; base run 50244208188.
- 2026-12-18T07:53Z Base run 50244208188 on ae32cf54 is green: every job, accounts O with F1-F3 and F5-F7 all pass on x86_64 (F6's real snapshot placeholder: u3 755 inode 2, replaced as the user).
  - Review-2 round finished, ready for the coordinator.
- 2026-12-18T07:54Z checked: Flatpak is in the image as elements, on x86_64 and aarch64
- 2026-12-18T07:54Z checked: Spec 03 says what was built and what is left
- 2026-12-18T07:54Z Steps 1 to 4 merged into main (a7def784) by the coordinator on the green run 50244208188 (ae32cf54), after reading the last round:
  - the subvolume is made by a short-lived thread with the user's file identity (no child process, joined with a bound), root removes nothing by name in a folder, uninstall --delete-data lists only valid app IDs with a real data directory, the remotes unit no longer holds the session's start.
  - Specs 05, 09, 20 and D32 now name the installation's place, config/flatpak. Branch, worktree (9.7 GB) and cache entries deleted.
  - Left for the next steps: a real install from Flathub in a VM in every build (F4) and a second user not seeing it; a graphical app on the lab desktop;
  - the small patch that stops passing GNUPGHOME and the history variables into the sandbox.
  - For the owner, with the first-launch dialog (Q141): the policy covers files only, and the reset drops direct access to PipeWire's socket and similar per-app sockets
- 2026-12-18T09:00Z Main's run on the merge (50251995036, a7def784) read by the coordinator: every job green, 57.4 min (the x86_64 image job 31.9 min: Flatpak's elements built on main for the first time, and three main runs overlapped, each building them)
- 2026-12-18T09:01Z Round 3 started from a fresh worktree on base/flatpak2 (origin/main): second patch (GNUPGHOME and history variables), the install proof (every build, local repo) plus F4 against Flathub (reported, not failing), and the table of what an app gets per non-file permission.
- 2026-12-18T09:01Z Next round handed to the agent (branch base/flatpak2): the small patch that stops passing GNUPGHOME and the history variables into the sandbox;
  - the install proof in every build against the local test repository, with a second user who sees nothing of it, and the real Flathub install as a test that reports without failing a run on a network fault;
  - and a measured table of what an app gets when it asks for the session bus, host commands, the system bus, all devices, X11, the agent sockets and PipeWire's socket, for the owner's choice
- 2026-12-18T09:45Z Round 3 in progress: patch 0002 (GNUPGHOME, HISTFILE, PYTHON_HISTORY, SQLITE_HISTORY cleared in the sandbox's default exports, documented) applies after 0001 and builds;
  - F3 checks them unset and --env still honoured. F2 extended (every path written since the marker inside the folder; the second user's remotes and installation).
  - F4 added as part F4 (real Flathub install of io.mpv.Mpv, UNJUDGED when a probe or the install error says network or Flathub).
  - F8 (recorded): one test app per kind (session bus, org.freedesktop.Flatpak, system bus, devices, X11, ssh, gpg, PipeWire) probing what it reaches.
  - Merged origin/main (account storage); local aarch64 run of FP and F4 started.
- 2026-12-18T09:57Z Main's run on the account storage merge (50263194855) failed in one test only, F5: of the three sub-sandboxes started through the portal, the one with a cleared environment left no file within the test's 20 s wait (the plain and the sandboxed ones did);
  - every other accounts, updates and integrity job passed. F5 had passed in the five runs before it.
  - Read by the coordinator as a fault of the test or of the portal's start, not of the storage change;
  - the failed job is started again, and the agent on the next round is given the log to find the cause and to make the test print what each spawn call returned
- 2026-12-18T10:16Z F5 flake (main run 50263194855, spawn 'clear' left no file): reproduced locally with the portal made verbose and 25 more rounds of the three spawns.
  - 3 of 78 spawns failed (clear and sandbox kinds); in each the portal's own log shows it started 'flatpak run ... --cwd=0' although the caller sent b'/', and bwrap stopped with "Can't chdir to 0".
  - So the cause is in Flatpak 1.18.6's flatpak-portal (the cwd string is wrong before exec), not the test's wait, environment or the portal's start.
  - Root cause inside the portal not found yet; upstream has portal fixes after 1.18.6 (fd-map collisions 22eec07, cfc8c10, 1662f06; bus grants 65a3909), unchecked against this.
  - F5 now prints every spawn's return and the portal's journal when a file is missing, and repeats a spawn once only when the journal shows that exact defect (recorded in the evidence).
- 2026-12-18T10:17Z Local aarch64 run (FP and F4, the CI image with this round's Flatpak laid over it): F1-F3, F6, F7 pass;
  - F8 recorded; F4 passed against Flathub (io.mpv.Mpv 0.42.0 on Platform 26.08, 47 s, 855 MB, all 18 written paths inside the folder; the second user sees nothing).
  - F8's table is in spec 03 section 5: session bus and org.freedesktop.Flatpak each run a host process as the user that read both hidden markers; system bus refused by polkit;
  - devices=all gives 151 nodes, not the disk or TPM. Pushed 0ffcb5d4 (merged with main's account storage); base run 50274433225.
- 2026-12-18T11:02Z Main's run with the test change (50275257860, 9c1f7ae8): accounts O green, F5 passed with the calling app kept alive until its sub-sandbox had written.
  - One run, after two failures in two attempts without the change: evidence, not proof, that a start is lost when its caller leaves at once.
  - Why the portal loses it, and whether that is stock Flatpak behaviour, stays with the agent's round.
  - The same run's lab job failed publishing to the registry (a connection closed during an upload; no retry in that step): started again, and a retry is to be added
- 2026-12-18T11:29Z Portal --cwd=0, experiment 1 (local aarch64, portal verbose, 60 spawns per variant): caller exits right after the call: 2 of 60 started with --cwd=0;
  - caller stays until its file exists (main's 9c1f7ae8): 1 of 60;
  - one app instance making 60 calls in a row with no exit at all: 3 of 60. So the caller's exit is not the cause and keeping it alive does not fix it (main's F5 passed by chance).
  - Next: capture the session bus to see whether the wrong cwd is on the wire or made in the portal.
- 2026-12-18T11:40Z Portal --cwd=0, bus capture (busctl monitor on the session bus, 180 Spawn calls): the wrong value is on the wire.
  - The cwd argument the caller sent was [47,0] ('/') 169 times, [48,0] ('0') 7 times (exactly the 7 starts the portal logged with --cwd=0), and twice each [255,255] and [101,100] (no terminating NUL, which the portal reads as no cwd).
  - So the portal passes on what it is given; the caller, the test's own gdbus call inside the sandbox, sends garbage.
  - This round: caller exit made no difference (2/60 leave, 0-1/60 stay, 3-7/60 one instance without exits). Next: whether a typed byte array instead of the b'/' literal avoids it.
- 2026-12-18T11:42Z Portal --cwd=0, cause found: GLib, in the test's caller. gdbus call (gio/gdbus-tool.c) passes every argument through walk_variant_for_handle, which adds each child of a container to a builder and then drops the parsed argument before the builder is ended.
  - Since GLib put values of up to 32/64 bytes inline (g_variant_new_from_trusted -> g_variant_new_preallocated_trusted, serialised.bytes = NULL),
  - g_variant_get_child_value gives such a value's children a pointer into the parent's inline buffer without a reference to it (gvariant-core.c: 'else child->contents.serialised.bytes = NULL').
  - So for the 2-byte b'/' the children read freed memory: [48,0], [255,255], [101,100] on the wire. Read in GLib main as of today; not yet reported upstream.
  - The portal, Flatpak and our patches are not at fault, and a typed client (sd-bus, libdbus, zypak) is not affected by gdbus-tool's walk;
  - any GLib program that keeps a child of a small inline container after dropping the container is. Fix for the test: call the portal with busctl (sd-bus), not gdbus call.
- 2026-12-18T11:51Z Fix in the test: the portal's Spawn is now called with busctl (sd-bus, added to the test runtime), the caller exits right after the call, and the repeat-once on --cwd=0 is gone (it would hide a product fault).
  - Local aarch64, 30 rounds of the three spawns: 90 of 90 started with --cwd=/, 0 missing (before, with gdbus call, 6-11 of 180 sent a bad cwd).
  - F1-F3, F5-F8 pass. The caller-stays loop from 9c1f7ae8 is dropped: the capture shows the caller's exit plays no part. No GLib report found upstream; reporting it is open.
- 2026-12-18T11:52Z Pushed 3d5a4e3d (busctl spawn, main merged) to base/flatpak2; base run 50289497838 started.
- 2026-12-18T12:37Z Base run 50289497838 on base/flatpak2 at 3d5a4e3d (busctl spawn, main merged): success, 44.3 min, all jobs green; accounts O: F1-F3, F5-F7 pass, F4 pass (real Flathub install), F8 recorded.
  - Round 3 finished on the branch; ready for the coordinator's review.
- 2026-12-18T12:38Z Round three merged into main by the coordinator (0a15c55d) after reading the diff and the run (50289497838, green in every job; F1 to F3, F5 to F7 pass, F4 passes against Flathub, F8 recorded).
  - F5's cause, found by recording the session bus over 180 calls: the test's own client.
  - GLib's gdbus call tool sometimes sends a freed working folder ('0' 7 times, garbage 4 times; exactly the starts the portal logged with --cwd=0); the portal passes on what it is given.
  - The caller's exit plays no part, so the coordinator's stay loop passed on main by chance and is removed; the test calls the portal with busctl (90 of 90 started).
  - Apps that start sub-sandboxes build their calls another way and are not affected.
  - Second patch (GNUPGHOME and history variables not passed in), the install proof in every build with a second user, the real Flathub install that reports unjudged on a network fault, and the per-permission table in spec 03 section 5. Left: a graphical app on the lab desktop;
  - the owner's choice from the table; four portal fixes upstream after 1.18.6 to consider;
  - whether to report the tool's fault to GLib (not done: nothing is filed in outside projects on the owner's behalf)
- 2026-12-18T12:38Z checked: A signed-in user installs an app from Flathub into their own folder and runs it; nothing is written outside the folder; a second user does not see it; tested in a VM in every build
- 2026-12-18T12:38Z Correction by the coordinator: the item about a graphical app on the lab desktop was ticked by mistake a moment ago (a wrong item number) and is open again; it has not been done
- 2026-12-18T13:25Z Main's run on the round-three merge (50296912616, 0a15c55d): every build and test job green, F5 with busctl included.
  - Its housekeeping job failed, for a reason of the tool's own: the sweep tried to delete a cache entry of the merged branch that the coordinator had just deleted by hand;
  - the tool now treats an entry already gone as done
- 2026-12-18T13:26Z asked: Flatpak apps: our policy today covers files only (an app reaches ~/user and its own data, whatever it asks for).
  - For everything else an app still gets what its manifest declares, as on any Linux.
  - Measured on our image (table in spec 03 section 5):
  - an app that declares the whole session bus, or the name org.freedesktop.Flatpak, can run any command as the user outside its sandbox, and so read
  - and write everything the user can, ~/config and other apps' data included (VS Code and other developer tools on Flathub declare the second, to open a host terminal).
  - 'All devices' gives every node in /dev, /dev/kvm included. The ssh and gpg agent sockets let an app sign with the user's keys.
  - The system bus gave no way out in the test. What should the default be for these?
  - My lean is the first: the two that undo the sandbox are removed for every app with no way to grant them (the app runs without them; it fits 'no host terminal'), and the others are off until the user says yes in the permission dialog we already plan (Q141).
  - (1: Remove the two that give the whole user (session bus as a whole, host commands) for every app; ask the user for all devices and the key agents;
  - 2: Ask the user for each of them, the two that give the whole user included, with a plain warning;
  - 3: Leave stock behaviour for now: apps get what they declare, and we revisit with the permission dialog)
- 2026-12-18T22:38Z checked: A graphical app from Flathub draws on the lab desktop under the test compositor
- 2026-12-18T22:38Z A graphical app from Flathub on the lab desktop (the coordinator, lab image of main e9240cf7, Nvidia driver 620.85.02): a test account created and signed in;
  - 'flatpak install --user flathub io.mpv.Mpv' took 27 s and brought the runtime and, by itself, the Nvidia GL extension matching the host's driver (2.4 GB in the user's config/flatpak; the folder's root still holds apps, config and user only);
  - the app, started as the user in its own app scope, drew a moving test picture in a window on the test compositor (picture taken through the KVM), with Nvidia's EGL library loaded inside the sandbox.
  - One step by hand, for the test only: the test compositor runs in root's session, so its socket was opened to the test account; in the product the compositor is the user's own
- 2026-12-21T02:42Z answered: I refuse the existing Linux behavior as the default. Let's start from a "block everything" philosophy.
  - We'll audit every permission and decide whether: A. It's acceptable to restore current flatpak behavior.
  - B. It's acceptable to keep the permission, but the behavior should be tweaked. or C. We should remove it altogether.
- 2026-12-21T02:43Z Coordinator: the owner's answer recorded as D184 (permissions start from 'block everything'; each one audited: keep, change or remove).
  - The audit is its own task, T277, with open question Q171; spec 03 section 5 says the measured state is no longer the intended one. This task's five items are done; it is closed
- 2026-12-21T02:43Z done
