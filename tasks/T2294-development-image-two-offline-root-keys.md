---
id: T2294
title: Development image: two offline root keys issue the key in GitHub, all made afresh
status: in-progress
owner: dev-keys
area: os
created: 2026-12-28
updated: 2026-12-28T14:22Z
blocked: The script and the move are written, read and accepted. They wait for two runs of the image names (T2074), whose ARM parts are still being built; then the script goes to main with the seventeenth, and the owner gets the one step that is theirs.
parent: T1546
---

## Goal

The development image (`rouge-dev`) is signed the way people's images will be (D440): two offline root keys that exist nowhere but with the owner, and one signing key in GitHub that a root has issued.

The lead coordinator passed on the owner's yes on 2026-12-28: the same model as for production, with roots of the development image's own (D107), and the first key made afresh. No image has to accept both the old and the new keys, because the test PC is the only computer that runs this image.

Two things change:

- What the firmware trusts: the test keys that seal the image and sign its start file.
- What an update must be signed by (D429): today two keys listed in the image. D440 left open whether an offline key can issue this one too.

The owner runs one script once, in a terminal without an agent. Agents write it and try it with throwaway keys, and never see a private half.

## Done when

- [x] A page says how each of the two signatures is issued by an offline root, how a signing key is replaced and an old one refused, and what the test PC needs to move; read by the coordinator
- [ ] One script makes the two roots and the first signing key, puts the latter into GitHub's secrets without writing it anywhere, and is tried from end to end with throwaway keys
- [ ] A branch's rehearsal seals, signs and reads back an image with keys of the new layout, and an image signed by a key that no root issued is refused
- [ ] The owner has run the script, the first image signed by the new key is published and runs on the test PC, and the old keys are gone from GitHub and from disk

## Log

- 2026-12-28T04:38Z Placed after the seventeenth joint branch, with the image names (T2074) if they are answered by then: both change the same files. Stage 1 is a page and a script, with throwaway keys only.
- 2026-12-28T04:39Z started
- 2026-12-28T04:39Z Stage 1 started: reading what is bound to today's keys and what the pinned signing tools support; worktree base/dev-keys from main.
- 2026-12-28T04:48Z The page is with the coordinator (build/t2294/page.md). Nothing on the test PC is bound to today's signing keys, so no account or data is lost. The pinned skopeo can check a signature by a certificate from our own root; tried with throwaway keys. Signing needs cosign.
- 2026-12-28T04:50Z The page is read and accepted by the coordinator: an offline root can issue the image's signature as well as the one for start-up, with the programs our image has. Nothing on the test PC is bound to the old keys but the policy of the version it runs.
- 2026-12-28T04:50Z checked: A page says how each of the two signatures is issued by an offline root, how a signing key is replaced and an old one refused, and what the test PC needs to move; read by the coordinator
- 2026-12-28T04:50Z started
- 2026-12-28T05:04Z base/dev-keys pushed (no run): the owner's script and its one-screen page, signing without cosign, and the workflow, policy and test changes. The certificates on the branch are stand-ins until the owner runs the script.
- 2026-12-28T05:36Z Both faults of the script repaired, with a rehearsal for each (a refused first and second secret; a second run over a finished set).
  - Read by two outside harnesses; what was repaired is in the branch, the rest is with the coordinator.
  - Split: base/dev-keys-script (the script and its page, pushed) and base/dev-keys (the move, on top of it).
- 2026-12-28T06:32Z The script for the owner is read whole, and its rehearsal ran through on the Mac with throwaway keys.
  - Images get roots of their own, which the computer's start-up never trusts: a key that signs images cannot start a computer.
  - It lands with the seventeenth joint branch. Until then the owner has nothing to do.
- 2026-12-28T08:12Z blocked: The script and the move are written, read and accepted. They wait for two runs of the image names (T2074), whose ARM parts are still being built; then the script goes to main with the seventeenth, and the owner gets the one step that is theirs.
- 2026-12-28T09:37Z The rehearsal of the move found a fault in reading the signed images back: it started the ARM image's own program on an x86_64 machine. It is repaired on the branch, not yet pushed.
  - Asked for with it: the reading back runs in a job of its own, which never had the signing key.
  - The image names (T2074) and the seventeenth are not affected.
- 2026-12-28T09:58Z The read-back of a signed image has a job of its own, dev read-back, with no environment and no right to write; the tags wait for it. Committed on base/dev-keys, not pushed. The source checks pass (37 of 37); no run has had it yet.
- 2026-12-28T11:40Z The image's roots and the image signing key are RSA-4096 now, the keys that a firmware reads stay at 2048; the rehearsal checks every length.
- 2026-12-28T11:41Z checked: A page says how each of the two signatures is issued by an offline root, how a signing key is replaced and an old one refused, and what the test PC needs to move; read by the coordinator
- 2026-12-28T11:42Z The keys no firmware reads are RSA-4096 in the script (the image's roots and leaf), on base/dev-keys-script at 055f338e6; the rehearsal checks each length. The sign, accept and refuse check is waiting for the build lock.
- 2026-12-28T11:49Z The check that an image signed with the longer keys is accepted, and one with another key refused, has not run yet: its first start was from the wrong branch. The seventeenth joint branch holds the change and does not land before that check has passed.
- 2026-12-28T12:09Z With RSA-4096 for every key no firmware reads, the rehearsal's full check passed: images signed, taken and refused as expected for both generations, and the withdrawal notice accepted. The script needs no further change.
- 2026-12-28T12:10Z The check of the longer keys passed, on throwaway keys of the new lengths: an image signed with the right key is taken and any other is refused, before and after a change of keys, and the start-up keys are never good for an image. Nothing in the script had to change. It lands with the seventeenth image.
- 2026-12-28T13:01Z The owner's instruction is read as a newcomer would; clearer words are proposed to the coordinator.
- 2026-12-28T13:48Z The owner's instruction is rewritten for someone new to a terminal. The script's false 'nothing was written' is repaired (3e58dac72, not pushed); its rehearsal passed, also merged with the seventeenth.
- 2026-12-28T14:05Z main with the seventeenth is merged into base/dev-keys (af514f58b, not pushed); rehearsal and source checks pass on the result.
- 2026-12-28T14:13Z After the owner has run the script, in this order:
  - The three secrets are there.
  - The certificates take the place of the stand-ins.
  - A rehearsal.
  - The landing.
- 2026-12-28T14:13Z On the branch, not pushed: a run on main says in its first minute when a secret that signs is missing. The script refuses the command line pasted as a passphrase.
- 2026-12-28T14:20Z A second reading's points are in the owner's instruction. For the next landing: a run of the script that stops waits for Return before it leaves.
- 2026-12-28T14:22Z The owner's instruction is final after a third reading; passphrases are typed, never pasted. It goes to the owner after the landing.
