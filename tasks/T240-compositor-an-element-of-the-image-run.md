---
id: T240
title: Compositor: an element of the image, run by the session's unit on the dev image
status: done
owner: image agent
area: kit
created: 2026-12-19
updated: 2026-12-19T11:14Z
---

## Goal

Our compositor (desktop/compositor/, T236) as an element of the image, so that the dev image's session runs it instead of the example compositor, with nothing copied by hand:
- a BuildStream element that builds the crate with its crates vendored (the base system's cargo-vendor plugin), installed where the session's unit expects a compositor;
- the dev and TEST images' session unit pointing at it (the example compositor kept as a named alternative for the base system's own tests if its coordinator wants that);
- the build's time and memory on the hosted runner measured;
- and the VM test of the session passing with it.

Every change under os/ and to the base workflows is agreed with the base system's coordinator first and made on a base/ branch; nothing is pushed there while a base run is in progress.

## Done when

- [x] The proposal (element, where it installs, what the unit runs, what the base system's tests need) agreed with the base system's coordinator.
- [x] A base/ branch builds the image with the element; build time and peak memory logged; the session's VM test passes with our compositor as the unit's program.
- [x] Checked by the coordinator; merged by the base system's coordinator or with its word.

## Log

- 2026-12-19T03:21Z The proposal sent to the base system's coordinator: an element like the example compositor's (same dependencies, crates vendored by the base system's plugin, no patch of Smithay), installed as the unit's program in the TEST and dev images;
  - the example compositor kept for the base system's own graphics tests; what ours lacks against it (an output scale option, Xwayland, a run on a real GPU).
  - Waiting for its answer before any push.
- 2026-12-19T03:22Z started
- 2026-12-19T03:22Z assigned: image agent
- 2026-12-19T03:22Z The base system's coordinator agreed, in two stages.
  - Stage one now, on base/compositor-element:
  - the element rouge/compositor.bst (our repository as a git source pinned at a commit of main, crates vendored by the base system's plugin, same dependencies as the example compositor's element), in own-elements and in the TEST and dev stack, started by nothing;
  - a lint check that no product image holds the binary; build time, peak memory and a check that the element's key does not move with unrelated changes.
  - Stage two after their T237 is on main: 'rouge-session start USER --compositor anvil|rouge' (default the example compositor for now), the unit's variant without the wrapper, and one new session test with ours.
  - The default flips to ours after the outside review (T239) and a run on real hardware, which the base system's coordinator does on the lab machine. The image agent does stage one.
- 2026-12-19T03:31Z Element written: os/elements/rouge/compositor.bst (our repository at a8b0d254, a main commit after 9e975c82, then cargo-vendor on desktop/compositor/Cargo.toml, ref f917fd48...; Smithay comes from that lock file at 82b88fd, the commit anvil's sources pin; a comment says the two move together).
  - Same build-depends and depends as test/anvil.bst minus its patch tool; installs /usr/libexec/rouge-compositor and licences (ours, Smithay's).
  - Carried by oci/test/stack.bst only, listed in own-elements, started by nothing.
  - Lint: rouge-test lists the binary; each product image must not have /usr/libexec/rouge-compositor. base.yml gets the branch name in on.push.branches (on this branch only, as os/docs/ci.md says).
  - Local measured build in the BuildStream sandbox (build machine, 10 processors, max-jobs 8, rustc 1.100.0): cargo 45 s, peak rustc RSS 1.66 GB (the rouge_compositor crate itself).
  - Key check: bst show of rouge/compositor.bst and oci/test/stack.bst gave the same keys (3af7d3fb..., b55f7a42...) before and after editing an unrelated file under os/docs and one under kit/;
  - the element's key depends only on its two pinned refs, its dependencies and its commands. Pushed base/compositor-element at 90684742; base run 50437985911.
- 2026-12-19T03:46Z A wait that is not this task's:
  - the base system's coordinator reports that until about 05:30 UTC every arm64 image job of the base workflow takes 85 to 115 minutes instead of 7 (main's arm64 cache entry for the unserved freedesktop-sdk elements was pruned by mistake; fixed on main, the entry is being rebuilt).
  - The run on base/compositor-element is left to finish, not cancelled; x86_64 jobs are read meanwhile; the branch merges main before its next push.
- 2026-12-19T03:46Z Waiting on the shared cache, not on this work: run 50437985911's arm64 image job rebuilds freedesktop-sdk's unserved elements because main's arm64 cache entry was pruned (fixed on main in d8c149f1);
  - the arm64 job takes 85 to 115 min until it is rebuilt. Not cancelled; the wait's end moved to two hours from the run's start; reading the x86_64 jobs meanwhile.
  - Next push merges origin/main first.
- 2026-12-19T03:56Z x86_64 image job of run 50437985911 green in 22.5 min: rouge/compositor.bst fetched in 20 s (repository 3 s, cargo vendor 4 s) and built in 2 min 27 s on a 4-processor runner (cargo 2 min 19 s);
  - the step that builds the images took 12.5 min, of which the images themselves (oci/image, oci/test/image, oci/nvidia/image, about 2.5 min each, never cached) and the compositor are most. aarch64 image job still rebuilding freedesktop-sdk's pruned entry.
- 2026-12-19T05:35Z Two hours from the start of run 50437985911 (05:34 UTC): every x86_64 job is green (image, lint, accounts, updates, integrity, graphics among them);
  - the aarch64 image job's Build step has run since 03:34:58 (2 h), still rebuilding freedesktop-sdk's arm64 artifacts after the pruned cache entry; its limit is 300 min.
  - Question to the coordinator: keep waiting (I go on until 06:35 UTC, then ask again), or prove the element's binary in the VM from another source? Not cancelled.
- 2026-12-19T05:44Z The coordinator's answer: keep waiting, not this branch's fault (main's own rebuilding run is in the same state after two hours; the base system's coordinator is told, with the times).
  - The agent writes up what x86_64 already settles and prepares stage two as a patch to read; the VM proof of the arm64 binary comes when the arm64 image exists.
- 2026-12-19T05:46Z Stage one, what x86_64 settles (run 50437985911, branch head 90684742): element fetch 20 s (repository 3 s, cargo vendor 4 s, staging 2 s), build 2 min 27 s on the 4-processor runner (cargo 2 min 19 s).
  - Peak memory was not sampled on the runner;
  - in the same BuildStream sandbox on our build machine (max-jobs 8, rustc 1.100.0) the build took 45 s and the largest rustc (the rouge_compositor crate) peaked at 1.66 GB, so a runner's 16 GB is far off.
  - Lint: rouge-test holds /usr/libexec/rouge-compositor (6.4 MB, stripped) and its licences; rouge_compositor_absent_rouge=yes and rouge_compositor_absent_rouge-nvidia=yes.
  - Key check: bst show gave rouge/compositor.bst 3af7d3fb... and oci/test/stack.bst b55f7a42... both before and after an edit under os/docs and one under kit/ (inputs are only the two pinned refs, the dependencies and the commands). x86_64 image job 22.5 min:
  - build step 12.5 min (16 elements built, the three images about 2.5 min each since images are never cached, the compositor 2.5 min, filesystems about 0.6 min each), cache restores 2.3 min, an earlier build step 2.3 min, the export 3 min.
  - Stage two on paper (not pushed): build/t240/stage2.patch in the main checkout's build folder. It moves the pin to main c76ee52f (after 9772de71; the vendored crates' digest is unchanged, f917fd48...);
  - rouge-session start USER --compositor anvil|rouge (default anvil):
  - rouge writes a runtime drop-in /run/systemd/user/rouge-compositor.service.d/50-rouge-session.conf (NotifyAccess=main, EnvironmentFile= emptied, ExecStart=/usr/libexec/rouge-compositor [--scale S]), reloads the user's manager if it runs, refuses --software;
  - anvil removes the drop-in; status prints the unit's program. test/session.bst depends on rouge/compositor.bst.
  - Test G6 beside G3 (same function, comp=rouge; group graphics): the same checks with the compositor found by path (its name is longer than pgrep -x reads), G5's crash checks in G6's record, G4 not repeated, plus 'stop leaves the compositor inactive with result success'.
  - Notes for the test writer: with the pin moved, --layer-shell no longer exists and --shell <command> is new; popup grabs need the input and a sent event's serial;
  - the unit runs no shell processes unless --shell is given. Waiting on the arm64 image (cache rebuild) for the VM proof.
- 2026-12-19T05:54Z Run 50437985911 green, arm64 included (05:53 UTC).
  - Where the arm64 image job's 2 h 19 min went:
  - the Build step took 123 min 48 s and built 185 elements,
  - almost all freedesktop-sdk's (Pull Queue 1 of 676 pulled from their cache, 185 built: mesa 15.4 min, glycin 9.8, cargo-c 6.9, systemd-base 5.6, gstreamer-plugins-rs 5.3, spirv-tools 4.8, git-minimal 4.1 and so on, element times summing to about 122 min, run 2 to 4 at a time),
  - i.e. the pruned freedesktop-sdk arm64 entry;
  - the rest of the job was about 14 min (cache restores 2.3, coverage 1, saves and export about 7).
  - Ours: rouge/compositor.bst fetched in 33 s and built in 2 min 18 s (cargo 2 min 10 s) on arm64, key 3af7d3fb..., the same key bst show gave locally before the push.
- 2026-12-19T06:02Z VM proof of the element's own binary (pre-review: pin a8b0d254, before the review's fixes in d29227e7): my VM remade from run 50437985911's aarch64 TEST image (7 min, SSH in 19 s);
  - /usr/libexec/rouge-compositor from the image (6.2 MB, sha256 fdc23c68...) with its two licences.
  - Through the README's drop-in (NotifyAccess=main, EnvironmentFile emptied, ExecStart=/usr/libexec/rouge-compositor --control) and rouge-session start dev: ready on wayland-1 in 287 ms, pixman (software EGL device found), 1280x800 at 75 Hz;
  - the canvas from the kept payload, started as dev's transient unit with nothing set, had its first frame in 0.54 s;
  - the control socket listed one window, Canvas, 1280x800 at 0,0, focused, and its picture is build/t240/control-picture.png (the canvas's type specimen with its own title bar). rouge-session stop dev:
  - session unit inactive, compositor unit 'inactive success', no wayland socket, lock or control socket left, the canvas exited (display connection broken, as with anvil).
  - Warnings in the compositor's log: 'Unable to become drm master, assuming unprivileged mode', 'using legacy fbadd', the control socket's own warning, and at stop 'Failed to restore previous state: Invalid argument' from Smithay's DRM device.
  - Drop-in removed, VM stopped. Stage one is done on my side; stage two waits for the base system's coordinator's word.
- 2026-12-19T06:02Z Stage one read by the coordinator: the element on the branch (pin, sources, depends, what it installs), the run (green on every job), and the picture taken through the control socket in the VM (the canvas full-screen at 1280x800 under the image's own binary).
  - The stage-two patch read too; one fault noted (the drop-in under /run/systemd/user/ is read by every user's manager, so the choice of compositor is not per user).
  - Sent to the base system's coordinator with two questions: who merges, and whether stages one and two merge together so that main never carries the pre-review pin;
  - and whether its session fixes are on main.
- 2026-12-19T06:03Z The base system's coordinator's answers:
  - it takes stage one's merge, once the element's pin is moved on the branch to the reviewed compositor (main's 9772de71 or later) and one run is green, so that main never carries the pre-review binary and the lab image carries the reviewed one for a first real-GPU run by hand.
  - Its session fixes (T237) are not on main yet (later today); stage two stays unpushed until then and is laid over the new files.
  - Its ruling on the fault the coordinator found: the choice of compositor is per user (the tool records it under /run/rouge-session/, the session's leader writes the drop-in in the user's own runtime unit folder and removes it when the session ends).
  - The agent is told all three.
- 2026-12-19T06:04Z Merged origin/main into base/compositor-element (holds d8c149f1, d29227e7, 9772de71); pin moved to main 6212ed31 (nothing under desktop/compositor changed after it);
  - the vendored crates' digest is unchanged (f917fd48...); header now says layer-shell goes to the shell's own processes started with --shell <command> and that --layer-shell is gone.
  - Pushed 90f06a4a; base run 50452208853. Waiting with an end at about 35 min, then one status call.
- 2026-12-19T06:05Z Stage two patch reworked on paper for the ruling (build/t240/stage2.patch, not pushed; to be laid over T237's files when it lands): rouge-session start USER --compositor anvil|rouge records the choice in root's /run/rouge-session/USER (0644; no file = anvil; --software refused with rouge);
  - the session's leader, as the user, reads it, writes the drop-in into $XDG_RUNTIME_DIR/systemd/user/rouge-compositor.service.d/50-rouge-session.conf (NotifyAccess=main, EnvironmentFile emptied, ExecStart=/usr/libexec/rouge-compositor [--scale S]),
  - reloads the user's manager, starts the unit, and removes the drop-in (with a reload) when the session ends.
  - Nothing under /run/systemd/user.
  - G6 gains: while A's session runs ours, a second user B's unit runs anvil's wrapper and has no drop-in, there is none under /run/systemd/user, and A's choice file is root:644;
  - A's next start without --compositor runs anvil with no drop-in and no choice file left. status printing the program and the 'inactive success' check after stop kept.
- 2026-12-19T06:39Z Run 50452208853: both image jobs green;
  - at the 35-min bound (06:38) the test jobs were still running. arm64 image job 22.4 min, cache hit:
  - freedesktop-sdk's entries restored (fdsdk-aarch64 and fdsdk-all-aarch64 from this branch's run 50437985911, saved after the rebuild),
  - and its Build step took 13 min building only ours (accounts, initramfs, the compositor 2 min 16 s with cargo 2 min 9 s, the filesystems, and the images about 3.5 min each).
  - Proving the new binary in the VM now.
- 2026-12-19T06:46Z VM proof of the reviewed binary (pin 6212ed31) from run 50452208853's arm64 TEST image (sha256 be4d0029...; --help lists --shell CMD and no --layer-shell): drop-in by hand with ExecStart=/usr/libexec/rouge-compositor --control --shell "sh -c 'echo t240-shell-check: no shell here >&2;
  - exit 69'"; rouge-session start dev: ready on wayland-1 in 275 ms, pixman.
  - The shell process started (pid 2627), its stderr line went to the compositor's log, and it was left stopped at once: 'shell process ... ended (exit status: 69), asking not to be started again: t240-shell-check: no shell here'.
  - The canvas (kept payload, dev's transient unit, nothing set) first frame in 0.59 s; the control socket listed one window, Canvas 1280x800 at 0,0, focused;
  - picture build/t240/control-picture-2.png. rouge-session stop dev: compositor unit 'inactive success', no socket, lock or control socket left, no canvas and no shell process left.
  - Same warnings as before (no DRM master, legacy fbadd, the control socket's warning, Smithay's 'Failed to restore previous state' at stop). Drop-in removed, VM stopped.
  - The run's test jobs are still in progress at this writing; base.yml's branch line left for the base system's coordinator.
- 2026-12-19T06:47Z The coordinator read the second control-socket picture (the canvas under the reviewed binary from run 50452208853's arm64 TEST image) and the branch's diff against main (four files; pin at main 6212ed31), and handed stage one to the base system's coordinator for its reading and merge.
  - Tests of the run still in progress at 06:47 UTC; images, lints and the graphics group green.
- 2026-12-19T06:57Z Run 50452208853 completed with success (every job; lab skipped as on any branch). The base system's coordinator is told: stage one is its to read and merge.
- 2026-12-19T06:58Z Stage one is on main at a5799213, merged by the base system's coordinator after its own reading (the base.yml line removed, the branch and its cache entries deleted).
  - The TEST and lab images of main now carry the reviewed compositor; the first run on a real card is the base system's, from the next lab image, and the log and a picture come back here.
  - Stage two waits for its session fixes (T237) and starts a new branch then; added to it: the element ships the licence texts of every vendored crate, generated at build time.
- 2026-12-19T06:58Z checked: The proposal (element, where it installs, what the unit runs, what the base system's tests need) agreed with the base system's coordinator.
- 2026-12-19T06:58Z Stage one merged to main at a5799213 by the base system's coordinator; branch base/compositor-element and its cache entries deleted: not to be pushed again.
  - Stage two waits for the word that T237 has landed, on a new branch from main; build/t240/stage2.patch kept as it is, to be laid over T237's unit, leader and wrapper.
  - Added to stage two, as a step of the element: ship the licence texts of every vendored crate, generated at build time from the vendored tree (no hand-kept list).
  - Method planned: in install-commands, for each directory in .cargo-home/vendor, copy its LICENSE*, LICENCE*, COPYING*, NOTICE* and UNLICENSE files to %{datadir}/licenses/rouge-compositor/crates/<name>-<version>/, and write an index of name, version and the Cargo.toml license field;
  - the build fails if the number of vendored crates differs from the lock file's packages less our own (144 in desktop/compositor/Cargo.lock at main, rouge-compositor included, so 143 vendored),
  - or if a crate has no licence file and no license field. cargo vendor copies every lock entry (dev-dependencies and other platforms' crates included), so this ships a superset of what the binary links;
  - the log will say so with the count. VM stopped. Waiting for the coordinator's word.
- 2026-12-19T07:52Z First run on a real card, by the base system's coordinator on the lab desktop from main's image (run 50457118931, a5799213, the element at the reviewed pin), through a drop-in by hand: ready in 250 ms, OpenGL ES on the Nvidia card chosen by itself at 2560x1440;
  - three test clients at 60.6 to 61.1 fps, two of them giving dmabuf buffers from the Nvidia driver (never run before); 70 MB; stop clean (unit inactive, result success, no socket or lock left).
  - One ERROR line at stop from the DRM device ('Failed to restore previous state', EINVAL). The coordinator read the screen's picture (the client's rectangle and our pointer over it).
  - Asked next, in order: whether the next session draws after our stop, the control socket's picture and frames on the card, two clients at once, and a kill under the unit after the session fixes land.
  - Not tried: input, resize, a second screen, sleep.
- 2026-12-19T07:54Z Lab tries 1 to 3 by the base system's coordinator (07:53 UTC), read by the coordinator with both read-back pictures:
  - after a stop under our compositor the next session draws (ours again: ready in 251 ms, 61.3 fps; then the test compositor: 61.1 fps) and the text console is back, so the DRM device's ERROR line at stop is noise on that machine;
  - no frame drawn while idle (1 frame at 2.5 s and still 1 at 6.5 s);
  - with a client drawing, frame interval median 16.677 ms (min 15.75, max 17.62) against a refresh of 16.680, time to draw median 535 microseconds;
  - the control socket's picture works on the card (GLES read-back, 2560x1440); two dmabuf clients at once (EGL and Vulkan) stacked and focused as listed, interval median 16.675 ms.
  - Try 4 (a kill under the unit) after the session fixes land.
- 2026-12-19T08:13Z The base system's session fixes (T237) are on main at 99de4399;
  - the two points marked 'to be confirmed by the desktop's coordinator' in spec 34 (exit 0 on SIGTERM; the socket and lock removed by the compositor on a clean exit and by the unit after a kill) are confirmed as written.
  - Stage two started on a new branch, base/compositor-session, laid over the rewritten unit, leader and wrapper: the drop-in overrides only the lines marked TEST.
- 2026-12-19T08:19Z Stage two started on base/compositor-session from main 99de4399, laid over T237: rouge-session start USER --compositor rouge (refuses --software/--hardware with it) writes root's /run/rouge-session/USER (644);
  - the leader turns it into $XDG_RUNTIME_DIR/systemd/user/rouge-compositor.service.d/50-rouge-session.conf (Description, NotifyAccess=main, EnvironmentFile=, ExecStart= ours --control) with a daemon-reload before its start, and removes it in ended();
  - stop removes the choice. Upholds=, Before= and both ExecStopPost lines untouched.
  - Tried in the VM on stage one's disk with the new scripts bound over the old: drop-in in the user's runtime folder only, nothing under /run/systemd/user, stop leaves inactive/success and no socket, drop-in or choice;
  - ours again then anvil both ready; ours failing before ready (our binary with a DRM device that does not exist) ran once, unit inactive dead NRestarts 0, leader exit 1, tty1, drop-in gone.
  - Licence step written and run on the element's checked-out sources: 143 vendored = 143 lock packages with a source, 143 folders plus INDEX (1.7 MB; 12 crates have only a licence field, none has neither);
  - a fake extra folder and a crate with its field removed both fail it.
- 2026-12-19T08:20Z Branch base/compositor-session is at main 99de4399; 84e19051 (Node from source, T231) is not an ancestor (git merge-base --is-ancestor: 1). main will not be merged into it until told.
  - First local build of the element failed in the licence step: the build sandbox has no sed or grep; the step is rewritten in plain shell (same output on the checked-out sources: 143/143/143).
- 2026-12-19T08:22Z Pushed 4702b2c8 (stage two, one commit) to base/compositor-session; base run 50464748508 started 08:22 UTC.
  - The element built locally first (licence step: 143 vendored crates, 143 lock packages besides ours, 143 folders). Wait bounded at 45 min, then one status call.
- 2026-12-19T09:14Z Lab try 4, by the base system's coordinator on main's image with its session fixes: kill -9 of our compositor under the unit, with an EGL client connected.
  - 87 ms: the unit restarting, the 'desktop is up' target inactive, the dead socket and lock removed by the unit's stop-post step; 1129 ms: the new process started (the unit's one-second delay);
  - 1411 ms: unit active, target active, the same socket name back; about 280 ms from start to active.
  - The client that was connected ended itself (exit 1): nothing reconnects a client after a compositor crash today. After: 61 fps on EGL and Vulkan; stop clean.
  - Not tried: a second kill inside the start limit, sleep and wake.
- 2026-12-19T09:15Z Run 50464748508 (4702b2c8): at the 45-min bound still in progress (accounts and tamper groups);
  - image, lint, graphics, memory, boot, product and updates jobs green. arm64 image job 16.8 min, freedesktop-sdk restored from the cache (fdsdk-aarch64 entry of run 50449305323);
  - compositor fetch 13 s, build 1 min 24 s; x86_64 image job 27.5 min.
  - G6 PASS in 64 s, all 14 checks (client 0.998 of its window, 601 frames; second user untouched; kill restarted; stop inactive/success with no drop-in or choice; ours again then anvil ready; ours failing before ready ends the session once).
  - G1, G3 and G5 PASS. VM proof on the run's arm64 image: rouge-session start dev --compositor rouge with no drop-in by hand: the leader's drop-in under /run/user/1000/systemd/user only, nothing under /run/systemd/user, choice root 644, ours as dev in session.slice, target active;
  - a client's 280x176 window drawn at 75 fps (picture kept under build/t240); stop: inactive success, no socket, drop-in or choice left.
  - Image holds /usr/share/licenses/rouge-compositor/crates: 143 crate folders plus INDEX, 1.7 MB. VM stopped. Not merged; the base.yml line stays for the coordinator.
- 2026-12-19T09:16Z Stage two: run 50464748508 completed with success on every job;
  - the coordinator read the session's diff (the per-user choice, the drop-in replacing only the TEST lines)
  - and the VM picture (a client drawn under our compositor started by 'rouge-session start dev --compositor rouge' with nothing by hand), and handed it to the base system's coordinator to read and merge.
  - The pin stays at 6212ed31 for this merge; it moves to the cascade fix (4afd210e or later) in a small branch after main's Node cache entry is saved.
- 2026-12-19T09:17Z Plan for base/compositor-pin (on paper until the stage-two merge lands; then a new branch from that main, one commit, one run): (1) pin rouge/compositor.bst to main's 4afd210e (cascade fix, T241);
  - desktop/compositor/Cargo.lock and Cargo.toml are unchanged from 6212ed31 to 4afd210e, so the cargo-vendor digest should stay f917fd48..., to be confirmed with a local source track and fetch before the push;
  - (2) G6: a missing rouge-session or /usr/libexec/rouge-compositor becomes a failed check, not 'recorded':
  - G6 runs only in integrity.yml's graphics group, on the TEST disk (rouge-test, --disk out/test.raw), and no other workflow or tool runs it (mac-vm test-graphics runs G1 and G2 only), so no 'recorded' case is kept;
  - (3) nothing else.
- 2026-12-19T10:25Z base/compositor-pin from main 4e4231d0: desktop run 50475401203 on 4e4231d0 green (10:24 UTC) before pinning.
  - One commit 3864cd27: rouge/compositor.bst pinned to 4e4231d0 (lock file unchanged since 6212ed31, vendored digest f917fd48 accepted by a local fetch; local build 50 s, licence step 143 vendored / 143 lock packages / 143 folders);
  - G6 now fails, not 'recorded', when the TEST image lacks rouge-session or the compositor; base.yml branch line.
  - No shell piece or folder added. Base run 50475984648 started; wait bounded at 70 min (last run's length plus ten), then one question.
- 2026-12-19T11:11Z Base run 50475984648 (3864cd27, pin 4e4231d0) green in 45 min, every job: arm64 image 23.7 min, x86_64 image 25.4 min; compositor fetch 16/18 s, build 2 min 16 s arm64 / 2 min 20 s x86_64;
  - lock unchanged, 143 crates with licence folders (local build); G6 PASS in 64 s, all 14 checks.
  - Ready for the base system's coordinator to merge; the base.yml line comes out at the merge.
- 2026-12-19T11:12Z The pin branch read by the coordinator:
  - base/compositor-pin, one commit 3864cd27 (the element at main's 4e4231d0; G6's guard a failure instead of 'recorded'),
  - base run 50475984648 green on every job in 45 minutes (image 23.7 min arm64, 25.4 min x86_64; the compositor built in 2 min 16 s and 2 min 20 s; 143 crates with their licences; G6's 14 checks in 64 s).
  - One fault found in the reading, small: the new guard joins its two commands with ';', so its status is the second command's alone and a TEST image without rouge-session but with the compositor would pass the guard (the next step, which calls rouge-session, would still fail).
  - To be made '&&' in the next branch that touches that file, not worth a run of its own. Passed to the base system's coordinator to merge.
- 2026-12-19T11:14Z The pin branch is on main as ae7adcd7 (merged by the base system's coordinator, with the guard's two commands joined by && as the coordinator's reading asked).
  - Stage two on real hardware, by the base system's coordinator on the lab desktop (x86_64, Nvidia card, 2560x1440, main's lab image at 7c3bb2a1, reached by an update): rouge-session start dev --compositor rouge with nothing by hand;
  - the unit's process is the image's compositor in session.slice; EGL and Vulkan clients at about 61 frames a second;
  - kill -9 with a client connected: target inactive at 103 ms, new process at 1054 ms, active again at 1390 ms, one restart counted, the connected client ends, new clients draw;
  - stop leaves no socket, no drop-in and no choice file.
  - One log line to confirm one day: Smithay's 'Unable to become drm master, assuming unprivileged mode' (believed expected when the device comes from logind).
- 2026-12-19T11:14Z checked: A base/ branch builds the image with the element; build time and peak memory logged; the session's VM test passes with our compositor as the unit's program.
- 2026-12-19T11:14Z checked: Checked by the coordinator; merged by the base system's coordinator or with its word.
- 2026-12-19T11:14Z done

## Result

The desktop's compositor is an element of the TEST, dev and lab images (rouge/compositor.bst, built from main's pinned commit with its vendored crates and their 143 licences in about 2 minutes 20 seconds; product images carry none of it, by the lint), and a user's session can be started with it:

rouge-session start USER --compositor rouge.

Three branches merged by the base system's coordinator: the element (a5799213), the session's option and its VM test G6 (7c3bb2a1), and the pin at 4e4231d0 with the shell's processes and the declarations reader (ae7adcd7).

Proven in the image's own test (G6, 14 checks) and on real hardware by the base system's coordinator (the lab desktop's Nvidia card at 2560x1440: about 61 frames a second with GPU buffers, a killed compositor back in 1.4 s, a clean stop).

Not done here: the framework and the desktop's pieces in the image (T257), and input, a second screen and sleep on real hardware.
