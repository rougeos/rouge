---
id: T2294
title: Development image: two offline root keys issue the key in GitHub, all made afresh
status: in-progress
owner: dev-keys
area: os
created: 2026-12-28
updated: 2026-12-28T04:39Z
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

- [ ] A page says how each of the two signatures is issued by an offline root, how a signing key is replaced and an old one refused, and what the test PC needs to move; read by the coordinator
- [ ] One script makes the two roots and the first signing key, puts the latter into GitHub's secrets without writing it anywhere, and is tried from end to end with throwaway keys
- [ ] A branch's rehearsal seals, signs and reads back an image with keys of the new layout, and an image signed by a key that no root issued is refused
- [ ] The owner has run the script, the first image signed by the new key is published and runs on the test PC, and the old keys are gone from GitHub and from disk

## Log

- 2026-12-28T04:38Z Placed after the seventeenth joint branch, with the image names (T2074) if they are answered by then: both change the same files. Stage 1 is a page and a script, with throwaway keys only.
- 2026-12-28T04:39Z started
- 2026-12-28T04:39Z Stage 1 started: reading what is bound to today's keys and what the pinned signing tools support; worktree base/dev-keys from main.
