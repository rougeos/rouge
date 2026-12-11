---
id: D18
title: The base is built from source with BuildStream on freedesktop-sdk
status: decided
date: 2026-12-10
decided_by: owner
supersedes: [D9, D11]
superseded_by: []
refined_by: []
specs:
  - specs/07-from-source-base.md
  - specs/01-base-system.md
  - specs/00-vision.md
---

# D18: The base is built from source with BuildStream on freedesktop-sdk

The OS is built from source as a BuildStream project on top of freedesktop-sdk alone, without GNOME's or Bluefin's layers, and delivered as a bootc OCI image. The desktop and everything else of ours are BuildStream elements; there is no Containerfile.

**Status:** decided on 2026-12-10 by the owner. The evaluation that preceded it recommended staying on Fedora for now; the owner chose otherwise and accepted the costs listed below. The first two weeks of work are a checkpoint with exit criteria ([D19](D019-from-source-checkpoint.md)).

## Context

Terms used here:

- **freedesktop-sdk:** a community project that builds a complete Linux userland from source. It is the base of the Flatpak runtimes on Flathub, and also ships a kernel, firmware, systemd and example bootable images.
- **BuildStream:** the build tool freedesktop-sdk uses. Each component is an *element*, a small YAML file with pinned sources, built in a sandbox with no network. Results are cached under a key computed from the element, its sources and all its dependencies, so a public cache can serve anything whose whole dependency chain matches upstream.
- **bootc and OCI image:** see [D9](D009-fedora-bootc-base.md). Delivery stays the same as on Fedora: machines update from an image in a container registry.
- **Bluefin's Dakota:** a desktop OS built this way on GNOME OS's BuildStream project, which reached beta in December 2026.

The base had just been set to Fedora ([D9](D009-fedora-bootc-base.md)). The owner then asked why Universal Blue's Bluefin had moved to a GNOME OS base. Bluefin's stated reasons were independence from any distribution, a system built from source and verifiable end to end, fixing problems upstream, and a sealed boot chain ([01-base-system.md](../specs/01-base-system.md) section 8). The owner asked what building from source would give this project and said: "I think I like the from source approach."

An evaluation followed, including a build spike on aarch64 ([07-from-source-base.md](../specs/07-from-source-base.md)). It found that aarch64 is not the obstacle it seemed (upstream builds and caches it), and that freedesktop-sdk alone has every piece of plumbing the desktop needs except bootc and an installer. It also found the costs listed below, and recommended staying on Fedora for now.

The orchestrator then explained BuildStream against a Containerfile. The owner asked: "Do we need the containerfile in that case? We could have the desktop be a buildstream unit no?", then: "Yes ok. Let's go for that then."

## Options considered

From [07-from-source-base.md](../specs/07-from-source-base.md) section 1:

1. **A Dakota-style switch:** build on GNOME's BuildStream project, or on Dakota itself. Rejected by the evaluation: 357 GNOME elements we do not want, Dakota's patches to freedesktop-sdk, and Bluefin's release cadence.
2. **Stay on Fedora bootc and adopt from-source practices** for everything of ours. The evaluation's recommendation.
3. **A hybrid:** a base image built with BuildStream from freedesktop-sdk alone, with our product layered on top by a Containerfile. The evaluation's "defined route to switch".
4. **The hybrid without the Containerfile:** freedesktop-sdk alone, with the desktop and everything else of ours as BuildStream elements. Chosen.

The evaluation named what would flip it to the hybrid now: bit-for-bit from source as a v1 requirement, a one-time key enrollment for every user being acceptable, and willingness to run a build cache and own the kernel. The owner accepted the last two without making bit-for-bit from source a requirement ([D10](D010-reproducibility-definition.md) still holds).

## Why

The owner preferred the from-source approach. It is a bet, made knowing the evaluation advised against making it yet. What the owner was told the route gives ([07-from-source-base.md](../specs/07-from-source-base.md) section 3):

- Every input pinned by construction, and an upstream that checks bit-for-bit rebuilds weekly on both our architectures.
- A platform that *is* the Flatpak runtime our apps run on, so the host and the apps share the same libraries.
- Full control of every build flag, no SELinux, and no Fedora trademark obligations.
- One major freedesktop-sdk release a year, supported for two years, instead of a Fedora rebase every six months.

On the Containerfile: once the base is built with BuildStream, the owner questioned the need for a second build system and proposed making the desktop a BuildStream element. With that, one tool builds the whole image.

## Costs and accepted consequences

The owner accepted these explicitly:

- **Every user enrolls a Secure Boot key at install.** We sign our own kernel, so stock PCs will not trust it until the user enrolls our key, either through Fedora's Microsoft-signed shim (as Dakota does) or through the firmware's setup mode (as GNOME OS does). On Fedora only Nvidia users would have had to. How enrollment works, and whether relying on Fedora's shim is acceptable, is open (Q33).
- **We own the kernel:** building, signing and boot-testing it on two architectures for every point release, roughly weekly, and tracking kernel security fixes (Q42).
- **We write the installer** (Q41). Dakota's is about 3,300 lines.
- **We need a build cache.** No hosted runner can build the graph cold. To start, public caches are used ([D20](D020-public-build-caches.md)); our own is deferred (Q40).

Also stated in the evaluation:

- There is no upstream security team or advisory process; CVE triage is ours.
- No project built this way had reached a full release. Dakota reached beta after about a year of work by two core maintainers, and its aarch64 image never passed a boot test.
- The project may spend months on base work instead of the desktop, as Dakota did. The checkpoint in [D19](D019-from-source-checkpoint.md) exists for this.

Consequences that became working rules:

- The image contains only what freedesktop-sdk provides plus our own elements. There is no package manager in it: a library the desktop needs must exist in freedesktop-sdk or be added as an element.
- freedesktop-sdk elements are not patched. A patch changes the cache key of that element and of everything that depends on it, losing the public cache for that whole subtree. Fixes go upstream, or into an element of our own.
- The founding brief's "Dockerfile-style configuration" is now read as declarative, pinned build definitions in the repository, built in the cloud, producing an OCI image ([00-vision.md](../specs/00-vision.md)).

## Supersedes and superseded by

Supersedes [D9](D009-fedora-bootc-base.md) (Fedora image mode) and [D11](D011-built-upon-fedora.md) (accepting Fedora's terms). [D10](D010-reproducibility-definition.md) (pinned inputs, bit-for-bit as a measured goal) and [D13](D013-nvidia-day-one.md) (Nvidia on day one) still hold. It closed open questions Q34, Q35 and Q38. The Fedora image slice is kept as the comparison baseline and fallback ([D19](D019-from-source-checkpoint.md)).

## Where the detail lives

- [07-from-source-base.md](../specs/07-from-source-base.md): the evaluation, the spike log, the ownership costs, the risks, the two-week plan (section 8) and the check of the desktop's dependencies against freedesktop-sdk (section 11).
- [01-base-system.md](../specs/01-base-system.md) section 8: why Bluefin moved.
- [00-vision.md](../specs/00-vision.md): how pillar 2 is now read.
