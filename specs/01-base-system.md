# 01 — Base system

**Status: Decided on 2026-12-10.** The owner chose the recommendation: Fedora image mode (bootc), with all inputs pinned now and bit-for-bit images as a measured goal (decisions D9 to D11 and D13 in [open-questions.md](open-questions.md)). The analysis below is kept as written; where it says "recommend" or lists owner questions, read it as the record of why. Section 8 was added by the orchestrator after the decision. **Under review:** later the same day the owner said they think they prefer the from-source approach described in section 8. The decision stands until that is settled; see Q38 in [open-questions.md](open-questions.md) and `07-from-source-base.md`. Research date: 2026-12-10. Every claim about the current state of a project is sourced inline; claims I could not verify are marked **(unverified)**.

## 1. Summary

**Recommendation: Fedora image mode (bootc).** Build the OS as a Containerfile on top of Fedora's `fedora-bootc` base image, or on a root filesystem we compose ourselves from Fedora RPMs. Build it natively for x86_64 and aarch64 on GitHub Actions, push it to GHCR as a multi-arch OCI image, and let machines update from the registry with atomic, rollback-capable deployments. We own the image composition and borrow Fedora's packages, kernel, Secure Boot chain and security team. In practice this is the middle path between "use a distro" and "be a distro".

**Runner-up: a systemd image-based OS built with mkosi on Debian packages.** This is the ParticleOS / GNOME OS / KDE Linux model: A/B partitions, UKIs, dm-verity, updates via systemd-sysupdate. It is the best-tooled route to bit-for-bit identical images today, because Debian gates reproducibility and has a complete snapshot archive. Its costs are a weaker answer on Secure Boot for third-party hardware, a harder Nvidia story, an update tool whose API is still moving, and no Containerfile.

**What drives the recommendation:**

1. **It fits the brief.** bootc is the only mature candidate whose build input is literally a Containerfile and whose update artifact is literally an OCI image in a registry. Fedora publishes multi-arch `fedora-bootc` base images and rebuilds them daily. On 2026-12-10 the tags for Fedora 44, 45 and 46/rawhide were all refreshed that day, for x86_64, aarch64, ppc64le and s390x ([quay.io/fedora/fedora-bootc tags](https://quay.io/repository/fedora/fedora-bootc?tab=tags)). Universal Blue (Bluefin, Aurora, Bazzite) shows that small teams can run derived desktop images from GitHub Actions for years.
2. **It solves the hard hardware problems we would otherwise own.** We get a Microsoft-signed shim leading to a Fedora-signed kernel, so Secure Boot works on stock PCs without our own shim review. We get a current kernel, Mesa and firmware. There is a working (if MOK-based) Nvidia path proven by Universal Blue ([ublue-os/akmods](https://github.com/ublue-os/akmods)). Installers exist: Anaconda's `bootc` kickstart command ([Fedora Magazine](https://fedoramagazine.org/introducing-the-new-bootc-kickstart-command-in-anaconda/)) and bootc-image-builder ISOs. The project behind it is healthy. bootc 1.17.6 shipped on 2026-12-08 ([releases](https://github.com/bootc-dev/bootc/releases)), and bootc and composefs are CNCF Sandbox projects ([CNCF](https://www.cncf.io/projects/bootc/)).
3. **The forward path matches our goals.** bootc's composefs backend is now called "stable" for core operations ([bootc-composefs(7), v1.17.1](https://www.mankier.com/7/bootc-composefs)). "Sealed" Fedora desktop images, with a UKI-carried composefs digest signed for Secure Boot, were published for testing with Fedora 44 on x86_64 and aarch64 ([announcement](https://planet.kde.org/siosms-blog-2026-04-27-sealed-fedora-atomic-desktop-bootable-container-images/)). Bluefin has announced it is moving to them ([Bluefin, spring 2026](https://docs.projectbluefin.io/blog/bluefin-spring-2026/)).

**What would flip the choice:**

- **If "reproducible" means bit-for-bit identical images, required from day one:** choose the runner-up, mkosi on Debian. Nobody has publicly demonstrated a bit-for-bit reproducible Fedora bootc desktop image. Red Hat's own tracker records rebuilds of the RHEL bootc base that differ ([RHEL-126444](https://issues.redhat.com/browse/RHEL-126444), seen through search results; I could not open the tracker directly). Debian-based images are demonstrably reproducible ([Debian live images](https://wiki.debian.org/ReproducibleInstalls/LiveImages), [Vanilla OS 3](https://linuxiac.com/vanilla-os-3-reunion-released-with-gnome-50-and-arm64-support/)).
- **If bit-for-bit means "from source, all the way down":** only Nix (or a StageX-style full-source bootstrap) is in that league. Nix comes at the cost of the Containerfile requirement; StageX comes at the cost of owning a whole distribution.
- **If "hermetic, all inputs pinned" is enough, with bit-for-bit as a stretch goal we work toward:** Fedora bootc stands. This is what I recommend.
- **Other things that would flip it:** the owner rejecting a Red Hat-governed upstream or Fedora's trademark rules; deciding Nvidia does not matter and verified boot with our own keys does; or relaxing "Dockerfile-style" in favour of Nix.

## 2. Evaluation criteria

| # | Criterion | Why it matters here |
|---|---|---|
| C1 | **Atomic updates and rollback** of an immutable base | Pillar 1. Non-negotiable. |
| C2 | **Reproducibility**, under both definitions: bit-for-bit (D-BIT) and hermetic/pinned (D-PIN) | Pillar 2, and owner question Q1. Section 4 covers it. |
| C3 | **Dockerfile-style config, built in GitHub Actions, OCI output to GHCR** | Pillar 2 and decision D7. It also decides how much bespoke build infrastructure we write and maintain. |
| C4 | **x86_64 and aarch64** as equals | Decision D1. Some bases treat aarch64 as a second-class or unofficial port. |
| C5 | **Real-hardware readiness**: kernel and firmware breadth, Mesa, Nvidia, Secure Boot on stock PCs, an installer | Decision D2: other people install this. A stock PC trusts only Microsoft's UEFI CA, so either someone's shim gets reviewed and signed, or every user enrolls keys by hand. |
| C6 | **Security update latency** and who does the work | A small team cannot run a security team. We need to inherit one. |
| C7 | **Maintenance burden** for one owner plus AI agents | The first-class constraint. Anything we "own" we must patch, rebuild, and track for CVEs forever. |
| C8 | **State model fit**: how /etc and /var work, and how far they bend toward "all mutable state under ~" | Pillar 5. It pushes against how every distro handles /etc and /var. |
| C9 | **Desktop stack availability** without a stock desktop: Mesa, PipeWire, NetworkManager, podman, Flatpak, Wayland libraries | Pillars 3, 4 and 6. |
| C10 | **Trademark, redistribution, governance and continuity** | We ship under our own name, probably as open source. |

## 3. Candidates

### 3.1 Glossary (first use)

- **ostree**: a "git for operating system binaries". It stores file trees content-addressed on disk and checks out a complete, read-only `/usr` per deployment. Switching deployments at boot gives atomic upgrades and rollback. Fedora Silverblue and CoreOS use it.
- **composefs**: a Linux mechanism that mounts a read-only filesystem image (EROFS metadata plus a content-addressed object store) with optional **fs-verity**. fs-verity is kernel-enforced per-file hashing, so a single root hash can authenticate every file read. It is the successor to ostree's checkout model.
- **bootc**: "bootable containers". A tool that installs and updates a machine from an OCI container image. The image you `podman build` is the OS. bootc stores it via ostree today, or via composefs-rs with its newer backend.
- **UKI (Unified Kernel Image)**: one EFI binary containing kernel, initrd and kernel command line. It is signed as a unit for Secure Boot, so the command line (and any root hash in it) is authenticated.
- **dm-verity**: a kernel device-mapper target that verifies a whole block device against a Merkle-tree root hash. If the root hash sits in a signed UKI, the entire root partition is authenticated.
- **systemd-repart / systemd-sysupdate**: systemd tools that create partitions declaratively (repart) and download and install new partition images and UKIs into A/B slots (sysupdate).
- **mkosi**: systemd's image builder. It installs distro packages into a tree and emits disk images, UKIs, sysexts or OCI directories.
- **MOK**: Machine Owner Key, a key a user enrolls through shim's boot-time prompt so the kernel trusts modules or binaries the user (or a downstream distro) signed.
- **Hermetic build**: a build whose every input is pinned by hash and which cannot reach the network.

### 3.2 Comparison table

Legend: ✅ good fit, 🟡 workable with effort or caveats, ❌ poor fit or absent. D-BIT is bit-for-bit images; D-PIN is hermetic pinned inputs.

| Candidate | C1 atomic | C2 D-PIN | C2 D-BIT (image level) | C3 Containerfile→OCI | C4 aarch64 | C5 SB on stock PCs | C5 Nvidia | C6 security | C7 burden | C8 state fit | C10 governance |
|---|---|---|---|---|---|---|---|---|---|---|---|
| **Fedora bootc** | ✅ | 🟡 no official snapshot repo; lockfiles + own mirror | 🟡 not demonstrated; known diffs | ✅ native | ✅ official | ✅ Fedora shim chain (MOK for kmods, sealed) | 🟡 akmods + MOK (proven) | ✅ Fedora | ✅ low | 🟡 `etc.transient`, persistent /var | ✅ Red Hat + CNCF; trademark rules |
| **mkosi + systemd image-based (Debian pkgs)** | ✅ A/B | ✅ `Snapshot=` + snapshot.debian.org | ✅ best tooled (SourceDateEpoch, Seed) | 🟡 mkosi config, OCI output possible; updates not via registry | ✅ | 🟡 own keys → enrollment or own shim review | ❌/🟡 out-of-tree modules fight verity/SB | ✅ Debian (stable) / 🟡 testing | 🟡 medium | ✅ best (empty /etc, factory reset) | ✅ Debian + systemd |
| mkosi + Fedora pkgs | ✅ | 🟡 koji composes | 🟡 | 🟡 | ✅ | 🟡 own keys | ❌/🟡 | ✅ | 🟡 | ✅ | ✅ |
| openSUSE Aeon / MicroOS | ✅ btrfs snapshots | 🟡 | ❌ built on device | ❌ not image-built | 🟡 | ✅ openSUSE shim | 🟡 | ✅ | 🟡 | 🟡 | 🟡 SUSE; Aeon still RC |
| Debian/Ubuntu/Arch + bootc | ✅ | ✅ (Debian/Arch archives) | 🟡 | ✅ | 🟡 Arch: no official aarch64 | 🟡 | 🟡 | 🟡 | ❌ experimental, we'd own the glue | 🟡 | 🟡 community (bootcrew) |
| **NixOS** | ✅ generations | ✅ strongest | 🟡 minimal ISO yes; full desktop not shown | ❌ fights it; OCI possible | ✅ | ❌ own keys (lanzaboote) | ✅ | ✅ | 🟡 steep curve | ✅ impermanence pattern | 🟡 governance turmoil 2026 |
| Guix | ✅ | ✅ | 🟡 | ❌ | 🟡 | ❌ | ❌ (free-software policy) | 🟡 | ❌ | ✅ | 🟡 small |
| Vanilla OS (ABRoot) | ✅ A/B | ✅ | ✅ claimed (not Nvidia) | 🟡 own tooling | ✅ (since v3) | 🟡 (unverified) | 🟡 | 🟡 Debian testing | ❌ tiny upstream | 🟡 | ❌ small team |
| blendOS | — | — | — | — | — | — | — | — | — | — | ❌ dropped (see 3.9) |
| freedesktop-sdk + BuildStream (GNOME OS model) | ✅ sysupdate | ✅ | ✅/🟡 active work | ❌ BuildStream | ✅ | 🟡 own keys | ❌ | 🟡 we own kernel/CVEs | ❌ high | ✅ | 🟡 small (Codethink + GNOME) |
| StageX | — | ✅ hash-locked | ✅ multi-party verified | ✅ Containerfiles | 🟡 | ❌ | ❌ | ❌ we own it | ❌ very high: no Mesa, PipeWire, NM, podman | n/a | 🟡 small |
| Wolfi/apko | — | ✅ | ✅ | 🟡 apko YAML | ✅ | ❌ | ❌ | ✅ for containers only | ❌ no kernel/desktop | n/a | 🟡 Chainguard |
| Yocto / Buildroot | ✅ (with RAUC etc.) | ✅ | ✅ (OE-core tested) | ❌ | ✅ | ❌ own keys | 🟡 | ❌ we own it | ❌ embedded-oriented | ✅ | ✅ LF / community |
| Chimera / Alpine / postmarketOS (musl) | 🟡 | 🟡 | 🟡 | 🟡 | ✅ | 🟡 | ❌ proprietary Nvidia userspace needs glibc | 🟡 | ❌ | 🟡 | 🟡 small |

### 3.3 Fedora image mode (bootc) — recommended

**What it is.** Fedora publishes `quay.io/fedora/fedora-bootc:<release>`, a minimal bootable OS as a multi-arch OCI image. A derived OS is a Containerfile: `FROM fedora-bootc`, `RUN dnf install …`, `COPY` config, then `bootc container lint`. Machines run `bootc upgrade` (or a timer does), which pulls the new image, stages it as a new deployment, and switches at reboot. `bootc rollback` returns to the previous deployment. For full control of the package set there is a "from scratch" path. `bootc-base-imagectl build-rootfs` composes a root filesystem from a manifest of RPMs, which then becomes a `FROM scratch` image ([bootc-base-imagectl docs](https://forge.fedoraproject.org/iot/base-images/src/branch/main/bootc-base-imagectl.md)). This is the "own the composition, borrow the packages" middle path, and it removes Fedora's choice of base package set from the equation.

**State in December 2026.**
- bootc is at 1.17.6 (2026-12-08) ([releases](https://github.com/bootc-dev/bootc/releases)).
- The **composefs backend** (bootc storing images with composefs-rs instead of ostree) is described as stable for install, upgrade, switch, rollback and status. It supports BLS/GRUB, systemd-boot, and sealed UKIs. Gaps remain: no `bootc install reset`, no boot counting, no in-place migration from ostree systems, and rollback with UKIs assumes exactly two deployments ([bootc-composefs(7)](https://www.mankier.com/7/bootc-composefs)). The project's own docs page for the backend was still titled "experimental" when I checked, so the two sources conflict on the label.
- **Sealed images**: test images of Fedora Atomic Desktops booting via systemd-boot and a signed UKI with the composefs digest on the command line, on x86_64 and aarch64, UEFI only, signed with test keys and "not for production" ([announcement, April 2026](https://planet.kde.org/siosms-blog-2026-04-27-sealed-fedora-atomic-desktop-bootable-container-images/)). Bluefin announced sealed base images as its biggest change in five years ([Bluefin](https://docs.projectbluefin.io/blog/bluefin-spring-2026/)).
- **Official Fedora desktops are still mid-transition.** Fedora 45 (released 2026-10) moved Atomic Desktop ISOs to image-builder and the Anaconda WebUI. Moving them to bootc is still roadmap work under a new Atomic SIG ([F45 notes](https://fedoramagazine.org/whats-new-for-fedora-atomic-desktops-in-fedora-linux-45/), [F44 notes](https://fedoramagazine.org/whats-new-fedora-atomic-desktops-in-fedora-linux-44/)). This does not block us: we build on `fedora-bootc`, not on Silverblue. It does mean the desktop-oriented bootc images that Aurora and Bluefin use are maintained unofficially by a Fedora contributor ([Aurora spring 2026](https://docs.getaurora.dev/blog/aurora-spring26-update/)).
- **Layering**: chunkah (from the CoreOS team) re-splits an image into content-based layers for smaller updates. It is content-agnostic and supports `SOURCE_DATE_EPOCH` ([coreos/chunkah](https://github.com/coreos/chunkah)). `bootc-base-imagectl rechunk --chunkah` uses it.

**Prior art in GitHub Actions.** Universal Blue images are built in GitHub Actions, signed with cosign, and published to GHCR. The project template provides rechunking via rpm-ostree or chunkah ([ublue-os/image-template](https://github.com/ublue-os/image-template)). BlueBuild wraps this in YAML recipes plus a reusable GitHub Action ([BlueBuild action](https://blue-build.org/reference/github-action)). I would use plain Containerfiles rather than BlueBuild. We are building one product, not many variants, and BlueBuild adds a layer whose CI breakage we would inherit, as when its jobs failed on the Node 20 deprecation ([forum](https://universal-blue.discourse.group/t/bluebuild-all-jobs-fail-node-js-20-actions-are-deprecated/12094)).

**Hardware (C5).**
- *Secure Boot*: an image that ships Fedora's shim, GRUB and kernel unmodified boots on stock PCs under Secure Boot, because shim is Microsoft-signed and trusts Fedora's key. That is the default bootc path. The 2011 to 2023 Microsoft UEFI CA transition is handled upstream; current shims are dual-signed ([Red Hat](https://www.redhat.com/en/blog/expiration-secure-boot-signing-certificates-2026)).
- *Sealed/UKI images* require our own signing key. On stock PCs that means users enroll it, either as a MOK through Fedora's shim or into firmware db. That is a one-time prompt at install. How Bluefin handles this for end users is **(unverified)**.
- *Nvidia*: Fedora does not ship Nvidia kernel modules. Universal Blue builds `nvidia` and `nvidia-open` kmods in CI, signs them with its own key, and asks users to enroll that key as a MOK once ([ublue-os/akmods](https://github.com/ublue-os/akmods), [Secure Boot notice](https://universal-blue.discourse.group/t/secure-boot-notice/405)). We would copy this pattern (or consume their kmods during the slice). Note that `nvidia-open` is the only supported option for Blackwell and later GPUs.
- *Installer*: Anaconda's `bootc` kickstart command; ISOs via bootc-image-builder (`anaconda-iso`, `bootc-installer` types). Its sources moved into [osbuild/image-builder](https://github.com/osbuild/image-builder) while the container keeps being published ([bootc-image-builder](https://github.com/osbuild/bootc-image-builder)). There is also `bootc install to-disk`.
- *aarch64*: first-class in the base images. Fedora's aarch64 hardware coverage is good for UEFI/ACPI machines and VMs. Apple Silicon is a separate story (Asahi, Fedora-based) and is out of scope here.

**State model (C8).** From the [bootc filesystem docs](https://github.com/bootc-dev/bootc/blob/main/docs/src/bootc-filesystem.7.md):
- `/usr` and every other top-level directory are read-only and belong to the image.
- `/etc` persists by default with a three-way merge on upgrade (new defaults, plus local diffs). bootc **recommends** `etc.transient = true`, which discards all `/etc` changes at reboot so `/etc` always equals the image.
- `/var` persists. Content placed in `/var` in the image is unpacked only at first install, like a Docker `VOLUME`.
- `bootc install reset` (experimental, ostree backend only) creates a fresh state root: `/etc` from the image, `/var` empty ([docs](https://github.com/bootc-dev/bootc/blob/main/docs/src/bootc-experimental-install-reset.7.md)).

The bend toward pillar 5 is plausible. Run transient `/etc` and a minimal `/var`, and make machine-wide settings (network, hostname, locale, users) generated at boot from a user-owned location. Candidate mechanisms are systemd-confext images or a small generator. The hard part, where pre-login state lives, is Q6 and is not base-specific. SELinux, which Fedora enables, adds labelling friction when binding system state to paths under `/home`; budget for policy work.

**Reproducibility.** See section 4: hermetic pinning is reachable with work; bit-for-bit is not demonstrated.

**Trademark (C10).** Fedora's trademark guidelines allow derivatives under another name. If you modify Fedora, you must remove `fedora-logos`, `fedora-release` and `fedora-release-notes` (Fedora provides `generic-*` replacements). You may say "built upon Fedora" but must make clear the product is not Fedora (quoted via search results from [docs.fedoraproject.org/legal/trademarks](https://docs.fedoraproject.org/en-US/legal/trademarks/), which blocked my direct fetch; see also [Fedora wiki: Distribution](https://fedoraproject.org/wiki/Distribution)). A Fedora tracker issue notes that bootc docs say derived images "can" replace these packages while the guidelines say "must" ([atomic-desktops#125](https://forge.fedoraproject.org/atomic-desktops/tracker/issues/125), title seen in search; page blocked for me). Fedora 45 notes list "Fedora Remix"-branded derived images as future work. Practical rule: swap in our own `-logos` and `-release` packages in the Containerfile from the first build.

**Costs.** Fedora releases every ~6 months with ~13 months of support, so we rebase twice a year. Fedora's base is not minimal, so the from-scratch rootfs path is worth adopting early. We depend on Red Hat's continued investment, mitigated by the CNCF governance of bootc and composefs ([CNCF](https://www.cncf.io/projects/bootc/)). CentOS Stream 10 bootc offers a longer lifecycle, but its desktop stack (Mesa, kernel) is too old for consumer GPUs. I would not use it.

### 3.4 systemd image-based (mkosi, repart, UKI, dm-verity, sysupdate) — runner-up

**What it is.** mkosi installs packages from a chosen distro into a tree. It then emits a GPT disk with a read-only `/usr` partition, a dm-verity hash partition, and a signed UKI whose command line pins the verity root hash. Machines update with systemd-sysupdate, which downloads the next `/usr` and UKI into the inactive A/B slot. `/etc` can be empty in the image and populated at boot ("hermetic /usr"). Factory reset is a first-class concept: wipe the state partitions and reboot. ParticleOS is systemd's reference distro for this. It is actively developed (commits through 2026-12-09), builds from Arch, Fedora, Debian or Ubuntu packages, signs with your own keys, and ships an installer profile (`systemd-sysinstall`) ([systemd/particleos](https://github.com/systemd/particleos)). mkosi v27.1 shipped 2026-09-28 ([releases](https://github.com/systemd/mkosi/releases)).

**Reproducibility tooling is the strongest of any "use a distro" option.** mkosi has `SourceDateEpoch=` (clamps mtimes, passed to repart), `Seed=` (deterministic partition UUIDs), and `Snapshot=`. `Snapshot=` pins package downloads to a snapshot ID for Debian (snapshot.debian.org), Arch (archive.archlinux.org), openSUSE, Ubuntu, CentOS, and Fedora (kojipkgs composes) ([mkosi(1)](https://man.archlinux.org/man/mkosi.1.en)). It can emit `Format=oci`.

**Prior art and its warnings.**
- *KDE Linux* (mkosi, Arch packages, sysupdate) was about 85% of the way to its beta milestone in November 2026 ([Phoronix](https://phoronix.com/news/KDE-Linux-October-2026), seen in search; direct fetch refused). It reported three lessons that apply directly to us:
  - systemd 260 moved sysupdate out of systemd's API stability guarantee and broke their updater ([March 2026](https://pointieststick.com/2026/03/31/this-month-in-kde-linux-march-2026/)).
  - A bug in their custom `/etc` deployment wiped much of `/etc` on rollback (same post).
  - They removed out-of-tree kernel modules because they "would eventually cause us to fail secure boot review" ([KDE Linux posts](https://pointieststick.com/category/kde-linux/), May 2026).
  
  KDE Linux is also testing a BuildStream/freedesktop-sdk edition ([Linuxiac, Dec 2026](https://linuxiac.com/kde-linux-gains-virtualbox-support-buildstream-edition-ready-for-testing/)).
- *GNOME OS* (BuildStream, sysupdate) is still not declared stable for daily use; systemd-homed is a blocker ([GNOME Discourse](https://discourse.gnome.org/t/gnome-os-stable-version-for-daily-use/34347)). It added a safe mode in 2026 for, among other things, images broken by Nvidia drivers or sysexts ([Phoronix](https://phoronix.com/news/GNOME-OS-Safe-Mode)).

**Why it is runner-up, not first.**
- *Secure Boot for strangers' PCs*: you sign with your own keys. Users must enroll them (firmware setup mode, as ParticleOS requires) or you must pass shim review and get a Microsoft signature ([shim-review](https://github.com/rhboot/shim-review)). That is a real, recurring obligation for a one-person team.
- *Nvidia*: proprietary or out-of-tree modules must be built against our exact kernel and signed with a key that kernel trusts. That is doable only if we build or sign the kernel ourselves.
- *Update transport*: sysupdate fetches over HTTP(S) from a manifest, not from an OCI registry. GHCR becomes a build-artifact store rather than the update channel (unless sysupdate's newer sources cover this, **unverified**).
- *Config*: mkosi config is INI-style, not a Containerfile.
- *Package base*: Debian stable would give an old Mesa for a desktop; Debian testing/forky lacks Debian's security-team guarantees. That is a real tension (see section 5).

**Debian specifics.** trixie/amd64 packages are 96.9% reproducible ([tests.reproducible-builds.org](https://tests.reproducible-builds.org/debian/trixie)). Since May 2025, packages that fail reproducibility checks cannot migrate to testing (forky) ([It's FOSS](https://itsfoss.com/news/debian-makes-reproducible-builds-mandatory/)). Live images: bookworm official images are reproducible. Trixie 13.2 images are not (boot screens and firmware differ) but their core squashfs is. Forky unofficial images are reproducible (page edited 2026-05-18) ([Debian wiki](https://wiki.debian.org/ReproducibleInstalls/LiveImages)).

### 3.5 openSUSE Aeon / Kalpa / MicroOS

transactional-update applies package changes into a new btrfs snapshot, which becomes the root at next boot; rollback picks an older snapshot. It is robust and well-proven. But the image is **assembled on each device from packages**, not built once in CI and shipped as an artifact, so it fails C3 and makes D-BIT meaningless at the fleet level. Aeon was still described as a release candidate in March 2026 ([Notebookcheck](https://www.notebookcheck.net/German-openSUSE-based-distro-Aeon-20260302-now-available-with-various-minor-updates.1242170.0.html)). It is opinionated around GNOME. openSUSE's package-level reproducibility is excellent: Factory enabled bit-by-bit reproducible builds in 2024, with about 300 of 16,000 packages left with issues in early 2025 ([openSUSE news](https://news.opensuse.org/2025/02/18/rbos-project-hits-milestone/)). openSUSE packages remain usable through mkosi (`Snapshot=` supports openSUSE) or the experimental bootcrew images. **Not recommended as a base; openSUSE packages are a fallback supply.**

### 3.6 Debian-based and Arch-based options

- **bootc on non-Fedora distros is community-experimental.** The bootcrew project collects Debian, Ubuntu, Arch and openSUSE bootc images, consolidated into `bootcrew/mono` in 2026 ([bootcrew](https://github.com/bootcrew)). bootc is not packaged in Debian or Arch official repos (checked via sources.debian.org and archlinux.org package search on 2026-12-10). Debian trixie ships ostree 2025.2; forky/sid has 2026.7 and composefs 1.0.8 ([sources.debian.org](https://sources.debian.org/src/ostree/)). A community post says bootc needs a newer ostree and a patched bootupd on non-RPM distros (informal; **unverified**). We would own the integration glue.
- **Debian + mkosi** is the runner-up (3.4). snapshot.debian.org gives complete pinning; the Debian live wiki notes it has had reliability problems in the past.
- **Arch**: the Arch Linux Archive gives pinning, and Arch now publishes a bit-for-bit reproducible Docker image under a `repro` tag, though with pacman keys stripped ([R-B report, April 2026](https://reproducible-builds.org/reports/2026-04/)). Package reproducibility is about 86% on Arch's rebuilder ([status](https://tests.reproducible-builds.org/archlinux/community/haskell-panic)). The blocker is **aarch64**. Official Arch is x86_64-only. An aarch64 port exists under Arch's ports RFC ([RFC](https://lists.archlinux.org/archives/list/arch-dev-public@lists.archlinux.org/thread/CPKYNISFCPFCI56VKXGQ2K26ZEZYUQUG), [aarch64 ports project](https://gitlab.archlinux.org/archlinux/ports/aarch64/project-management/-/issues/5)), but I found no evidence it became official in 2026 **(unverified)**. Arch Linux ARM is a separate project. That fails D1. Arch's rolling model also means no stable branch to hold security fixes against.

### 3.7 NixOS (and Guix)

**What Nix gives.** Every package and the whole system are functions of pinned inputs: a `flake.lock` pins nixpkgs by git hash, and every source tarball is pinned by hash. Builds run sandboxed without network. That is **D-PIN by construction**, the strongest of any candidate, with no extra tooling. Bit-for-bit is a separate property. The NixOS minimal ISO has been independently rebuilt bit-for-bit again for 25.11 ([rb-general, Dec 2025](https://lists.reproducible-builds.org/pipermail/rb-general/2025-December/003983.html)). The r13y tracker reported 99.81% of the minimal ISO's closure reproducible in its latest run I found ([r13y](https://reproducible.nixos.org/nixos-iso-minimal-r13y/), undated). Graphical and desktop closures are less clean. NixOS also has the closest native fit to pillar 5. Root on tmpfs with an explicit allowlist of persisted paths (the "impermanence" pattern) is common practice, and `/etc` is generated from config at every activation. nixpkgs has image-based building blocks: a systemd-repart image builder, a dm-verity store module, and UKIs ([nixpkgs commit](https://code.ornl.gov/nix/nixpkgs/-/commit/fed418aaf1f68676b7aa4b6105a7cb119364dd64), [x86.lol](https://x86.lol/generic/2024/08/28/systemd-sysupdate.html)). Nvidia is well supported in NixOS.

**What it costs.**
- *It fights "Dockerfile-style".* The configuration is the Nix language. Nix can produce OCI images (`dockerTools`, or `nixos` image outputs), but a NixOS system is not built by layering `RUN` steps, and making it bootc-compatible is a do-it-yourself project ([NixOS Discourse](https://discourse.nixos.org/t/configuring-bootc-images-with-pkgs-dockertools-or-not/79139)).
- *Secure Boot*: lanzaboote (own keys, user enrollment) is actively maintained, v1.2.0 in 2026-09 ([lanzaboote](https://github.com/nix-community/lanzaboote)). There is no Microsoft-signed shim path for NixOS, which again means user enrollment on stock PCs.
- *Governance*: the nixpkgs core team disbanded in August 2026 in a dispute with the Steering Committee ([Discourse](https://discourse.nixos.org/t/the-nixpkgs-core-team-has-disbanded/79413)). This follows the 2024 Lix fork and the Determinate Nix split. The technology is healthy; the institution is turbulent.
- *Learning curve and debugging*: for a one-person team, Nix errors and nixpkgs internals are a real tax. AI agents help but do not remove it.

**Guix**: similar model with stronger bootstrapping (full-source bootstrap). Guix System ships only free software by policy, so Nvidia and most firmware come only via the separate nonguix channel. Small community, no Containerfile story. Not a serious option here.

### 3.8 Vanilla OS (ABRoot) and other OCI-driven distros

Vanilla OS 3 "Reunion" (2026-08-24) is a Debian-based immutable OS. ABRoot keeps two root partitions and deploys an OCI image into the inactive one; the switch happens at reboot. Version 3 added official ARM64 support, and images are "bit-for-bit reproducible" except the Nvidia ones ([Linuxiac](https://linuxiac.com/vanilla-os-3-reunion-released-with-gnome-50-and-arm64-support/), [It's FOSS](https://itsfoss.com/news/vanilla-os-3-release/)). It is useful **prior art**: it shows image-level D-BIT on a Debian base with OCI delivery is achievable by a small team, and that Nvidia is where it breaks. As a base it is a poor bet. We would depend on a very small project's bespoke tooling (ABRoot, its image recipes, its SDK), and its desktop opinions are GNOME's. I could not verify its Secure Boot story.

### 3.9 Dropped or minor candidates

- **blendOS**: dropped. It is a very small project. The only 2026 changelog I found (on a beta subdomain) describes a pivot to a conversational-agent-only interface with paid plans ([changelog](https://beta.blendos.co/changelog.html)); I could not confirm it is official. Not a credible base.
- **Ubuntu Core Desktop**: snap-only and Canonical-controlled. It contradicts the Flatpak-or-OCI app model (pillar 4). Not assessed further.
- **Endless OS / carbonOS / similar ostree distros**: too small or too product-specific to base on. Not assessed further.

### 3.10 From scratch or near-scratch

Owning a distro means owning: toolchain bootstrap, about 1,000–2,000 packages for a desktop (kernel, firmware, Mesa, LLVM, PipeWire, NetworkManager, systemd, podman, Flatpak, GTK for the theme, fonts, ICU…), CVE triage and rebuilds for all of them, a kernel config and its security updates, firmware, and Secure Boot signing. Mainstream distros spread that across dozens to hundreds of maintainers plus a security team.

- **StageX**: full-source bootstrapped from a 181-byte seed. Every package is a Containerfile, every artifact is rebuilt by two or more maintainers on different CPU vendors and multi-signed, and it is consumed with `COPY --from=` ([StageX](https://codeberg.org/stagex/stagex)). It is the gold standard for D-BIT. But on 2026-12-10 its tree had about 464 packages, including `linux`, `systemd`, `dbus`, `wayland`, `vulkan-loader` and `grub`, and **no Mesa, PipeWire, NetworkManager, podman or Flatpak** (my count of `packages/core` and `packages/user` via the Codeberg API). It defaults to musl and LLVM. SxOS, a StageX-based workstation experiment, is 9 commits, x86_64 only, with no desktop stack ([SxOS](https://codeberg.org/feralbob/sxos)). Building a desktop on StageX means authoring and maintaining the whole graphics and audio stack ourselves.
- **Wolfi / apko / melange**: excellent reproducible *container* images (apko only installs packages, with no `RUN`, by design: [apko FAQ](https://edu.chainguard.dev/open-source/build-tools/apko/faq/)). Wolfi targets containers and does not ship a bootable kernel/desktop stack (from project docs I know; not re-verified this session). Its tooling ideas (declarative package-only image assembly) are worth borrowing.
- **BuildStream + freedesktop-sdk**: the most realistic "own distro" route. freedesktop-sdk already maintains a desktop-grade, multi-arch base (it is the Flatpak runtime). It does reproducibility work (25.08 added `buildstream-reprotest`: [Flathub](https://discourse.flathub.org/t/freedesktop-sdk-25-08-0-released/10399)) and has released 26.08 ([Phoronix](https://phoronix.com/news/FreeDesktop-SDK-26.08)). GNOME OS and KDE Linux's experimental edition use it. We would still own the kernel, firmware, Nvidia, Secure Boot, and the update and installer story, in BuildStream rather than Containerfiles. The sponsor base is small (mainly Codethink and GNOME contributors).
- **Yocto / Buildroot**: built for embedded products with fixed hardware. OE-core runs reproducibility self-tests ([Yocto docs](https://docs.yoctoproject.org/test-manual/reproducible-builds.html)). Desktop-class hardware breadth, Mesa and driver freshness, and the security cadence would all be ours.
- **Chimera, Alpine, postmarketOS (musl)**: Chimera is active (new ISOs in November 2026: [Linuxiac](https://linuxiac.com/chimera-linux-releases-new-isos-with-kernel-7-3-gnome-51-plasma-6-8/)) but uses dinit, not systemd, so the systemd image toolchain (repart, sysupdate, homed, confext) is out. musl rules out Nvidia's proprietary userspace driver, which is glibc-only. Alpine/postmarketOS are similar, with a mobile focus.

**Is there a middle path?** Yes, and it is the recommendation. **Own the image composition, borrow the packages.** With bootc-base-imagectl's from-scratch rootfs (or mkosi), the package list, file layout, `/etc` policy, kernel command line, signing and update channel are ours. The packages, kernel builds, firmware and security fixes are Fedora's. We can later replace individual pieces, such as our own kernel build, without owning everything.

## 4. Reproducibility

### 4.1 The two definitions, made precise

- **D-PIN (hermetic, all inputs pinned).** Every input to the image build is identified by content hash and fetched from a source that will still serve it later. The build cannot use the network beyond those pins. Inputs are: the base image digest, every RPM/deb by exact version and checksum, every tool container, and our own source commit. Rebuilding from the same commit yields **the same set of files with the same contents**, but not necessarily the same bytes in the OCI layers. Timestamps, file order inside tarballs, package-database internals, and generated files like the initramfs can differ.
- **D-BIT (bit-for-bit).** Anyone rebuilding from the same commit gets **an identical OCI manifest digest**, so they can verify our published image without trusting our CI. D-BIT has two levels, and the difference is large:
  - **Image level**: identical image *given the same binary packages* (assembly is deterministic). Achievable on several bases.
  - **Source level**: identical packages *rebuilt from source*, then an identical image. This depends on the upstream distro's package reproducibility, which we cannot fix alone.

D-BIT implies D-PIN, and D-PIN is the prerequisite for any of it.

### 4.2 What breaks image-level determinism (any base)

1. **Timestamps**: file mtimes, tar headers, OCI `created` fields. Fixes: `SOURCE_DATE_EPOCH` ([spec](https://reproducible-builds.org/docs/source-date-epoch/)); `podman`/`buildah build --source-date-epoch … --rewrite-timestamp` ([Red Hat docs](https://docs.redhat.com/en/documentation/Red_Hat_Enterprise_Linux/10/html/building_running_and_managing_containers/introduction-to-reproducible-container-builds)), which Red Hat says improves but does not guarantee reproducibility. ostree squashes all timestamps to zero (bootc calls this an implementation bug to be changed: [bootc docs](https://github.com/bootc-dev/bootc/blob/main/docs/src/bootc-filesystem.7.md)).
2. **File ordering and layer splitting**: tar entry order and how content is grouped into layers. chunkah splits by content and supports `SOURCE_DATE_EPOCH` ([chunkah](https://github.com/coreos/chunkah)).
3. **Package databases**: RPM's sqlite `rpmdb` and dpkg's status file record install times. rpm honours `SOURCE_DATE_EPOCH` for these ([bootc-base-imagectl](https://forge.fedoraproject.org/iot/base-images/src/branch/main/bootc-base-imagectl.md)). Whether the sqlite file is byte-stable across runs is **(unverified)**. pacman needed a patch for install dates ([pacman MR 213](https://gitlab.archlinux.org/pacman/pacman/-/merge_requests/213)).
4. **Generated artifacts**: Python `.pyc` files (the cause in [RHEL-126444](https://issues.redhat.com/browse/RHEL-126444)), font caches, `ldconfig` caches, the GDK pixbuf and GIO module caches, `machine-id`, SSH host keys, random UUIDs. The fix is a normalisation pass ([add-determinism](https://github.com/keszybz/add-determinism) does `.pyc` and others) plus deleting caches and regenerating them at first boot.
5. **initramfs and UKI**: dracut output embeds timestamps and ordering unless configured for reproducibility. mkosi handles this with `SourceDateEpoch=`. For bootc we would verify it ourselves.
6. **Signatures**: Secure Boot signatures on UKIs and cosign signatures are outside the reproducible payload by definition. Sign after the reproducible build, and verify the unsigned payload.

### 4.3 Per-candidate assessment

| Candidate | D-PIN today | D-BIT image level today | D-BIT source level | Notes |
|---|---|---|---|---|
| **Fedora bootc** | **Achievable with work.** Fedora has no official dated snapshot repositories ([discussion](https://discussion.fedoraproject.org/t/do-repository-snapshots-exist-for-fedora/165016)), and the `updates` repo keeps only the newest builds. Pin with an RPM lockfile ([rpm-lockfile-prototype](https://pr-441--konflux-docs.netlify.app/building/prefetching-dependencies), "not fully supported" per Red Hat) and fetch pinned RPMs from Koji or our own mirror; pin the base by digest. Koji retention of old builds is **(unverified)**; mirroring every RPM we ship (into GHCR as OCI artifacts, or object storage) removes the doubt. | **Not demonstrated.** Rebuilds of the RHEL bootc base differ (`.pyc`), and that bug blocks Red Hat's "reproducible image mode" feature ([RHEL-126444](https://issues.redhat.com/browse/RHEL-126444)). The tooling pieces exist (SOURCE_DATE_EPOCH in podman, rpm and chunkah; add-determinism). I estimate it is reachable for a controlled package set with weeks of focused work, but that is an estimate, not a fact. | Fedora targeted 99% reproducible packages for F43; about 90% was reported in 2025 ([change](https://fedoraproject.org/wiki/Changes/ReproduciblePackageBuilds), [Flock 2025](https://cfp.fedoraproject.org/flock-to-fedora-2025/talk/RTE9E9)). I found no 2026 figure. Kernel modules are signed with an ephemeral key, which is a known exception. | Pin and verify first; treat D-BIT as a tracked metric. |
| **mkosi + Debian** | **Yes, built in.** `Snapshot=` + snapshot.debian.org. | **Best available.** `SourceDateEpoch=`, `Seed=`; Debian live images show reproducible images in practice ([wiki](https://wiki.debian.org/ReproducibleInstalls/LiveImages)). Not yet shown for a full mkosi desktop image by a third party **(unverified)**. | 96.9% of trixie packages; reproducibility gates testing migration. | Strongest D-BIT route that keeps distro packages. |
| mkosi + Fedora | Partial (`Snapshot=` via koji composes) | Same Fedora package caveats; better image tooling than bootc | As Fedora | Hybrid option. |
| openSUSE MicroOS/Aeon | Partial (Tumbleweed history snapshots via mkosi) | N/A (built on device) | Strong (openSUSE) | — |
| Arch | Yes (Arch Linux Archive) | Shown for the Docker image ([R-B April 2026](https://reproducible-builds.org/reports/2026-04/)) | About 86% | aarch64 blocker. |
| NixOS | **Strongest, by construction** | Minimal ISO yes; desktop closure not shown | High but not guaranteed | Conflicts with Containerfile. |
| Vanilla OS | Yes | Claimed, except Nvidia | Debian's | Prior art, not a base. |
| StageX | Yes (hash-locked, no network) | Yes, multi-party verified | **Yes, full-source** | No desktop stack. |
| freedesktop-sdk/BuildStream | Yes (BuildStream pins all sources) | Active work (`buildstream-reprotest`) | Yes, we build from source | We own everything above it. |
| Yocto | Yes | Yes (OE-core self-tests) | Yes | Embedded-oriented. |

**Nvidia note for every base.** Proprietary or out-of-tree Nvidia modules are built against a specific kernel and signed. The signature is not reproducible, and Vanilla OS excludes Nvidia images from its D-BIT claim for this reason. Plan for "D-BIT except the signed-kmod layer", or ship Nvidia as a separate signed variant.

## 5. Risks of the recommended option, and mitigations

| Risk | Likelihood / impact | Mitigation |
|---|---|---|
| **D-BIT is harder than expected on Fedora** (rpmdb, `.pyc`, initramfs, chunking). | Medium / high if the owner picks D-BIT. | Make the proof slice build twice and diff (`diffoci`, diffoscope) from week one. Track "bytes differing" as a metric. If it stalls, the mkosi path can consume the *same Fedora RPMs* (`Snapshot=` via koji), so the package base survives a tooling switch. |
| **No official Fedora snapshot repo** makes old builds unreproducible once RPMs vanish. | High / medium. | Mirror every RPM we ship, keyed by lockfile, into storage we control (GHCR OCI artifacts or object storage). Hermeto/Cachi2-style prefetch before a network-isolated build. |
| **Red Hat/Fedora changes direction** (for example, desktops stay on rpm-ostree longer, or bootc priorities shift to RHEL server). | Low–medium / medium. | Depend only on `fedora-bootc` and bootc itself (CNCF-governed), not on Silverblue images. Keep our composition in a from-scratch rootfs manifest, which is portable to mkosi. |
| **Unofficial desktop bootc images go unmaintained** (Aurora and Bluefin rely on a contributor's images). | Medium / low for us. | Don't use them. Build from `fedora-bootc` or from scratch. |
| **composefs backend or sealed images not production-ready** when we want verified boot. | Medium / medium. | Ship v1 on the default (ostree + composefs) backend with Fedora's signed chain. Adopt sealed UKIs once Fedora or Bluefin ship them to users. |
| **Nvidia** breakage on kernel updates; MOK enrollment UX. | High / medium. | Copy the ublue-os/akmods pattern: kmods built in CI against the exact kernel, build fails rather than ships broken. Separate `-nvidia` image variant. Enroll the MOK in the installer flow. |
| **Fedora trademark compliance** for a modified derivative. | Certain / low if handled. | Replace `fedora-logos`, `fedora-release` and `fedora-release-notes` from the first build. Say "built upon Fedora", never "Fedora". Check before public launch (and consider asking the Fedora Council). |
| **6-monthly Fedora rebases** break things. | Certain / medium. | Track the next release in a parallel CI channel from its branch point. Keep the image thin. Agents can do most of the rebase work. |
| **State model fights Fedora defaults** (SELinux labels, software writing to `/etc` and `/var`). | High / medium. | Prototype `etc.transient` early. Inventory every writer to `/etc` and `/var` on a running image (slice step 6). Feed the findings into Q6. |
| **GitHub Actions limits**: arm64 runners are free only for public repos, and arm64 runners appear to lack `/dev/kvm`. | Medium / low. | Decide repo visibility (Q9). Boot-test aarch64 under QEMU TCG in CI (slow but enough for a boot check) and natively on the owner's Apple Silicon Mac. |

## 6. Proof experiment: first vertical slice

**Goal:** one commit produces a signed, multi-arch OCI image on GHCR. That image boots in a VM on x86_64 and aarch64, upgrades to a second build, and rolls back. Two independent builds are compared to measure how far we are from D-BIT.

**Tools:** podman/buildah, `quay.io/fedora/fedora-bootc:45` pinned by digest (or `bootc-base-imagectl build-rootfs` for the from-scratch variant), `bootc container lint`, chunkah, rpm-lockfile-prototype, add-determinism, cosign (keyless via GitHub OIDC), syft (SBOM), bootc-image-builder (`quay.io/centos-bootc/bootc-image-builder`) for qcow2 and ISO, bcvk or plain QEMU for boot tests ([bcvk article](https://developers.redhat.com/articles/2026/10/13/test-deploy-bootable-containers-with-bcvk)), and diffoci and diffoscope for comparison.

**Steps:**

1. **Containerfile**: `FROM fedora-bootc@sha256:…`. Install a minimal Wayland session stand-in (for example `cage` + `foot`, to be replaced by our compositor), Mesa, PipeWire/WirePlumber, NetworkManager, podman and Flatpak. Replace the Fedora branding packages with placeholder `-logos` and `-release` packages. Set `etc.transient = true` in `prepare-root.conf` (initramfs regenerated). Run `bootc container lint`.
2. **Pinning**: an `rpms.in.yaml` with `rpms.lock.yaml` generated by rpm-lockfile-prototype per architecture. A prefetch job downloads the pinned RPMs, and the build runs with `--network=none` against that local repo.
3. **CI**: a GitHub Actions matrix on `ubuntu-24.04` (x86_64) and `ubuntu-24.04-arm` (aarch64), so both builds are native with no emulation. arm64 runners are free for public repos ([GitHub changelog](https://github.blog/changelog/2025-08-07-arm64-hosted-runners-for-public-repositories-are-now-generally-available/)). Build with `--source-date-epoch=$(git log -1 --format=%ct) --rewrite-timestamp`, run add-determinism, then rechunk with chunkah. Push per-arch images, then a manifest list to `ghcr.io/<owner>/<image>`. Sign with cosign and attach the SBOM.
4. **Disk images**: bootc-image-builder produces `qcow2` and `anaconda-iso` per architecture (it must run on the matching architecture).
5. **Boot tests**:
   - x86_64: in CI with KVM. GitHub's standard Linux runners expose KVM for hardware acceleration ([changelog](https://github.blog/changelog/2024-04-02-github-actions-hardware-accelerated-android-virtualization-now-available/)). Pass when the VM reaches `multi-user.target` and the session unit starts, checked over serial console.
   - aarch64: QEMU TCG boot in CI with a long timeout, since hosted arm64 runners appear to have no nested virtualization (**unverified**). Also boot natively on the owner's Mac with QEMU+HVF or UTM, using UEFI firmware (edk2). OrbStack machines boot OrbStack's own kernel, so they suit container builds but not booting our disk image (my understanding; **unverified**).
6. **Update and rollback**: build v2 (a trivial change), `bootc switch`/`upgrade` inside the VM, reboot, confirm, then `bootc rollback`. Also list every file written under `/etc` and `/var` after first boot and a login. This inventory feeds Q6.
7. **Reproducibility probe**: a second workflow rebuilds the same commit on a fresh runner. Compare manifest digests, then run `diffoci` and diffoscope on the layers, and publish the diff as a CI artifact. Success for D-PIN: identical file contents. D-BIT gap: a list of differing paths.
8. **Secure Boot check**: boot the x86_64 qcow2 under OVMF with Secure Boot enabled and Microsoft keys enrolled. The stock Fedora shim chain should boot unchanged.

**Exit criteria:** both architectures boot, upgrade and roll back; the image is signed and on GHCR; the pinned build runs offline; we have a measured list of D-BIT differences. Expected effort: about a week of agent work, plus owner review (estimate).

## 7. Questions only the owner can answer

1. **Q1, sharpened.** Is "100% reproducible" (a) D-PIN, (b) D-BIT at image level from pinned binary packages, or (c) D-BIT from source? This is the main switch between Fedora bootc (a, with b as a goal), mkosi on Debian (b now), and Nix or StageX (c).
2. **Upstream dependence.** Are you comfortable being "built upon Fedora", with its trademark rules, its 6-monthly rebases, and Red Hat as the main sponsor? Or is a community-governed upstream (Debian) worth the extra hardware work?
3. **Nvidia on day one?** If yes, do you accept that Nvidia users enroll a signing key (one MOK prompt) at install, as Universal Blue users do?
4. **Secure Boot posture for v1.** Is "boots on stock PCs with Secure Boot via Fedora's signed chain" enough? Or is a fully verified/sealed boot (our own keys, a UKI, a measured root, TPM unlock) a launch requirement even though it adds a key-enrollment step for every user?
5. **Dockerfile-style: literal or spirit?** Must the source of truth be a Containerfile, or would a declarative config (mkosi INI, Nix) that still runs in GitHub Actions and emits an OCI image satisfy you?
6. **Repo visibility (Q9).** Free arm64 runners require a public repository; private repos change cost and runner specs.
7. **SELinux.** Keep Fedora's SELinux enforcing (stronger confinement, more friction for the `~/config` and `~/apps` model), or plan to replace it with a different confinement approach?
8. **Release channels.** How far behind Fedora do you want to ship (same day, after a soak period), and do you want stable and beta channels from the start?

## 8. Addendum: Bluefin's move to a GNOME OS base

Added by the orchestrator on 2026-12-10, after the owner asked why Universal Blue moved to GNOME OS. The analysis above cites Universal Blue as prior art for Fedora bootc and did not cover this. Facts are from Project Bluefin's own pages, read that day through a fetch agent; their dates and status labels conflict in places.

**What moved.** Only Bluefin, not Universal Blue as a whole. "Dakota" is a new Bluefin built on GNOME OS: built from source with BuildStream on gnome-build-meta and freedesktop-sdk, and still delivered as a bootc OCI image on GHCR. In December 2026 the project made it the flagship and default edition, in beta, with a full release expected in spring 2027 ([Dakota](https://docs.projectbluefin.io/dakota/), [blog](https://docs.projectbluefin.io/blog/)). The Fedora-based Bluefin continues as "Bluefin Classic". Aurora and Bazzite stay on Fedora; the same project's spring 2026 post plans to move Aurora to Fedora's sealed base images ([spring 2026](https://docs.projectbluefin.io/blog/bluefin-spring-2026/)).

**Why, in the project's words** ([Making our own fate](https://docs.projectbluefin.io/blog/making-our-own-fate/)):

- Independence from any distribution: "the Freedesktop SDK libraries and Flathub are our platform".
- Built from source and verifiable end to end.
- Fixing things "upstream closer to the source", with their own kernel schedule.
- A sealed boot chain (systemd-boot, signed kernel images, UEFI only).

The pages do not give a Fedora failure, trademark, governance or release cadence as a reason.

**What it cost them.**

- In May 2026 the project targeted a full release for fall 2026; that has slipped to spring 2027.
- Secure Boot arrived only in December 2026, with their own key and a one-time enrollment by every user.
- No aarch64 images are published yet.
- Existing installs cannot switch to it; users reinstall from the ISO, and the disk layout may still change.
- The build is BuildStream elements, not a Containerfile.

**What this means for us.**

- It does not change the decision. Dakota fails two of our requirements today (aarch64 and a Containerfile source of truth), and it means owning the kernel, security fixes and Secure Boot signing, which a team with years of image-building experience has not yet brought to a full release after, by its own account, nine months of work.
- It is the best evidence so far that a from-source base can keep bootc delivery. Because delivery is the same on both, the base under our image can be replaced later. If bit-for-bit from source ever becomes a requirement, this is the route to re-examine.
- **Design rule:** keep everything of ours (desktop, configuration, state model, agent runtime) independent of Fedora specifics where practical, so a later change of base means reinstalling users, not rewriting the product.
