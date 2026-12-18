---
id: T140
title: seatd out of the product image, and gamemode dropped or tamed
status: in-progress
owner: os coordinator
area: os
created: 2026-12-18
updated: 2026-12-18T06:51Z
---

## Goal

Two leftovers of the session layout (T085, spec 32 C1 and C5). Decided by the coordinator on 2026-12-18: logind is the only owner of seats and devices in the product; gamemode does not stay as it is.

## Done when

- [ ] seatd is out of the product image: the graphics test tool starts its compositor inside a logind session, and seatd is either gone or only in the TEST image
- [ ] gamemode is dropped from the image, or shipped with our own settings that leave the processor governor and the split-lock protection alone; the choice and its reason are in spec 24

## Log

- 2026-12-18T05:46Z started
- 2026-12-18T05:46Z Handed to an agent by the coordinator (brief names the task; own worktree and branch, never main)
- 2026-12-18T05:51Z Found: seatd comes from fdsdk vm/config/seatd.bst (preset) + components/libseat.bst; in the product only seatd.bst pulls libseat; anvil (TEST) links libseat, built with the logind backend. gamemode-daemon is listed by rouge/system.bst and enabled by our user preset; read gamemode 1.8.2 at the pinned commit: governor to performance and split_lock_mitigate=0 through polkit-gated pkexec helpers (root or the gamemode group only), ioprio BE0, screen-saver inhibit, renice off.
- 2026-12-18T05:53Z Commit cacebbd3 pushed to base/seatd; base run 50235467314 started.
- 2026-12-18T06:51Z Run 50235467314: anvil ran in logind session c3 (Service=login, Type=wayland, Class=user, seat0, tty7/VTNr=7, Active=yes, cgroup session-c3.scope, /run/user/0); all G1 drawing checks ok, seatd inactive; product images rouge and rouge-nvidia carry no seatd/gamemoded file. Failed only on two bugs in my checks (VT read as 'tty7'; ls exit under pipefail in lint). Fixed and pushed.
