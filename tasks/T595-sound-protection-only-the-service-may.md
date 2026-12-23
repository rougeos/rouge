---
id: T595
title: Sound protection: only the service may unlock the speakers, before it is enabled on any machine
status: queued
owner: coordinator
area: os
created: 2026-12-23
updated: 2026-12-23T09:29Z
---

## Goal

Found by the outside reading of the sound protection service (T316), and confirmed by the Mac coordinator on the image and the kernel: the service keeps the speakers under a safe ceiling only while it runs and holds the controls.

As the base stands today nothing is exposed: the driver refuses the unlock to an ordinary process. But the way this service would be switched on for a machine (its next stage) opens the unlock to any unsandboxed process of the signed-in person while the service is down or restarting, and the unlocked range goes several dB above the safe ceiling.

So the service's code may land (it is enabled on no machine), and it is not switched on for any machine until only the protection service can take the unlock. This is a security boundary of the base, about damage to hardware.

## Choice

Speakers on the Mac: who may unlock them above the safe level? Two ways, and the first adds a patch of ours to the kernel fork, so it is your call.

The sound protection service keeps the laptop's speakers under a safe level. To play at full range it takes an unlock from the kernel's speaker driver, and keeps it only while it runs. Whoever else can take that unlock can drive the speakers above the safe level, which can damage them.

Today nothing is exposed: the driver refuses the unlock to every ordinary process, and the service is switched on for no machine. The question is how the service itself gets in.

a) A small check of ours in the kernel fork. About 20 lines: the driver gives the unlock to an administrator and to one fixed user id, the service's, set by a file of the image. The service then runs with no special privilege at all.
- Cost: one more patch of ours to carry at each rebase of the fork. It goes on the list of changes its own project should have.

b) The driver as it is. No kernel change, but the driver then asks for the broad administrative capability on every write, so the service holds it for its whole life.
- Cost: a service that reads hardware data runs with close to root's powers, where the base's rule is that a service holds the least it needs.

Read in the driver's source and measured by the removal test on the service; not yet seen on the laptop (that is this task's last item, after either choice).

The Mac coordinator wants to put this in the same kernel revision as the rebase and one other fix, to pay one cold build. It prepares the commit meanwhile; nothing is pushed before your answer.

1. The small check in our kernel fork (Recommended)
2. The driver as it is; the service holds the broad capability

## Answer

- 2026-12-23T06:15Z option 1: The small check in our kernel fork (Recommended); And so to be clear, we start muted, and then that service is alone able to unmute?

## Done when

- [x] The ways to keep everyone but the protection service out are written with their costs: the driver's newer interface (which asks the service for a broad capability), a narrow check in our kernel fork, or the lease ending with the descriptor that took it
- [x] One is chosen, by the owner if it changes what privilege a service holds or what our kernel fork carries, and recorded as a decision
- [ ] A check refuses an image that enables the service without that boundary
- [x] Seen on the laptop: with the service stopped or killed, a process of the signed-in person cannot raise the speakers above the ceiling

## Log

- 2026-12-23T01:25Z Coordinator: the Mac coordinator laid out the ways, and I read the driver in our kernel fork myself for the facts they rest on.
  - The newer interface of the driver asks the broad administrative capability on every write: the service would hold it for its whole life. Not taken.
  - A narrow check in our fork (about twenty lines): the unlock is refused to everyone but an administrator and one fixed user id, given as a read-only module parameter in the image and refused-by-default when unset. The service stays at zero capabilities, and both interfaces of the driver are covered.
  - A device of its own for the service: more code in the kernel and a second protocol in the service. Not taken.
  - My lean is the narrow check, with a user id and not a group. Also read: a service that is killed leaves the speakers locked at once on this driver (the unlock holds only while its owner's file is open), so the exposure is a process that takes the unlock itself, not a lease left running.
  - The decision record is written when the next stage is planned; the commit on the fork is read by me before its push and goes on the list of changes its own project should have
- 2026-12-23T03:24Z Coordinator: a correction of my own. I had told the Mac coordinator that the check in our kernel fork was my firm ruling, and that I would write its decision record. This task's second item says the choice is the owner's when it changes what the kernel fork carries, and it does. The question is in the owner's inbox with both ways and my lean; the Mac coordinator is told that the commit may be written and kept local, and is not pushed before the answer
- 2026-12-23T03:25Z asked: Speakers on the Mac: who may unlock them above the safe level? Two ways, and the first adds a patch of ours to the kernel fork, so it is your call. The sound protection service keeps the laptop's speakers under a safe level. To play at full range it takes an unlock from the kernel's speaker driver, and keeps it only while it runs. Whoever else can take that unlock can drive the speakers above the safe level, which can damage them. Today nothing is exposed: the driver refuses the unlock to every ordinary process, and the service is switched on for no machine. The question is how the service itself gets in. a) A small check of ours in the kernel fork. About 20 lines: the driver gives the unlock to an administrator and to one fixed user id, the service's, set by a file of the image. The service then runs with no special privilege at all. - Cost: one more patch of ours to carry at each rebase of the fork. It goes on the list of changes its own project should have. b) The driver as it is. No kernel change, but the driver then asks for the broad administrative capability on every write, so the service holds it for its whole life. - Cost: a service that reads hardware data runs with close to root's powers, where the base's rule is that a service holds the least it needs. Read in the driver's source and measured by the removal test on the service; not yet seen on the laptop (that is this task's last item, after either choice). The Mac coordinator wants to put this in the same kernel revision as the rebase and one other fix, to pay one cold build. It prepares the commit meanwhile; nothing is pushed before your answer. (1: The small check in our kernel fork (Recommended); 2: The driver as it is; the service holds the broad capability)
- 2026-12-23T03:25Z Coordinator: a correction of my own. I had told the Mac coordinator that the check in our kernel fork was my firm ruling, and that I would write its decision record. This task's second item says the choice is the owner's when it changes what the kernel fork carries, and it does. The question is in the owner's inbox with both ways and my recommendation; the Mac coordinator is told that the commit may be written and kept local, and is not pushed before the answer
- 2026-12-23T06:15Z answered: option 1 (The small check in our kernel fork (Recommended)); And so to be clear, we start muted, and then that service is alone able to unmute?
- 2026-12-23T06:31Z Coordinator: the owner chose the first option (2026-12-23): the small check in our kernel fork. Recorded as D405.
  - Their question ('we start muted, and then that service is alone able to unmute?') is answered there from the driver's source: yes, with two precisions. Root can take the unlock too; and on two of the models the driver knows it holds a low fixed volume instead of silence.
  - The kernel commit is read whole: signed, no attribution, unpushed; the unlock's lock and every renewing write of both interfaces are behind the check; unset, it refuses everyone but an administrator. Cleared for its push.
  - Left: the image's file that sets the user id, the check that refuses a mismatch, and the laptop's test
- 2026-12-23T06:31Z checked: The ways to keep everyone but the protection service out are written with their costs: the driver's newer interface (which asks the service for a broad capability), a narrow check in our kernel fork, or the lease ending with the descriptor that took it
- 2026-12-23T06:31Z checked: One is chosen, by the owner if it changes what privilege a service holds or what our kernel fork carries, and recorded as a decision
- 2026-12-23T07:00Z Coordinator: the kernel push is cleared (42 commits up to 066e2f26b595). The two new commits are read whole. The 40 carried ones were compared with the published set: the changed lines are the same in all of them, two of them being file renames rebuilt to compare. To go to a new branch and a new tag, never forced
  - Next: the pin in the Mac variant with the module's setting and its check. The protection service stays off until both outside readings are done
- 2026-12-23T07:09Z Coordinator: the protection service's newer mode was stopped at my reading (T600): the kernel's check says who may unlock, and it cannot know whether that service protects anything. So the service is switched on only when it limits the sound itself and the soak has passed
- 2026-12-23T07:11Z Coordinator: the check that ties the kernel module's user number to the register of service users is written (service-check, 8 cases, the Mac variant's own files pass); it lands with the next merge
- 2026-12-23T09:21Z Bare-metal M1 (J313) proof passed on CI 0300da2a (run 51273535864, rouge-apple-7.4.0-rev2, control writes only with all speaker PCM substreams verified closed before and after, rouge-audio-dsp.service inactive).
  - /sys/module/snd_soc_macaudio/parameters/speaker_protection_uid=853; CONFIG_SND_SOC_APPLE_MACAUDIO=m; all 6 audit Kconfig disables verified in /proc/config.gz.
  - dev (UID 1000, CapEff=0, open /dev/snd/controlC1 fd): Speaker Volume Unlock -> EPERM, Speaker Protection Interface=1 -> EPERM, ELEM_LOCK(Speaker Protection) -> EPERM, Speaker Protection=100 -> EPERM, Left Speaker Playback Volume=201 -> EINVAL.
  - rouge-audio-dsp (UID 853, CapEff=0, zero PCM streams open): Speaker Protection Interface=1 -> 0, ELEM_LOCK -> 0, Speaker Playback Mux=Secondary -> 0, Speaker Protection=100 -> 0 (admitted readback=1), Speaker Protection=0 -> 0 (admitted readback=0), downgrade to Speaker Volume Unlock -> EPERM (CAP_SYS_ADMIN-only), ELEM_UNLOCK -> 0.
- 2026-12-23T09:22Z OS coordinator: the bare-metal proof is read and accepted: a person's program is refused every way to the unlock, the service's user is let in, with no stream open at any time. It lands with base/variant-apple at ce44a2692
- 2026-12-23T09:29Z OS coordinator: landed on main at 253cc2fef
- 2026-12-23T09:29Z checked: Seen on the laptop: with the service stopped or killed, a process of the signed-in person cannot raise the speakers above the ceiling
- 2026-12-23T09:29Z OS coordinator: seen on the laptop with the service stopped: a signed-in person's program is refused every way to the unlock.
  - Left: the check that refuses an image which enables the service without the kernel's rule. The service check ties the option's number to the service's user already; it does not yet look at whether the unit is enabled. I add it before the service is switched on for any machine (T600)
