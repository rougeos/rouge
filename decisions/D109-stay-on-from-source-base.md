---
id: D109
title: The from-source base stays, with some exit criteria not yet met
status: decided
date: 2026-12-11
decided_by: owner on the orchestrator's proposal
supersedes: []
superseded_by: []
refined_by: []
specs:
  - specs/07-from-source-base.md
  - specs/08-base-build.md
---

# D109: The from-source base stays, with some exit criteria not yet met

At the two-week checkpoint set by [D19](D019-from-source-checkpoint.md), the project stays on the from-source base built with BuildStream on freedesktop-sdk, and does not fall back to the Fedora image. Several exit criteria are not met; the owner chose to continue with them unmet.

**Status:** decided on 2026-12-11 by the owner, on the orchestrator's recommendation. It confirms [D18](D018-from-source-base.md) at the checkpoint of [D19](D019-from-source-checkpoint.md).

## Context

[D18](D018-from-source-base.md) switched the base from Fedora's bootc image to one built from source. [D19](D019-from-source-checkpoint.md) tested that bet against a two-week plan with four exit criteria, keeping the Fedora image under `reference/` as a comparison baseline and fallback. After week two the results were ([07-from-source-base.md](../specs/07-from-source-base.md) section 8; [08-base-build.md](../specs/08-base-build.md); every result from GitHub Actions, with throwaway test keys):

| Exit criterion | Result |
| --- | --- |
| Both architectures boot from GHCR images built entirely in GitHub Actions | **Not met.** The images are built entirely in GitHub Actions, but nothing is published to a registry; images move between jobs as workflow artifacts. The signed image boots on x86_64. aarch64 is built but not booted in signed form. |
| The Secure Boot chain works with one enrollment step | **Met on x86_64, in a VM, with test keys.** Not tested on a real machine or on aarch64. |
| Our layer rebuilds bit-for-bit | **Met only for the unsigned image with freedesktop-sdk's kernel.** Our own kernel and the signed image are not reproducible, because a key is generated in each build; this waits on where signing keys are held (Q104). |
| A kernel bump goes from tag to signed image in under a day | **Not measured.** Our kernel alone builds in 51 minutes on x86_64 and 43 on aarch64. |

Also unresolved: the kernel logs file-verification errors on correct data, cause unknown (Q109). The written comparison against the Fedora image, planned for week two, was not done.

The question put to the owner was: "Stay on the from-source path (D19). Recommended: yes."

## Options considered

1. **Stay on the from-source base** and keep working on the unmet criteria. Recommended.
2. **Fall back to the Fedora bootc image**, kept under `reference/` for this purpose.

## Why

The owner: "Yes." No reason was recorded beyond accepting the recommendation.

The orchestrator's view was that none of the unmet criteria points to a dead end: publishing is a step not yet taken, reproducibility of the signed parts waits on a key-custody choice, aarch64 comes second by [D104](D104-x86-first-aarch64-on-mac.md), and the kernel bump has not been timed. This is a judgement, not a measurement.

## Costs and accepted consequences

- The criteria D19 set are not all met. The project continues on the bet of D18 without the full evidence D19 asked for.
- The remaining work stays open: publishing to GHCR, booting signed images on aarch64, reproducible signed images (needs Q104), a timed kernel bump, and the verification errors (Q109).
- The main risk named for D18 remains: base work can take months and delay the desktop ([07-from-source-base.md](../specs/07-from-source-base.md) section 7).
- The Fedora image stays under `reference/` as a comparison baseline. The written comparison with it was not done.

## Supersedes and superseded by

Supersedes nothing. It confirms [D18](D018-from-source-base.md) and closes the checkpoint of [D19](D019-from-source-checkpoint.md).

## Where the detail lives

- [07-from-source-base.md](../specs/07-from-source-base.md) section 8: the plan, the exit criteria and the results after week two.
- [08-base-build.md](../specs/08-base-build.md): the image as built, and every measurement.
