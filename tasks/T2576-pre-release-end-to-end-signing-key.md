---
id: T2576
title: Pre-release: end-to-end signing key rotation test
status: queued
owner: os coordinator
area: os
created: 2026-12-29
updated: 2026-12-29T10:00Z
parent: T2294
---

## Goal

The owner (2026-12-29): "Add to pre-release tasks: do a key rotation test."

Before the first public release, run a real end-to-end signing key rotation drill (generation 1 -> generation 2) using the live development image keys from T2294 (`os/tools/dev-keys next`) on the test PC.

Verify every part of the rotation flow on real hardware, not just throwaway rehearsals:

- Issue generation-2 signing keys (`DEV_DB_KEY`, `DEV_SIGN_KEY`) and the gen-1 boot withdrawal (`dbx`) from one of the offline roots.
- Publish a gen-2 signed image from `main` and confirm the test PC updates smoothly and boots under Secure Boot with accounts and data intact.
- Confirm that updates or boot images signed by the retired gen-1 key are refused once gen-2 is active.
- Record any friction or gaps in the runbook before generating production release keys (D440).

## Done when

- [ ] Rehearse a full signing key rotation (gen 1 -> gen 2) with os/tools/dev-keys next on the development keys, updating DEV_DB_KEY, DEV_SIGN_KEY, certificates, policy generation, and dbx withdrawal notice
- [ ] the test PC updates cleanly from a gen-1 image to a gen-2 signed image and boots normally under Secure Boot with no account or data loss
- [ ] Verified that an image or boot binary signed with the revoked gen-1 key is refused after the gen-2 rotation
- [ ] Rotation runbook and recovery path documented for the production keys (D440) before first release

## Log

- 2026-12-29T09:48Z Placed in the plan (specs/os-plan.md, Before the first release). What it needs, in order:
  - (1) T2294: the test PC follows the first generation of the new keys.
  - (2) The owner puts the private file back from the password manager for a moment and starts one command, os/tools/dev-keys next, then deletes the file again. No agent reads it.
  - (3) The new public files land on main; the next full green run signs with the second generation; the test PC updates.
  - (4) A version signed by the first generation is offered to it and must be refused. A start file signed by the old key too, tried on a virtual machine first.
  - The command's part is rehearsed with throwaway keys at each run of --rehearse, also from the one plain file.
- 2026-12-29T10:00Z Found while preparing: the test PC runs with Secure Boot off, and its start-up list holds the maker's keys only.
  - Any change to that list has to be accepted at the machine: its firmware shows a code that somebody types within a countdown (specs/25-hardware-lab.md, section 5).
  - So the drill has two halves:
  - (1) What an update must be signed by: on the test PC, nothing is missing for it.
  - (2) What the computer starts: on a virtual machine that enforces Secure Boot, in every full run already for one generation; the second generation and the withdrawal are to be added there. On the test PC only with somebody beside it.
- 2026-12-29T10:00Z The two halves are approved by the lead coordinator (their decision, 2026-12-29). Switching Secure Boot on at the test PC waits until somebody is beside it, about 10 minutes, once.
