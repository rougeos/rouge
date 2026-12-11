---
id: D27
title: The OS image is published to GHCR for now
status: decided
date: 2026-12-10
decided_by: owner
supersedes: []
superseded_by: []
refined_by: []
specs:
  - specs/06-build-pipeline.md
---

# D27: The OS image is published to GHCR for now

The OS image is published to GitHub's container registry as `ghcr.io/rougeos/rouge`. The project intends to move to its own registry later.

**Status:** decided on 2026-12-10 by the owner. When to move, and to what, is open (Q46).

## Context

Builds run on GitHub ([D7](D007-github-builds-orbstack.md)), so GHCR is the nearest registry. The name was checked on 2026-12-10: no container package of that name existed in the organization, because the organization's earlier OS project served its images from its own registry rather than GHCR. The organization's existing packages belong to the earlier projects and are left alone.

## Why

The owner noted that serving images from the project's own OCI registry "is also what we'll do down the road, but we can use Github for now."

## Costs and accepted consequences

Installed systems record the image reference they update from. Moving to another registry is therefore cheapest before there are users; after that it needs a redirect plan (Q46).

## Supersedes and superseded by

Nothing. It closed open question Q9.

## Where the detail lives

- [06-build-pipeline.md](../specs/06-build-pipeline.md) section 5: publishing in CI.
