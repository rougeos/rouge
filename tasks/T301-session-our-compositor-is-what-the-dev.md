---
id: T301
title: Session: our compositor is what the dev image starts
status: in-progress
owner: coordinator
area: os
created: 2026-12-21
updated: 2026-12-21T05:33Z
---

## Goal

On the TEST/dev image, a session starts our own compositor by default.

Today 'rouge-session start dev' starts the TEST compositor (anvil); ours is in the image and started by nothing (T240, stage one). T240 set two conditions for the switch, and both are met: the outside review (T239) and a run on real hardware (the lab machine, Nvidia, 2026-12-19).

It is the piece between 'the image' and 'windows on real hardware' (the owner, 2026-12-21, to the desktop's coordinator: 'When do you expect that I'll be able to start playing with windows on actual hardware?'). The desktop's coordinator asked the base system to do it; its own pieces (launcher, background, apps) arrive on its image branch.

## Done when

- [ ] rouge-session start dev starts our compositor on the TEST/dev image; the TEST compositor stays behind an option
- [ ] The session test (G3) passes against ours in every base run, with the contract of spec 34 checked: ready, the socket, a clean stop, what a kill does
- [ ] Seen by the coordinator on the lab machine after the merge: a session of ours on the Nvidia card, with its picture

## Log

- 2026-12-21T05:25Z started
- 2026-12-21T05:27Z Memory before the local VM: vm_stat free 0.3 GB, inactive 12.9 GB (about 13 GB available), memory_pressure 78% free; one other test VM running. Starting one aarch64 VM under build/mac-vm-session.
- 2026-12-21T05:27Z Plan: ours by default in rouge-session and the leader (no choice file, or compositor=rouge: ours' drop-in; --compositor anvil: the TEST unit as it is). G3/G4/G5 move to ours; G6 becomes the anvil option's test.
- 2026-12-21T05:29Z Coordinator: the compositor's pin moves with this task, as its own commit on the same branch: to main at 54089050, where the desktop's coordinator landed maximize, fullscreen and its way out (its run 50733560061 read green). One run for both
- 2026-12-21T05:30Z Coordinator's change: the compositor's pin moves to 54089050 (fullscreen work) on the same branch, own commit. Smithay unchanged in its Cargo.lock (82b88fd); bst source fetch with the old cargo-vendor digest passed, so the digest does not move.
- 2026-12-21T05:33Z Committed locally on base/session-ours (not pushed): a51b09b8 the default switch with tests, 18c99d82 the branch in base.yml, 81905b78 the pin to 54089050. Compositor element built at the new pin in rouge-base (bst, through the lock): OK.
