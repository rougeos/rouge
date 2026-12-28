---
id: D125
title: The second trusted signing key is generated and kept offline by the owner
status: decided
date: 2026-12-11
decided_by: owner on the orchestrator's proposal
supersedes: []
superseded_by: []
refined_by: [D440]
specs:
  - specs/21-boot-integrity.md
---

# D125: The second trusted signing key is generated and kept offline by the owner

Of the two signing keys our machines trust ([D121](D121-signing-keys.md)), the second one's private half is generated and kept offline by the owner and is never placed in GitHub. If the key held in GitHub leaks, signing rotates to this one.

**Status:** decided on 2026-12-11 by the owner, on the orchestrator's recommendation. How the key is created and stored is not designed (Q104). No key exists yet.

## Context

[D121](D121-signing-keys.md) starts signing with a private key held as a GitHub secret, and has machines trust two keys so that keys can be rotated. A key held as a repository secret can be exposed by a compromise of the hosting account, of a workflow, or of an action the workflow uses; with it, an attacker could sign an OS our machines accept. Rotating away from a leaked key only helps if the other key did not leak with it.

## Options considered

1. **Keep the second key's private half offline, with the owner, never in GitHub.** Recommended.
2. Keep both keys where builds can reach them. A single compromise could then expose both, and there would be nothing safe to rotate to.

## Why

The owner: "Yes." No reason was recorded beyond accepting the recommendation.

The orchestrator's reason: a leak of the key held in GitHub can be answered by rotating to a key that was never there.

## Costs and accepted consequences

- The owner holds a key that must not be lost and must not leak. How it is generated, stored and backed up is not designed.
- Using it, to rotate, needs the owner.
- How rotation reaches machines already installed is not designed (Q104).

## Supersedes and superseded by

Supersedes nothing. It refines [D121](D121-signing-keys.md).

## Where the detail lives

- [21-boot-integrity.md](../specs/21-boot-integrity.md) section 6 (keys, custody, rotation) and section 12, question 6.
