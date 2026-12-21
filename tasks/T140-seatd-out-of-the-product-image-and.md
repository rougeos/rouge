---
id: T140
title: seatd out of the product image, and gamemode dropped or tamed
status: done
owner: os coordinator
area: os
created: 2026-12-18
updated: 2026-12-18T08:20Z
---

## Goal

Two leftovers of the session layout (T085, spec 32 C1 and C5). Decided by the coordinator on 2026-12-18: logind is the only owner of seats and devices in the product; gamemode does not stay as it is.

## Done when

- [x] seatd is out of the product image: the graphics test tool starts its compositor inside a logind session, and seatd is either gone or only in the TEST image
- [x] gamemode is dropped from the image, or shipped with our own settings that leave the processor governor and the split-lock protection alone; the choice and its reason are in spec 24

## Log

- 2026-12-18T05:46Z started
- 2026-12-18T05:46Z Handed to an agent by the coordinator (brief names the task; own worktree and branch, never main)
- 2026-12-18T05:51Z Found: seatd comes from fdsdk vm/config/seatd.bst (preset) + components/libseat.bst; in the product only seatd.bst pulls libseat;
  - anvil (TEST) links libseat, built with the logind backend. gamemode-daemon is listed by rouge/system.bst and enabled by our user preset;
  - read gamemode 1.8.2 at the pinned commit: governor to performance and split_lock_mitigate=0 through polkit-gated pkexec helpers (root or the gamemode group only), ioprio BE0, screen-saver inhibit, renice off.
- 2026-12-18T05:53Z Commit cacebbd3 pushed to base/seatd; base run 50235467314 started.
- 2026-12-18T06:51Z Run 50235467314: anvil ran in logind session c3 (Service=login, Type=wayland, Class=user, seat0, tty7/VTNr=7, Active=yes, cgroup session-c3.scope, /run/user/0);
  - all G1 drawing checks ok, seatd inactive; product images rouge and rouge-nvidia carry no seatd/gamemoded file.
  - Failed only on two bugs in my checks (VT read as 'tty7'; ls exit under pipefail in lint). Fixed and pushed.
- 2026-12-18T07:33Z Run 50243334193 (cab81ca1): every job green. G1 pass with the logind-session and no-seatd checks; lint on both arches: seatd_gamemoded_absent for rouge (and rouge-nvidia on x86_64).
  - Ready for review; lab check of rouge-test-graphics start/session on the real screen left to the coordinator.
- 2026-12-18T07:33Z checked: seatd is out of the product image: the graphics test tool starts its compositor inside a logind session, and seatd is either gone or only in the TEST image
- 2026-12-18T07:33Z checked: gamemode is dropped from the image, or shipped with our own settings that leave the processor governor and the split-lock protection alone; the choice and its reason are in spec 24
- 2026-12-18T07:34Z Reviewed by the coordinator and merged into main (6707b4e4) on the green run 50243334193: the compositor in a logind session (active, wayland, class user, seat0, its own terminal), seatd not running, both product images without seatd or gamemode's daemon.
  - The gamemode proposal is settled in spec 24 section 12.10: dropped. The branch, its worktree and its cache entries are deleted.
  - Still to do before done: the lab machine with Nvidia's driver (picture, the session as logind shows it, keyboard and mouse), on the lab image main's run builds
- 2026-12-18T08:14Z Lab check on the x86_64 test machine with Nvidia's driver, by the coordinator, on the lab image built from the merge (6707b4e4; update 83 MiB in 5 s, back after 56 s, 0 failed units, start-up 15.3 s): seatd is present in the TEST image but disabled and not running, no socket;
  - gamemode's daemon and its unit are absent.
  - The graphics run passed as before the change (the compositor on the RTX 5080 through OpenGL ES 3.2, the shared-memory, EGL, Vulkan and wgpu-on-Vulkan clients at 60 frames a second; wgpu on OpenGL still finds no adapter, which is T129).
  - The compositor's session as logind shows it: active, wayland, class user, seat0, its own terminal (tty7), not remote, in its own session scope.
  - Input through logind: the compositor opened 11 input devices; the pointer moved to the middle of the screen through the KVM shows there in a screenshot;
  - the quit key combination sent through the KVM ended the compositor (its log: Quitting). Machine left on its console, 0 failed units.
  - Results in build/lab/results/seat-20261218 and graphics-seat-20261218-001135 (not tracked)
- 2026-12-18T08:20Z Main's run on the merge (50249149448, 6707b4e4) read by the coordinator: every job green, 47 min from start to last result (07:33 to 08:20 UTC), the graphics group with the logind session checks included
- 2026-12-18T08:20Z done
