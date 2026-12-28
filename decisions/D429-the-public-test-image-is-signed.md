---
id: D429
title: The public test image is signed with a lasting test key, and the test PC follows it like any other computer
status: decided
date: 2026-12-26
decided_by: owner
supersedes: []
superseded_by: []
refined_by: [D447]
refines: [D133, D189]
specs:
  - specs/21-boot-integrity.md
  - specs/25-hardware-lab.md
---

# D429: The public test image is signed

Every published build of the public test image (`rouge-dev`) gets our signature, and a computer that runs it takes no update without one. Two test keys exist for it: one signs, the other is a spare. The test PC follows this image too, and has no key of its own.

**Status:** decided on 2026-12-26 by the owner, answering task T1546. The keys are made. The signing and the check are not on `main` yet.

## Context

Before an update is put in place, the computer is to check that it comes from us. The check works in tests, with keys that are made for each run and thrown away. A computer that keeps updating needs a key that stays.

The coordinator had asked for two sets of keys: one for the test PC, which pulled its images under a name of its own (`rouge-lab`), and one for the public test image. The owner:

> "Why do we need different keys for the test PC, doesn't it pull from rouge-dev? Or is there a different path? And yes, we can make a set of 2 keys for rouge-dev and set them on Github."

## Why one set

There was a second path, and it was not needed. A build of `main` for PCs is published under both names, and it is the same image. The second name matters only for a build from a work branch that is tried on the test PC before it is on `main`. So the test PC follows `rouge-dev`, and `rouge-lab` stays for such trials by hand, without a signature.

## How the keys are kept

- They are test keys. No product image trusts them ([D107](D107-separate-debug-key.md)). The keys for real releases are not made by this and stay a decision of their own (Q104).
- The signing key is a secret on GitHub that only a run of `main` can use.
- The spare is not on GitHub. Kept beside the first, it would leak with it. The owner keeps it.
- Every image accepts both keys, so a change of key locks no computer out.

## Costs and consequences accepted

- Whoever can change `main` can sign a test image.
- If the signing key leaks, computers move to the spare with the next update, and a new spare is made.
- A build tried by hand on the test PC is not checked.

## Links

- [D133](D133-lab-test-keys.md): the test keys for protection at start-up, unchanged
- [D189](D189-the-dev-image-is-published-as-rouge-dev.md): the public test image
- [21](../specs/21-boot-integrity.md) section 8
- Tasks T1546, T246
