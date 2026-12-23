---
id: T595
title: Sound protection: only the service may unlock the speakers, before it is enabled on any machine
status: queued
owner: coordinator
area: os
created: 2026-12-23
updated: 2026-12-23T01:25Z
---

## Goal

Found by the outside reading of the sound protection service (T316), and confirmed by the Mac coordinator on the image and the kernel: the service keeps the speakers under a safe ceiling only while it runs and holds the controls.

As the base stands today nothing is exposed: the driver refuses the unlock to an ordinary process. But the way this service would be switched on for a machine (its next stage) opens the unlock to any unsandboxed process of the signed-in person while the service is down or restarting, and the unlocked range goes several dB above the safe ceiling.

So the service's code may land (it is enabled on no machine), and it is not switched on for any machine until only the protection service can take the unlock. This is a security boundary of the base, about damage to hardware.

## Done when

- [ ] The ways to keep everyone but the protection service out are written with their costs: the driver's newer interface (which asks the service for a broad capability), a narrow check in our kernel fork, or the lease ending with the descriptor that took it
- [ ] One is chosen, by the owner if it changes what privilege a service holds or what our kernel fork carries, and recorded as a decision
- [ ] A check refuses an image that enables the service without that boundary
- [ ] Seen on the laptop: with the service stopped or killed, a process of the signed-in person cannot raise the speakers above the ceiling

## Log

- 2026-12-23T01:25Z Coordinator: the Mac coordinator laid out the ways, and I read the driver in our kernel fork myself for the facts they rest on.
  - The newer interface of the driver asks the broad administrative capability on every write: the service would hold it for its whole life. Not taken.
  - A narrow check in our fork (about twenty lines): the unlock is refused to everyone but an administrator and one fixed user id, given as a read-only module parameter in the image and refused-by-default when unset. The service stays at zero capabilities, and both interfaces of the driver are covered.
  - A device of its own for the service: more code in the kernel and a second protocol in the service. Not taken.
  - My lean is the narrow check, with a user id and not a group. Also read: a service that is killed leaves the speakers locked at once on this driver (the unlock holds only while its owner's file is open), so the exposure is a process that takes the unlock itself, not a lease left running.
  - The decision record is written when the next stage is planned; the commit on the fork is read by me before its push and goes on the list of changes its own project should have
