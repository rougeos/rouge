---
id: T301
title: Session: our compositor is what the dev image starts
status: done
owner: coordinator
area: os
created: 2026-12-21
updated: 2026-12-21T09:44Z
---

## Goal

On the TEST/dev image, a session starts our own compositor by default.

Today 'rouge-session start dev' starts the TEST compositor (anvil); ours is in the image and started by nothing (T240, stage one). T240 set two conditions for the switch, and both are met: the outside review (T239) and a run on real hardware (the lab machine, Nvidia, 2026-12-19).

It is the piece between 'the image' and 'windows on real hardware' (the owner, 2026-12-21, to the desktop's coordinator: 'When do you expect that I'll be able to start playing with windows on actual hardware?'). The desktop's coordinator asked the base system to do it; its own pieces (launcher, background, apps) arrive on its image branch.

## Done when

- [x] rouge-session start dev starts our compositor on the TEST/dev image; the TEST compositor stays behind an option
- [x] The session test (G3) passes against ours in every base run, with the contract of spec 34 checked: ready, the socket, a clean stop, what a kill does
- [x] Seen by the coordinator on the lab machine after the merge: a session of ours on the Nvidia card, with its picture

## Log

- 2026-12-21T05:25Z started
- 2026-12-21T05:27Z Memory before the local VM: vm_stat free 0.3 GB, inactive 12.9 GB (about 13 GB available), memory_pressure 78% free; one other test VM running. Starting one aarch64 VM under build/mac-vm-session.
- 2026-12-21T05:27Z Plan: ours by default in rouge-session and the leader (no choice file, or compositor=rouge: ours' drop-in; --compositor anvil: the TEST unit as it is). G3/G4/G5 move to ours; G6 becomes the anvil option's test.
- 2026-12-21T05:29Z Coordinator: the compositor's pin moves with this task, as its own commit on the same branch: to main at 54089050, where the desktop's coordinator landed maximize, fullscreen and its way out (its run 50733560061 read green). One run for both
- 2026-12-21T05:30Z Coordinator's change: the compositor's pin moves to 54089050 (fullscreen work) on the same branch, own commit. Smithay unchanged in its Cargo.lock (82b88fd); bst source fetch with the old cargo-vendor digest passed, so the digest does not move.
- 2026-12-21T05:33Z Committed locally on base/session-ours (not pushed): a51b09b8 the default switch with tests, 18c99d82 the branch in base.yml, 81905b78 the pin to 54089050. Compositor element built at the new pin in rouge-base (bst, through the lock): OK.
- 2026-12-21T05:44Z Disk for the local trial made from main's run 50723499459 (image-aarch64) in build/mac-vm-session, 954 s. About 9 GB available on the Mac. Trial 1: the new G3 and G6 against main's image as it is (the tree before the change), expected to fail.
- 2026-12-21T05:47Z Local VM (main's aarch64 TEST image, this branch's rouge-session, leader, wrapper and the compositor built at 54089050 bound over /usr): rouge-session start dev with no option runs ours through the leader's drop-in; ours logs 'the EGL device is a software one: drawing with pixman' on the virtio card, ready in 454 ms. Screenshot kept under build/.
- 2026-12-21T05:51Z Trial 1 (new G3/G6 on main's image as it is): G3, G5, G6 FAIL as expected.
  - G3: ours by default, ours chose software, ours as the user, ours on the seat: false.
  - G5: (a) (b) (c) (d) (f) (g) false; (e) passed with no kill (vacuous).
  - G6: --software refused without the option, the choice says anvil, ours again without the option: false.
- 2026-12-21T05:55Z Trial 2 (same image, this branch's scripts and the 54089050 compositor bound over /usr): G3 PASS, G6 PASS, G5 FAIL on (c) only.
  - After the third death a dead wayland-1.control (ours' control socket, --control) stayed in the runtime folder: compositor-stopped removed the socket and its lock only.
  - Fix: compositor-stopped also removes NAME.control when the lock is not held. Trial 3: G3 again.
- 2026-12-21T05:57Z Trial 3 (with the fix): G3 PASS, G5 PASS (all 8 checks). Pushed base/session-ours at 7a3fcad8 (4 commits: a51b09b8 default switch and tests, 18c99d82 branch in base.yml, 81905b78 pin to 54089050, 7a3fcad8 control socket). Base run 50739119369 queued; waiting with ci-wait (75 min max).
- 2026-12-21T06:16Z Where I am (06:16Z): already pushed at 05:57Z (7a3fcad8, before main moved to f2654580); base run 50739119369 in progress since 05:59Z.
  - Local trials done: G3, G5, G6 seen failing on main's image, then passing with this branch's files and the 54089050 compositor (one fix found and made: a dead control socket after the start limit).
  - Left: merge origin/main (f2654580) locally now; push the merge only after run 50739119369 ends, since a push now would cancel it; then a second run for the merged tree.
- 2026-12-21T06:16Z Merged origin/main (f2654580) locally as 59c5978e: no conflict; base.yml keeps the branch line, stack.bst and product-absent are main's as they are (this branch did not touch them). No shell.d piece is installed by main's launcher yet, so ours starts no shell piece in G3. Push waits for run 50739119369 to end.
- 2026-12-21T06:54Z Run 50739119369 (7a3fcad8, before the merge): success, 56.6 min, every job green. Graphics group: G1, G2, G3, G5, G6 pass, G4 recorded; in G3 ours logged 'the EGL device is a software one: drawing with pixman' on the CI VM's virtio card.
  - Pushing the merge of main (59c5978e) now, as the coordinator asked; a second run for the merged tree.
- 2026-12-21T06:55Z Pushed 59c5978e (merge of main f2654580). Base run 50746746594 queued; waiting (75 min max).
- 2026-12-21T08:01Z Run 50746746594 (59c5978e, the merge of main f2654580): success, 63.1 min, every job green; graphics: G1, G2, G3, G5, G6 pass, G4 recorded.
  - Branch base/session-ours ready for the coordinator: 7a3fcad8 and its merge 59c5978e. base.yml's branch line to remove at the merge.
  - Not done here: the lab machine (coordinator's, after the merge); the spec 34 sentences go in the report.
- 2026-12-21T08:01Z checked: The session test (G3) passes against ours in every base run, with the contract of spec 34 checked: ready, the socket, a clean stop, what a kill does
- 2026-12-21T08:02Z Coordinator: the branch read (the tool, the leader, the stop hook, the element's pin, the tests) and its picture looked at: a client's window in the middle of our compositor's background with the pointer, drawn in software in a VM. Run 50746746594 on the merge of main green, every job, 63.1 min. Merged with the branch line taken out of base.yml and spec 34's eight sentences corrected. One check of the old G6 is gone with the default: that one user's choice leaves a second user's unit alone; G3 still checks that nothing is written under /run/systemd/user, which is what would reach a second user. Lab check on the Nvidia card after main's run
- 2026-12-21T08:50Z Coordinator: main's run 50756343822 on the merge failed, 45.4 min, on one check that is not this task's: the services test SV11, case c (accounts O), where systemd's line for the refused start job was not in the journal window; the refusal itself and nothing-written passed. Every graphics, session and integrity job passed. The lab tag was held, as the rule says. That failure is T311, with the services agent. The lab check waits for the next main run (50759663884, the publishing merge, which holds this change too)
- 2026-12-21T09:44Z Coordinator: seen on the lab machine after the merge, on the image the first publish made (304bb097): rouge-session start dev started our compositor; its ready line: HDMI-A-1 on /dev/dri/card1, OpenGL ES on NVIDIA GeForce RTX 5080, 2560x1440 at scale 1, ready in 492 ms; the session unit and the compositor unit active, seat0, tty8, type wayland. Picture read through the KVM: our compositor's plain scene with the pointer (that image predates the background piece). The session is left running on the machine
- 2026-12-21T09:44Z checked: rouge-session start dev starts our compositor on the TEST/dev image; the TEST compositor stays behind an option
- 2026-12-21T09:44Z checked: Seen by the coordinator on the lab machine after the merge: a session of ours on the Nvidia card, with its picture
- 2026-12-21T09:44Z done
