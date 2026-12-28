---
id: D121
title: Signing starts with a key held as a GitHub secret; machines trust two keys so keys can be rotated
status: refined
date: 2026-12-11
decided_by: owner
supersedes: []
superseded_by: []
refined_by: [D125, D440]
specs:
  - specs/21-boot-integrity.md
---

# D121: Signing starts with a key held as a GitHub secret; machines trust two keys so keys can be rotated

The first key that signs our OS is a private key held as a GitHub secret. Machines trust two keys, so that keys can be rotated. Signing moves to a key held in a cloud key service over time.

**Status:** decided on 2026-12-11 by the owner, in place of the orchestrator's recommendation. It settles one of the choices grouped under Q104. Nothing is designed or built; no key exists yet, and everything built so far uses throwaway test keys. The same day, [D125](D125-second-key-offline.md) decided that the second key's private half is kept offline by the owner.

## Context

The integrity guarantee ([D102](D102-os-integrity-guarantee.md)) holds only while our signing key stays secret ([D103](D103-integrity-guarantee-scope.md)). Anyone with the key can sign an OS that our machines accept. Builds run on GitHub Actions. Until a real key exists, nothing can be published, our kernel and signed image cannot be bit-for-bit reproducible, and no module built later, Nvidia's included, can be signed for our kernel ([21-boot-integrity.md](../specs/21-boot-integrity.md) section 6).

The orchestrator recommended a cloud key service backed by hardware security modules (HSMs, devices that use a key without ever releasing it) from the start, reached from a separate signing job that needs the owner's approval for each release, with an offline backup key.

## Options considered

From [21-boot-integrity.md](../specs/21-boot-integrity.md) section 6.2:

1. **A secret in CI.** The private key is a file on the build machine while signing.
2. **A cloud HSM**, reached from a protected signing job. Recommended.
3. **A hardware token held by the owner**, who signs each release.

The owner chose option 1 as the start, with two trusted keys and a later move to option 2.

## Why

The owner: "Let's start with a Github private key, and have a dual key system so that we can rotate them. This way we can move to cloud key over time." No further reason was recorded.

## Costs and accepted consequences

- **A key held as a repository secret can be exposed** by a compromise of the hosting account, of a workflow, or of an action the workflow uses. With that key, an attacker could sign an OS our machines accept. A copied key stays copied.
- **The second trusted key is what makes recovery from that possible.** Its private half is generated and kept offline by the owner and never placed in GitHub ([D125](D125-second-key-offline.md), decided later the same day).
- **Not designed:** how the keys are created without passing through an agent or a log; the protected signing job; how rotation works on machines already installed. The owner will need to create the keys.
- Rollback protection is still required in the first signed release ([D103](D103-integrity-guarantee-scope.md)).

## Supersedes and superseded by

Supersedes nothing. It refines [D102](D102-os-integrity-guarantee.md) by setting how signing starts. Refined by [D125](D125-second-key-offline.md).

## Where the detail lives

- [21-boot-integrity.md](../specs/21-boot-integrity.md) section 6 (the keys, custody, rotation, and signing with reproducible builds) and section 12.
