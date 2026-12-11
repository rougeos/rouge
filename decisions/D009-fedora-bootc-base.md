---
id: D9
title: The base is Fedora image mode (bootc)
status: superseded
date: 2026-12-10
decided_by: owner
supersedes: []
superseded_by: [D18]
refined_by: []
specs:
  - specs/01-base-system.md
  - specs/06-build-pipeline.md
  - reference/fedora-bootc/README.md
  - specs/07-from-source-base.md
---

# D9: The base is Fedora image mode (bootc)

The OS image would be composed by us from Fedora's packages and delivered with bootc, Fedora's "image mode". Fedora would supply the packages, the kernel, the Secure Boot chain and the security fixes.

**Status:** superseded on 2026-12-10 by [D18](D018-from-source-base.md), the same day, before any product was built on it. Decided by the owner, on the recommendation of the base analysis.

## Context

The founding brief asks for an immutable base with atomic updates, "similar to Fedora Silverblue", chosen after a comparative analysis in which "a from-scratch distro is an option". It also asks for 100% reproducible builds made in the cloud from "Dockerfile-style configuration", producing an OCI image.

Terms used here:

- **Immutable base:** the OS is a read-only image, replaced as a whole by updates, with the previous version kept for rollback.
- **bootc** ("bootable containers"): a tool that installs and updates a machine from an OCI container image. The image you build with a Containerfile (a Dockerfile) is the OS.
- **Secure Boot chain:** PCs trust only boot software signed by Microsoft. Fedora ships a small Microsoft-signed loader (shim) that in turn trusts Fedora's kernel, so Fedora boots on stock PCs with no action from the user.

The analysis weighed every serious candidate against ten criteria: atomic updates, reproducibility, a Containerfile-to-OCI build on GitHub Actions, both architectures ([D1](D001-both-architectures.md)), real-hardware readiness ([D2](D002-product-for-others.md)), security update latency, maintenance burden for one owner working with agents, fit with the state model, desktop stack availability, and governance.

## Options considered

From [01-base-system.md](../specs/01-base-system.md) section 3:

- **Fedora image mode (bootc)**, building on Fedora's published base image or on a root filesystem composed from Fedora packages. Recommended.
- **A systemd image-based OS built with mkosi on Debian packages** (the model of GNOME OS, KDE Linux and ParticleOS). Runner-up: the best tooling for bit-for-bit identical images, but users must enroll our own Secure Boot key, Nvidia is harder, the update tool's interface was still moving, and there is no Containerfile.
- **openSUSE Aeon / MicroOS:** images are assembled on each device, not built once and shipped.
- **Debian, Ubuntu or Arch with bootc:** community-experimental; Arch has no official aarch64.
- **NixOS and Guix:** the strongest pinning by construction, but they fight the Containerfile requirement, need user key enrollment, and NixOS's governance was in turmoil.
- **Vanilla OS:** useful prior art, too small a project to depend on.
- **freedesktop-sdk with BuildStream** (the GNOME OS model): from source, but we would own the kernel, Secure Boot and much more.
- **StageX, Wolfi, Yocto, Buildroot, musl-based distributions:** no desktop stack, container-only, embedded-oriented, or incompatible with Nvidia's driver.

## Why

After the comparative analysis, the owner answered: "Yes for Fedora as base, with bit for bit as goal." The owner accepted the analysis's recommendation; its reasons were:

1. **It fit the brief literally.** bootc is the only mature option whose build input is a Containerfile and whose update artifact is an OCI image in a registry, with official multi-arch base images rebuilt daily.
2. **It solved the hard hardware problems.** A Microsoft-signed boot chain with no user action, a current kernel and graphics stack, a proven Nvidia path, and existing installers.
3. **Its direction matched the project's.** bootc's newer storage backend and "sealed" images with a signed, verified root were arriving upstream.

The definition of "reproducible" chosen with it is [D10](D010-reproducibility-definition.md); accepting Fedora's terms is [D11](D011-built-upon-fedora.md).

## Costs and accepted consequences

As stated in the analysis:

- Bit-for-bit identical Fedora bootc images had not been demonstrated by anyone; Fedora has no official snapshot repository, so pinning needs lockfiles and a mirror of every package we ship.
- A rebase onto each new Fedora release, every six months.
- Dependence on Red Hat's continued investment, and Fedora's trademark rules for derivatives.
- SELinux labelling friction for a state model that keeps everything in users' folders.

## Supersedes and superseded by

Superseded the same day by [D18](D018-from-source-base.md). After this decision, the owner asked why Universal Blue's Bluefin had moved to a GNOME OS base, then what building from source would give this project, and said: "I think I like the from source approach." An evaluation followed ([07-from-source-base.md](../specs/07-from-source-base.md)) and the owner switched to a from-source base.

What was built under this decision: a first image slice on Fedora bootc, built for aarch64. Two clean builds produced identical files in all 69 layers and differed in one string of image metadata ([06-build-pipeline.md](../specs/06-build-pipeline.md) section 4). It is kept, not deleted, as the comparison baseline and the fallback until the from-source build meets its exit criteria ([D19](D019-from-source-checkpoint.md)).

## Where the detail lives

- [01-base-system.md](../specs/01-base-system.md): the full comparative analysis, kept as the record of alternatives, with an addendum on Bluefin's move (section 8).
- [06-build-pipeline.md](../specs/06-build-pipeline.md) and [reference/fedora-bootc/README.md](../reference/fedora-bootc/README.md): the Fedora image slice and its measurements.
