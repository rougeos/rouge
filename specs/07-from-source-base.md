# 07 — A from-source base (BuildStream on freedesktop-sdk) versus Fedora bootc

**Status: Decided on 2026-12-10, differently from this document's recommendation.** The owner chose to switch to a from-source base now, built entirely with BuildStream on freedesktop-sdk alone, with the desktop as a BuildStream element and no Containerfile (decision D18 in [open-questions.md](open-questions.md)). The document recommended staying on Fedora and described a hybrid with a Containerfile product layer; read its hybrid sections with that layer replaced by BuildStream elements. The plan and exit criteria in section 8 are adopted (D19), and week one and part of week two have been done ([08-base-build.md](08-base-build.md)). At the checkpoint, on 2026-12-11, the owner confirmed the from-source base with several exit criteria not met (D109, section 8). Build caching was decided later: public freedesktop-sdk caches, plus GitHub's built-in cache for our own elements; a cache server of our own is deferred (D20, D105, Q40). Where this document calls for our own cache server, read that. Research and spike date: 2026-12-10. Every claim about an outside project has a source link. Claims I could not check are marked **(unverified)**. "I measured" means I ran it during the spike in section 5.

## 1. Summary

**Terms used throughout.**

- **BuildStream** (`bst`): a build tool that describes every component as a YAML *element* with pinned sources. It builds each element in a sandbox with no network, and caches the result as an *artifact* under a *cache key*: a hash of the element, its sources and the keys of all its dependencies.
- **Junction**: a BuildStream element that imports another BuildStream project, so you can depend on its elements and override some of them.
- **freedesktop-sdk** (fdsdk): a BuildStream project that builds a complete Linux userland from source. It is the base of the Flatpak runtimes on Flathub, and it also ships a kernel, firmware, systemd and bootable example images.
- **gnome-build-meta** (GBM): GNOME's BuildStream project. It junctions fdsdk and adds GNOME and GNOME OS on top.
- **Dakota**: Project Bluefin's new flagship image. It junctions GBM (and through it fdsdk), overrides and adds about 130 elements, and exports the result as a bootc OCI image.
- **Artifact cache / CAS**: a server that stores built artifacts by content hash. If a public cache already holds the artifact for a given cache key, you download it instead of building it.

**Recommendation: (2) stay on Fedora bootc for now and adopt specific from-source practices. Treat (3), a hybrid, as the defined route to switch. Do not choose (1), a Dakota-style switch.**

The hybrid I mean is a base OCI image built with BuildStream from freedesktop-sdk alone (no GNOME, no Dakota), with our product layered on top by a Containerfile.

The from-source practices to adopt on Fedora now:

1. **Build everything of ours from pinned source in a network-isolated stage.** That covers the desktop, the agent runtime and the config tools, with vendored Cargo dependencies and a pinned builder image. It is the part we control fully, and it is portable to either base.
2. **Build and test our own code against `freedesktopsdk/sdk:26.08` as well as Fedora.** That way the product layer is proven on both bases, and switching later means swapping the `FROM`.
3. **Measure bit-for-bit on every build** (D10), layer by layer, so we know whether Fedora's packages or our assembly cause the differences. That answers the first condition of Q37.
4. **Keep the kernel command line, the `/etc` policy and the state model in our own files, not in Fedora packages.**

What I found weakens two arguments in the current spec:

- **aarch64 is not the blocker.** Upstream builds and ships aarch64. In my spike, 100% of fdsdk's desktop example image and 97.7% of GNOME OS's bootable OCI image were already in the public caches for aarch64. What is missing is Dakota's own aarch64 work, not the platform's.
- **A non-GNOME base is easy.** freedesktop-sdk alone contains every piece of plumbing we need except bootc and an installer.

What still decides it for Fedora today:

1. **Secure Boot.** On the from-source route, *every* user enrolls a key at install: a Machine Owner Key (MOK) through Fedora's own Microsoft-signed shim, as Dakota does, or firmware setup mode, as GNOME OS does. On Fedora, only Nvidia users enroll a key (D13).
2. **The kernel becomes ours.** We must build, sign and boot-test it on two architectures for every point release. Our signing key is compiled into the kernel, so no public cache can ever serve it.
3. **There is no security team upstream.** freedesktop-sdk ships fixes about as fast as Fedora in the cases I checked, but has no advisory process. GNOME's security tracking has nobody doing it since November 2026.
4. **No precedent has reached a full release.** Dakota reached beta on 2026-12-07, which its announcement counts as "three hundred and eighty-six days" of work, with two core maintainers. It slipped about six months, and its aarch64 image never passed a boot test. GNOME OS is a "Preview".
5. **Build infrastructure.** Dakota needs a self-hosted 32-thread server with its own cache, and says a cold build on a GitHub-hosted runner "does not finish". A hybrid that does not patch fdsdk avoids most of that, but we still compile the kernel and our own elements, and we depend on public caches with no published policy.

**What would flip it to (3), the hybrid, now:** the owner answers yes to all three of these.

- Bit-for-bit from source is a v1 requirement, not only a measured goal.
- A one-time key enrollment for every user at install is acceptable (this is open question Q33).
- We will run (and pay for) our own artifact cache and accept owning the kernel.

The other agent's Fedora reproducibility measurement could also flip it. If it shows that Fedora's binary packages, rather than our assembly, are what blocks bit-for-bit images, then condition 1 of open question Q37 is met.

**What would flip it to (1), a Dakota-style switch:** wanting GNOME's stack, or junctioning Dakota itself to reuse Bluefin's work. For a non-GNOME desktop this costs more than the hybrid: 357 GNOME elements we do not want, Dakota's patches to fdsdk, and Bluefin's release cadence.

## 2. Requirement by requirement

Legend: ✅ meets it, 🟡 meets it with work or caveats, ❌ does not meet it today. "From-source" means the hybrid in section 1 unless the row says Dakota.

| Requirement | Fedora bootc | From-source (fdsdk + BuildStream, bootc delivery) | Evidence |
|---|---|---|---|
| x86_64 and aarch64, first-class | ✅ official multi-arch `fedora-bootc` images, rebuilt daily | 🟡 **upstream yes, Dakota no.** fdsdk builds and boot-tests aarch64 in CI. GNOME OS ships aarch64 ISOs and sysupdate images. Public caches held 759/759 (fdsdk desktop) and 1107/1133 (GNOME OS OCI) aarch64 artifacts when I checked. Dakota's aarch64 CI is paused and never passed a boot test. GNOME OS's aarch64 has no openQA tests. | §4.2, §5 |
| Custom Rust Wayland desktop, plumbing only | ✅ Fedora packages everything; we strip GNOME | ✅ fdsdk alone has the kernel, firmware, Mesa, PipeWire/WirePlumber, NetworkManager, Podman and its stack, Flatpak, systemd and fonts. It ships an example desktop image built on Weston. Only bootc and an installer are missing. | §4.3 |
| Nvidia on day one | 🟡 akmods pattern, MOK for Nvidia users (D13) | 🟡 Dakota pattern: open kernel modules built from Nvidia's `.run` and signed with our key. Turing and newer only. Dakota and GNOME OS do x86_64 only; aarch64 Nvidia would be ours to write. | §4.1 |
| Inputs pinned now (D-PIN) | 🟡 lockfiles plus our own RPM mirror (no official snapshot repo) | ✅ **by construction.** Every source is pinned by ref or hash, and builds run without network. The one binary input is fdsdk's bootstrap "binary seed" image, pinned by digest. | §4.4 |
| Bit-for-bit as a measured goal (D-BIT) | 🟡 not demonstrated anywhere; known diffs in RHEL bootc | 🟡/✅ fdsdk runs `buildstream-reprotest` weekly on x86_64 and aarch64 (pass on 2026-12-05). No published percentage, and image-level bit-for-bit is not demonstrated for GNOME OS or Dakota. From source, a non-reproducible element is ours to fix, but patching an fdsdk element invalidates the cache for everything above it. | §4.4 |
| "Dockerfile-type config" | ✅ literal Containerfile | 🟡 BuildStream YAML for the base. A Containerfile can layer the product on top (§4.5). Open question Q34 decides whether that counts. | §4.5 |
| GitHub Actions and GHCR, public repo | ✅ my peer measured a local aarch64 build in 351 s | 🟡 a cold build is impossible on hosted runners. Dakota uses a self-hosted 32-thread box. An unpatched fdsdk base pulls almost everything, but at 2–10 MB/s from GNOME's cache in my spike, and the kernel plus our own elements compile per architecture. We need our own cache server. | §4.1, §5 |
| Secure Boot on stock PCs | ✅ Fedora's Microsoft-signed shim chain; no enrollment unless Nvidia | 🟡 every user enrolls our key: a MOK through Fedora's shim (Dakota), or setup-mode key enrollment (GNOME OS). Our own shim review is a further, separate project. | §4.1, §4.6 |
| Installer | ✅ Anaconda (bootc kickstart), bootc-image-builder ISOs | ❌ ours to write. Dakota wrote its own live-ISO installer (about 3,300 lines of Python and UI files). GNOME OS's is a placeholder; a new one was demoed but has not shipped. | §4.1, §4.2 |
| Timely security fixes, one owner plus agents | ✅ Fedora security and kernel teams; kernel lag 2–9 days | 🟡 fdsdk ships userspace fixes in 1–3 weeks (comparable to Fedora in the cases I checked), but has no advisory process. We own kernel bumps; Dakota's stable once skipped about 25 days of kernel point releases. | §4.2, §6 |
| All mutable state under home | 🟡 bootc `/etc` and `/var` semantics; SELinux adds labelling friction | 🟡 same bootc semantics if delivered with bootc. No SELinux by default, and we control systemd's build and config, which makes a hermetic `/etc` easier. Neither base gives it out of the box. | §4.7 |

## 3. What adopting the approach would mean, concretely

- **Source of truth.** A BuildStream project (`project.conf` plus element YAML) that junctions freedesktop-sdk at a release tag. It overrides a handful of elements: the kernel (our config and our signing certificate), the OS release files and the boot chain. It adds elements for bootc, our desktop, our configuration and an installer. A Containerfile may finish the image.
- **What we stop getting from Fedora.** A Microsoft-signed boot chain that needs no user action. A kernel team. A security response team and advisories. Anaconda. Hardware quirk handling done by Fedora's package maintainers. 13 months of support per release.
- **What we gain.** Every input pinned by construction. An upstream with weekly bit-for-bit checks on both our architectures. A platform that *is* the Flatpak runtime our apps run on (the same libraries on host and in apps). No SELinux. Full control of every build flag. No Fedora trademark obligations. A yearly fdsdk major release with two years of support, instead of a six-monthly Fedora rebase.

## 4. Research findings

### 4.1 How Dakota is built

Source: the public repository at commit `64e666b` (2026-12-10), [github.com/projectbluefin/dakota](https://github.com/projectbluefin/dakota), read directly.

**Project layout.**
- `project.conf` names the project `bluefin` and requires BuildStream ≥ 2.5. It has four options: `arch` (aarch64 or x86_64), `x86_64_v3` (on by default), `gaming`, and `secure_boot_signing`.
- It lists two artifact caches: `https://gbm.gnome.org:11003` (GNOME's) and `https://cache.projectbluefin.io:11001` (Bluefin's).
- Two junctions:
  - `elements/gnome-build-meta.bst` tracks the `gnome-51` branch, pinned at tag `51.2`. It applies Dakota's own patch queue (2 patches) and overrides elements: GNOME core apps, a newer bootc, dnsmasq, distrobox, the Plymouth theme, OS release, and signed or unsigned kernel modules.
  - `elements/freedesktop-sdk.bst` pins fdsdk `26.08.6`. It applies four Dakota patches: ffmpeg codecs, libp11, linux-firmware compressed at zstd level 19, and the OCI builder. Like GBM, it routes about 25 GNOME libraries to GBM's versions, systemd and Flatpak to GBM's, the kernel to Dakota's `core/linux-fdsdk.bst`, and Mesa to Dakota's.
- `elements/bluefin/` (about 110 elements) adds Bluefin's software. Some of it comes as upstream prebuilt binaries (Tailscale, Zig, gum, tealdeer, the Homebrew tarball), so "from source" is not literally true for every byte.
- The aarch64 image's full dependency graph is 1,209 elements: 719 from fdsdk, 357 from GBM and 133 of Dakota's own (I measured with `bst show`).

**From BuildStream to a bootc image.**
- No Containerfile builds the OS. `oci/bluefin-base.bst` composes the filesystem and runs fdsdk's `build-oci` to produce an OCI layout inside BuildStream. `oci/bluefin.bst` appends a separate "boot layer" (kernel, modules, initramfs, signed EFI binaries) with a Python tool, so that only that layer changes when signing is on.
- `just export` loads the result into Podman. `just chunkify` re-splits it into up to 120 layers with chunkah and `podman push` uploads it to GHCR ([docs/oci-assembly.md](https://github.com/projectbluefin/dakota/blob/testing/docs/oci-assembly.md)).
- `just lint` runs `bootc container lint`. BuildStream runs inside fdsdk's `bst2` container under Podman with `--privileged`.

**CI** ([docs/ci.md](https://github.com/projectbluefin/dakota/blob/testing/docs/ci.md), plus GitHub API data):
- Build jobs run on self-hosted runners labelled `dakota-cas`. These "sit on the cache server", which has 32 threads; jobs get two builders with `max-jobs` 16, and "Dakota has one" execution host. Signing runs on separate self-hosted `dakota-sign` VMs with 200 GB disks, because chunkify needs about 95 GB free at its peak.
- The server is `cache.projectbluefin.io`, a Hetzner bare-metal machine ([dakota#1113](https://github.com/projectbluefin/dakota/issues/1113)) with a Ryzen 9 7950X3D ([lab#267](https://github.com/projectbluefin/lab/issues/267)). The project went through BuildBarn and then a BuildBox remote-execution service in mid-2026, with instability, timeouts and remote execution disabled for periods ([#1092](https://github.com/projectbluefin/dakota/pull/1092), [#1213](https://github.com/projectbluefin/dakota/issues/1213), [#1227](https://github.com/projectbluefin/dakota/pull/1227)). Monthly cost and sponsor: **(unverified)**.
- "Fork PRs cannot build: they have no cache credentials and a runner-local build does not finish" (docs/ci.md). Their build guide asks for about 100 GB disk and 16 GB RAM, and quotes 60–90 minutes for a cold local x86 build *with* their caches warm upstream ([docs/build.md](https://github.com/projectbluefin/dakota/blob/testing/docs/build.md)).
- Recent run times: `build.yml` on `testing` took 16 minutes to 3 hours 5 minutes (warm-cache build jobs about 9–10 minutes); `publish.yml` takes about 31–42 minutes, of which signing is about 28.

**Secure Boot.**
- Dakota ships Fedora's Microsoft-signed `shim-x64` RPM, pinned by checksum from Fedora's Koji build system, and installs systemd-boot under the name shim expects (`grubx64.efi`) (`elements/bluefin/fedora-shim.bst`). The kernel, modules (Nvidia's included) and systemd-boot are signed with a "Dakota Secure Boot Signing Key", and the kernel runs with `lockdown=integrity`.
- Users run `ujust enroll-secure-boot-key`, which queues a MOK enrollment with the password `dakota`, then confirm in MokManager at reboot and turn Secure Boot on ([#1781](https://github.com/projectbluefin/dakota/pull/1781); the README says the same). The beta notes say the installer can also do it ([blog](https://docs.projectbluefin.io/blog/welcome-to-the-all-new-bluefin)).
- It landed on 2026-10-18 and became mandatory on 2026-11-06 ([#1864](https://github.com/projectbluefin/dakota/pull/1864)).
- Open issues:
  - the chain stops at systemd-boot, with no UKI, so the kernel command line and the composefs digest are not measured, and TPM unlock can bind only PCR 7 ([#2017](https://github.com/projectbluefin/dakota/issues/2017));
  - enrollment failures ([#1921](https://github.com/projectbluefin/dakota/issues/1921), [#1936](https://github.com/projectbluefin/dakota/issues/1936));
  - firmware left in setup mode ([#1798](https://github.com/projectbluefin/dakota/issues/1798)).
- The shim element exists only for x86_64 (`shim-x64`). An aarch64 Secure Boot chain would need Fedora's `shim-aa64`; whether that works with this design is **(unverified)**.
- Whether Fedora's shim maintainers or Microsoft's signing policy are comfortable with another distribution reusing Fedora's shim to boot non-Fedora binaries through a MOK is **(unverified)**. It works technically. It is also a dependency on Fedora that remains after leaving Fedora.

**Nvidia.**
- `bluefin-nvidia/nvidia-drivers.bst` downloads Nvidia's `.run` installer (620.85.02, x86_64), builds the *open* kernel modules from its `kernel-open/` tree against Dakota's kernel, and puts the modules in the boot layer, signed with the Dakota key. Turing and newer only.
- Images are `dakota-nvidia` and `dakota-nvidia-gaming`.
- They had to force a driver update for CVE-2026-65152 in December despite regressions in that branch ([#1897](https://github.com/projectbluefin/dakota/issues/1897), [#2018](https://github.com/projectbluefin/dakota/pull/2018)).

**aarch64.**
- `build-aarch64.yml` runs only on manual dispatch, on GitHub-hosted `ubuntu-26.04-arm`, with no remote execution and a 420-minute timeout.
- The workflow says: "Automatic ARM CI is paused: we have no usable ARM boot-test environment", because the hosted ARM runner has no KVM.
- GHCR does hold 26 `aarch64-<sha>` tags. The newest `:aarch64` was built on 2026-09-02 (I checked with `skopeo`). A July PR found that "no `:aarch64` tag has ever reached GHCR" because `continue-on-error` hid failures ([#1190](https://github.com/projectbluefin/dakota/pull/1190)). The September boot tests failed or were cancelled ([#1306](https://github.com/projectbluefin/dakota/issues/1306)).
- In every aarch64 run whose logs remain (2026-09-12/13), the kernel element failed a configuration check before compiling (section 5).
- The x86 images also require x86-64-v3 CPUs (Haswell or newer).
- So: Dakota's aarch64 image is built occasionally, never boot-verified, and not maintained.

**Installer.**
- Dakota builds a live ISO inside BuildStream. You boot the image itself, and a GTK installer written in Python moves the running system onto the disk. It uses LUKS sealed to the TPM, refuses machines without TPM 2.0, and preinstalls Flatpaks after install ([docs/live-iso.md](https://github.com/projectbluefin/dakota/blob/testing/docs/live-iso.md), [#1934](https://github.com/projectbluefin/dakota/pull/1934)).
- It is not Anaconda. It is about 3,300 lines of Dakota's own code.

**Team and status.**
- In the last three months, 243 commits: 87 from a merge bot, 74 and 57 from two maintainers, and about 9 others with 1–10 each.
- Beta shipped 2026-12-07 after the target had been "fall 2026"; GA is "spring 2027" ([blog](https://docs.projectbluefin.io/blog/welcome-to-the-all-new-bluefin)). 101 issues are open.
- Their own `SECURITY.md` promises fixes "within 30 days of confirmation".

### 4.2 The upstreams: freedesktop-sdk and gnome-build-meta

**Architectures.**
- fdsdk's CI runs native builders for x86_64, i686, aarch64, ppc64le, riscv64 and loongarch64 ([.gitlab-ci.yml](https://gitlab.com/freedesktop-sdk/freedesktop-sdk/-/raw/master/.gitlab-ci.yml)).
- On aarch64 it builds everything, boots a desktop VM in CI (`desktop_systemd_vm_aarch64`, marked `allow_failure`), and runs a weekly reproducibility rebuild (`reproducible_aarch64`). I read these jobs in the 26.08.6 tree.
- GBM's CI has `build-aarch64`, `live-image-aarch64` and `s3-image-aarch64` jobs on every pipeline. Its OCI images (`deploy-oci`) are pushed for x86_64 only.
- GNOME OS publishes aarch64 nightly and 51.2 ISOs, and an aarch64 sysupdate repository ([CI outputs](https://os.gnome.org/docs/ci-outputs.html)). The openQA tests run on x86_64 only. The aarch64 builder uses 64 KB pages, which forces WebKit's JIT off ([project.conf](https://gitlab.gnome.org/GNOME/gnome-build-meta/-/raw/master/project.conf)). "Improved support for ARM hardware" is still listed as ongoing work ([GNOME OS Preview](https://blogs.gnome.org/adrianvovk/2026/10/16/gnome-os-preview/)).
- Summary: aarch64 is built and published upstream, and boot-tested in a VM, but it is less tested than x86_64.

**Cadence and support.**
- fdsdk has one major release a year at the end of August, supported for two years. Stable releases are "expected … once a month" ([release timeline](https://freedesktop-sdk.gitlab.io/documentation/wiki/Releases.html)). In practice 26.08.0 through 26.08.6 shipped between 2026-09-01 and 2026-12-02, every 2–5 weeks ([releases API](https://gitlab.com/api/v4/projects/freedesktop-sdk%2Ffreedesktop-sdk/releases)).
- GBM keeps a branch per GNOME release. gnome-49, -50 and -51 all had commits this week.
- GNOME OS has no stated support period and "explicitly [does] not promis[e] updates in perpetuity" ([Preview](https://blogs.gnome.org/adrianvovk/2026/10/16/gnome-os-preview/)).

**Security fix latency.** The research agent compared fdsdk release dates with upstream fix dates and Fedora Bodhi "stable" dates:

| Upstream fix | fdsdk release | Fedora stable |
|---|---|---|
| OpenSSL 3.5.8, 2026-08-25 | +7 days (26.08.0); +21 days (25.08) | +8 days (F44); +16 days (F43) |
| OpenSSL 3.5.9 (one High CVE), 2026-09-29 | +14 days (25.08); +22 days (26.08) | +4 days (F44); +17 days (F43) |
| OpenSSH 10.6, 2026-10-06 | +7 days (25.08); +15 days (26.08) | +18 days (F44); +22 days (F43) |
| OpenSSL Low CVEs, 2026-11-10/17 | +13 to 20 days (26.08.5); not in 25.08 yet | not shipped yet in F43/F44 |

Sources: [fdsdk tags](https://gitlab.com/api/v4/projects/freedesktop-sdk%2Ffreedesktop-sdk/repository/tags), [Bodhi openssl](https://bodhi.fedoraproject.org/updates/?packages=openssl), [Bodhi openssh](https://bodhi.fedoraproject.org/updates/?packages=openssh), [OpenSSL vulnerabilities](https://openssl-library.org/news/vulnerabilities/).

- So fdsdk is comparable to Fedora for userspace, not consistently faster or slower.
- The kernel is different. fdsdk follows the newest stable series (26.08.6 ships v7.3.7) and bumps it inside its monthly releases. Fedora 44 shipped 7.3.x point releases 2–9 days after upstream ([Bodhi kernel](https://bodhi.fedoraproject.org/updates/?packages=kernel&releases=F44)). Dakota tracks its own kernel element (now v7.3.8, which reached Dakota stable four days after upstream). Its stable image also once went from 7.3.1 straight to 7.3.7, about 25 days without point releases ([releases](https://github.com/projectbluefin/dakota/releases)).
- Neither fdsdk nor GNOME OS has a security team or advisory process. fdsdk has no `SECURITY.md`, and fixes appear only as release-note lines. GNOME's volunteer security tracker stopped on 2026-11-01, and "Currently nobody else is tracking GNOME security issues" ([blog](https://blogs.gnome.org/mcatanzaro/2026/07/20/some-changes-to-gnome-security-tracking/)).
- Both projects do run automated CVE reports from their SBOMs (`cve_report` CI jobs; [GBM release contents](https://gnome.pages.gitlab.gnome.org/gnome-build-meta/release-contents.html)). That is a scanner, not a response team.

**Governance and funding.**
- fdsdk calls itself community-developed. Codethink assigns engineers' time and provides build machines; OSUOSL and the RISC-V foundation provide hardware; 56 contributors are credited for 26.08 ([announcement](https://discourse.flathub.org/t/freedesktop-sdk-26-08-0-released/12725)). There is no foundation or governance document. Maintainer count: **(unverified)**.
- GNOME OS's sysupdate and homed work was funded by the Sovereign Tech Fund's 2023/24 grant to GNOME ([report](https://blogs.gnome.org/tbernard/?p=10486)). A 2025/26 grant for it: **(unverified)**.

**Public caches.**
- fdsdk's `cache.freedesktop-sdk.io:11001` is "publicly available for read-only access" and on by default ([getting started](https://freedesktop-sdk.gitlab.io/documentation/getting-started/)).
- GNOME's `gbm.gnome.org:11003` is "populated on every build" ([CI outputs](https://os.gnome.org/docs/ci-outputs.html)).
- Neither publishes a usage policy, rate limit or SLA. Bluefin reported fdsdk's cache timing out intermittently and added its own as a failover ([PR](https://github.com/projectbluefin/ghostscript-printer-app/pull/41)).
- The rule for downstreams follows from cache keys. You can pull anything whose element, sources and entire dependency chain match upstream exactly. You must build anything you patch, anything that depends on something you patch, and anything signed with your own keys. Using your own Secure Boot keys with GBM "rebuild[s] all components" that are signed ([contributing-os](https://gnome.pages.gitlab.gnome.org/gnome-build-meta/docs/contributing-os.html)).

### 4.3 What a non-GNOME derivative needs

I searched the element trees of fdsdk 26.08.6 and GBM `gnome-51` for each component we need:

| Component | In fdsdk | Only in GBM | Ours to write |
|---|---|---|---|
| Kernel (`components/linux.bst`, stable series) and config | ✅ | | Our config delta and our signing certificate (an override, as Dakota does) |
| linux-firmware, sof-firmware, wireless-regdb | ✅ | | |
| systemd, systemd-boot, ukify, homed | ✅ (GBM overrides systemd with a git build) | | |
| Mesa (`extensions/mesa`, `vm/mesa-default.bst`) | ✅ | | |
| PipeWire, WirePlumber | ✅ | | |
| NetworkManager, iwd, wpa_supplicant, ModemManager | ✅ | GBM adds VPN plugins | |
| Podman, crun, conmon, netavark, aardvark-dns, passt, fuse-overlayfs, containers-common, catatonit, skopeo | ✅ | | buildah is absent |
| Flatpak, xdg-desktop-portal | ✅ (GBM overrides with git builds) | | |
| composefs, ostree | ✅ | | |
| bootc | | ✅ `gnomeos-deps/bootc.bst` | Or our own element (Dakota carries a newer one) |
| shim | ✅ built from source, unsigned (`shim-maybe.bst`) | ✅ GNOME OS's | Fedora's signed binary, if we follow Dakota |
| fwupd, plymouth, polkit, bluez, cups, avahi, tpm2-tools, cryptsetup, btrfs-progs | ✅ | | |
| Fonts (Noto, Noto CJK, emoji, DejaVu) | ✅ | Cantarell | |
| Xwayland | ✅ | | |
| GTK 4 and libadwaita (for the GTK theme work) | | ✅ | Or bundle them; Flatpak apps bring their own runtime |
| Installer | | GNOME OS placeholder | ✅ |
| A greeter and session | Weston example only | GDM, GNOME Shell | ✅ (our compositor anyway) |

- fdsdk already ships a reference non-GNOME desktop image: `vm/desktop`. It is a stack of the kernel, firmware, systemd (with homed first-boot), Podman, Flatpak, PipeWire, systemd-networkd (NetworkManager is a separate fdsdk element), fwupd, plymouth, Mesa, Xwayland and Weston, and it is the image the aarch64 desktop VM CI job boots ([BOOTABLE_IMAGES.md](https://gitlab.com/freedesktop-sdk/freedesktop-sdk/-/blob/master/BOOTABLE_IMAGES.md); element list read from `elements/vm/desktop/deps.bst`). It is the natural starting point, not GNOME OS.
- **Who ships a non-GNOME OS this way:**
  - KDE Linux's BuildStream edition is "ready for testing". It junctions fdsdk, then uses mkosi to make a UKI and sysupdate images, not bootc. It has no visible aarch64 build ([invent.kde.org](https://invent.kde.org/packaging/kde-buildstream), [Linuxiac](https://linuxiac.com/kde-linux-gains-virtualbox-support-buildstream-edition-ready-for-testing/)).
  - Small hobby bootc images exist: Zirconium Hawaii with Niri, krytis, mercury, monostroma.
  - The tuna-os images junction Dakota and pull about 1,190 of 1,210 elements from Bluefin's cache, on x86_64 ([template](https://github.com/tuna-os/bst-image-template)).
  - carbonOS is dormant.
  - None of these is a released product.

### 4.4 Reproducibility

**D-PIN (all inputs pinned).**
- This is BuildStream's normal mode. Every source has a `ref` (git commit, tarball hash, OCI digest), and cache keys fold in every dependency's key ([cache keys](https://apache.github.io/buildstream/arch_cachekeys.html)).
- fdsdk sets a fixed `SOURCE_DATE_EPOCH` (1320937200) and fixes kernel build timestamps (`KBUILD_BUILD_TIMESTAMP` in `components/linux.bst`).
- The toolchain bootstrap starts from a pinned binary "seed" image (`bootstrap/base-sdk/binary-seed-aarch64.bst`, a Docker image from fdsdk's registry pinned by digest). So this is "from source above a binary seed", not a full-source bootstrap like StageX.

**D-BIT (bit-for-bit).**
- fdsdk added `buildstream-reprotest` in 25.08. It rebuilds the graph without caches and diffs with diffoscope; a full run takes 5–15 hours ([Codethink](https://www.codethink.co.uk/articles/2026/assessing-the-reproducibility-workflow-in-freedesktop-sdk.html)).
- It runs weekly on both architectures. x86_64 and aarch64 passed on 2026-12-05; aarch64 failed on 11-28 ([job](https://gitlab.com/freedesktop-sdk/freedesktop-sdk/-/jobs/18668587412)).
- What a "pass" covers (every element identical, or the job completing), and any percentage: **(unverified)**.
- Nobody publishes image-level bit-for-bit results for GNOME OS or Dakota. GNOME OS's OCI images do carry a fixed creation date of 2011-11-11, and Dakota's carry the build date.

**The trade-off.** On the from-source route, a non-reproducible element is ours to fix by patching it. But a patch to an fdsdk element changes its cache key and the key of everything that depends on it, so we lose public cache hits for that subtree. Dakota's four fdsdk patches show this: linux-firmware, ffmpeg and the OCI builder all miss the public cache (section 5). Reproducibility fixes belong upstream, and then we wait for a release.

### 4.5 A hybrid: BuildStream base, Containerfile product layer

**The shape.**
1. A BuildStream project builds `base.oci`: fdsdk plumbing, kernel, bootc and boot chain, with no product code.
2. A multi-stage Containerfile builds our Rust desktop in a stage `FROM docker.io/freedesktopsdk/sdk:26.08` (fdsdk publishes multi-arch SDK images for arm64, amd64, ppc64le and 386; I checked with `skopeo`). Those are the same libraries, at the same versions, as the base.
3. The final stage is `FROM` the base by digest, with `COPY --from=` of the build output plus config, then `bootc container lint`.

**Constraints.**
- The base has no package manager, so `RUN dnf install` style steps are impossible. Anything not in the base must be built in an earlier stage or added to the BuildStream base. In practice the Containerfile becomes "compile our code, copy it in, lint". That satisfies "Dockerfile-type config" for the product layer only; the OS itself is still BuildStream YAML (Q34).
- Dakota, Zirconium and krytis already finish with Podman steps after BuildStream (export, chunkah, lint), so the hand-off works.

**Reproducibility of the hybrid.**
- The base is as reproducible as the BuildStream graph.
- The Containerfile layer needs `SOURCE_DATE_EPOCH`, `--rewrite-timestamp`, a pinned SDK image digest, vendored Cargo dependencies, and a deterministic `COPY`. Those are the same techniques the Fedora route needs, on a much smaller layer.
- A bit-for-bit claim then has two parts: the base (BuildStream, checked with reprotest) and our layer (checked by building twice and diffing). Rechunking with chunkah must also be deterministic.

**Precedent.** I found no one publishing exactly this pattern as a product. Zirconium Hawaii and krytis use a thin `FROM localhost/<bst output>` Containerfile. GNOME's `quay.io/gnome_infrastructure/gnome-build-meta:gnomeos-*` images are bootc-labelled, but "not a supported distribution channel… no plans", expire after two weeks, and are x86_64 only ([contributing-oci.md](https://gitlab.gnome.org/GNOME/gnome-build-meta/-/blob/master/docs/contributing-oci.md)), so they cannot be our `FROM`.

### 4.6 What we would own that Fedora owns today

| Area | Recurring work on the from-source route | On Fedora bootc |
|---|---|---|
| Kernel | Track stable point releases (roughly weekly). Rebuild on both architectures with our config and certificate, then boot-test both. Carry config deltas across fdsdk bumps (Dakota keeps vendored copies of fdsdk's kernel scripts in sync by hand at every bump). Triage kernel CVEs ourselves. | Fedora kernel team; we rebuild the image. |
| Firmware | Bump `linux-firmware` (unpatched, it comes from the cache). | Fedora package. |
| Secure Boot signing | Hold a private key in CI secrets on an isolated signing runner (Dakota separates build and sign pools so the key never reaches the shared cache). Sign kernel, modules, systemd-boot and fwupd's EFI binary on every build. Pin Fedora's shim and bump it on SBAT revocations. Support users through MOK enrollment failures. Our own shim review would add a review by the shim-review board, a Microsoft submission, and a key held in an HSM (hardware security module): a multi-month project, likely more. | None, except the Nvidia MOK. |
| Nvidia | Build open modules from each driver release against our kernel on every kernel bump; sign them. aarch64 Nvidia: write it. | akmods-style build, MOK for Nvidia users (same core work). |
| Installer | Write and maintain one (partitioning, LUKS/TPM, key enrollment, bootc install). | Anaconda or bootc-image-builder ISO; customize. |
| Hardware quirks | Kernel config, udev rules and firmware issues reported by users are ours; fdsdk is aimed at VMs and the Flatpak runtime, not at laptops. Dakota's issue tracker shows HP boot failures, TPM unlock and fingerprint-reader problems. | Fedora's maintainers and bug tracker take most of it. |
| Security | Watch fdsdk releases (2–5 weeks apart), CVE reports from the SBOM, and kernel releases. Decide whether to patch ahead of upstream: patching costs cache hits. | Fedora updates daily; we rebuild. |
| Base bumps | fdsdk minor release monthly, major yearly (two-year support). | Fedora rebase every six months. |
| Build infrastructure | Run an artifact cache (BuildStream CAS) we can push to, because GitHub's Actions cache (10 GB per repo) cannot hold a graph like this. Dakota runs a dedicated server. | Container registry only. |

### 4.7 Updates and state

- **Dakota** delivers with bootc, using the composefs backend: the live ISO lays out "a bootc composefs install", with fs-verity enabled at install (docs/live-iso.md). `/etc` and `/var` have bootc's default semantics: `/etc` persists with a three-way merge, `/var` persists, and `/home` lives under `/var`. GBM's OCI integration sets `[composefs] enabled = yes` and a read-only sysroot (`files/oci/prepare-root.conf`) but does not set `etc.transient`. I found no transient-`/etc` setting in Dakota.
- **GNOME OS proper** uses systemd-sysupdate. Its partitions are an EFI system partition, A/B `/usr` partitions each with a verity partition, and a TPM-encrypted btrfs root. Updates install a new `/usr` and a UKI with boot counting, and two versions stay installed ([GBM `files/secure-repart-config`](https://gitlab.gnome.org/GNOME/gnome-build-meta/-/tree/master/files), [using](https://os.gnome.org/docs/using.html)).
  - Its `/etc` is a writable, persistent confext overlay, so it is not empty or hermetic.
  - systemd-homed is not used yet: the merge request is a draft ([MR 2681](https://gitlab.gnome.org/GNOME/gnome-build-meta/-/merge_requests/2681), [hardening](https://os.gnome.org/docs/hardening.html)).
  - A factory-reset mechanism: **(unverified)**, none found.
- **What this means for "all mutable state under home".** Neither upstream does it; we build it either way.
  - The from-source route helps at the margins. There is no SELinux labelling to fight. We choose systemd's build options. fdsdk's desktop example already enables homed first-boot. We can ship an image whose `/etc` is generated at boot.
  - It hurts at one point: if we choose GNOME OS's sysupdate model instead of bootc, we lose OCI-registry updates. So keep bootc.
- **The state model is not a deciding factor between the two bases.**

## 5. Spike log (aarch64, 2026-12-10/11)

**Setup.**
- A new OrbStack machine `dakota-spike` (Fedora 44, arm64, 9 vCPU, 15 GB RAM) on the owner's Apple Silicon Mac. Nothing was installed on the Mac.
- Inside the machine: `podman`, `git`, `just`, `skopeo`, `make`, `openssl`, `efitools` and `sbsigntools` from Fedora.
- BuildStream ran in fdsdk's `bst2` container: `registry.gitlab.com/freedesktop-sdk/infrastructure/freedesktop-sdk-docker-images/bst2`, digest `sha256:3a5e8b28…`, arm64, 2.09 GB, BuildStream 2.8.2, buildbox-casd 1.4.33. It ran as rootful Podman with `--privileged --device /dev/fuse`, the same as Dakota's Justfile.
- Inputs: Dakota at `64e666b` (2026-12-10 23:17 UTC); fdsdk tag `26.08.6`; GBM tag `51.2`.

**Step (a): set up and fetch. Result: works.**
- `bst --option arch aarch64 show oci/bluefin.bst` fetched both junctions and the plugins and loaded 1,250 elements in 7.6 seconds.
- The image's closure is 1,209 elements: 719 fdsdk, 357 GBM, 133 Dakota.
- Dakota needs no credentials to read its caches; both `gbm.gnome.org:11003` and `cache.projectbluefin.io:11001` answered anonymously.

**Step (b): what resolves from public caches without building.** I used `bst artifact show --deps all`, which asks the configured remotes:

| Target (aarch64) | Elements | Available in public caches | Not cached (must build) | Check took |
|---|---|---|---|---|
| Dakota `oci/bluefin.bst` (default variant, unsigned) | 1,209 | 1,043 (86.3%) | 166 | 2 m 53 s |
| Dakota `oci/bluefin.bst`, **x86_64** for comparison | 1,209 | 1,201 (99.3%) | 8 (Dakota elements changed in the newest commit) | about 3 min |
| GNOME OS `oci/gnomeos/image.bst` (GBM 51.2, upstream "snakeoil" keys) | 1,133 | 1,107 (97.7%) | 26 | 1 m 31 s |
| fdsdk `vm/desktop/virt.bst` (fdsdk 26.08.6, Weston desktop VM) | 759 | **759 (100%)** | 0 | 37 s |

- **Dakota's 166 misses on aarch64** fall into three groups:
  - All 133 of Dakota's own elements, because Bluefin's cache has no aarch64 artifacts newer than September.
  - 6 fdsdk elements that Dakota patches, or that depend on a patch: `linux-firmware`, `ffmpeg`, `gstreamer-libav`, `libp11`, `oci-builder`, `platform`.
  - 27 GBM elements whose keys change through Dakota's overrides, including `gnome-shell`, `evolution-data-server`, `gnome-builder`, `libvirt` and the initramfs.
  - The kernel (`core/linux-fdsdk.bst`) and its modules are among them. Dakota's module-signing certificate is an input to the kernel, so only Dakota's own cache can ever hold it. On x86_64 it does; on aarch64 it does not.
- **The x86_64 comparison is the key contrast.** Dakota's own CI keeps 99.3% of the x86_64 graph in caches. The 86.3% on aarch64 is not a platform gap: the missing part is exactly what Dakota alone builds and stopped building for aarch64 in September.
- **GNOME OS's 26 misses** are all composition steps (OS release file, initramfs and OCI layer assembly), because GNOME's CI pushes OCI images for x86_64 only. No package compilation.

**Step (c): build.**

*Full Dakota image (stopped by me).*
- I started `bst build oci/bluefin.bst` for aarch64 at 23:45:40 UTC.
- In 21 minutes it pulled 134 artifacts (9.7 GB) from `gbm.gnome.org` at 2.3–9.6 MB/s (average about 7.5 MB/s), and built 5 small local elements (the module certificate, sandbox tools, the patched OCI builder and two Dakota tools).
- I stopped it at 00:07 because the 166 local builds (GNOME Shell, the kernel, Boost, libvirt, ffmpeg, Ghostty and its Zig toolchain, and more) would not fit the time box. Pulling the remaining roughly 900 artifacts at the measured rate would itself take an hour or more.

*Kernel only, `core/linux-fdsdk.bst`.* This measures the piece every from-source derivative must build per architecture.

**Result: the kernel did not finish compiling.**

Fetching:
- The kernel's source (Dakota's own pin, v7.3.8) was not in GNOME's source cache. It came from Bluefin's cache in 6 min 57 s.
- Its build dependencies came from the cache. LLVM alone took 11 min 14 s to pull, and Rust 6 min 45 s.

First attempt, started 00:25:18, alongside the GNOME OS pull:
- Staging dependencies took 52 s.
- Integrating the sandbox took 6 min 37 s. This runs `ldconfig` and `update-ca-trust` inside the BuildStream sandbox over FUSE.
- Configuration with fdsdk's config script was still running when I paused it at about 00:48.

Second attempt, started 01:01:53, alone:
- Integrating the sandbox took more than 19 minutes.
- I stopped it at 01:21. At that point the coordinator reported that the shared OrbStack VM was out of memory: 16 GB shared by seven machines that were all building, 8 GB of swap in use, and a load average of about 95 on 9 CPUs.

**So I have no clean aarch64 kernel compile time.** The numbers above measure a starved VM, not the build.

Comparable figures from Dakota's own CI (a research agent read the public run logs):
- **x86_64:** the 7.3.6 → 7.3.7 bump rebuilt the kernel in 31 min 39 s on Bluefin's 16-core/32-thread Ryzen server, alongside a second kernel ([run 46655709552](https://github.com/projectbluefin/dakota/actions/runs/46655709552)). That run took 64 minutes end to end.
- **aarch64:** no kernel compile time exists in any log GitHub still keeps. In all 10 runs from 2026-09-12/13, the aarch64 kernel element *failed its configuration check* (`grep -q '^CONFIG_CRYPTO_ZSTD=y$' .config`) after about 2 minutes, before compiling ([run 34765011237](https://github.com/projectbluefin/dakota/actions/runs/34765011237)). The workflow still reported success, because of `continue-on-error`. The same check is still in today's element; whether it now passes on aarch64 is **(unverified)**, because my build did not get that far.
- A GitHub-hosted arm64 runner for public repositories has 4 vCPUs and 16 GB ([docs](https://docs.github.com/en/actions/reference/runners/github-hosted-runners)). Scaling Dakota's x86 figure down to 4 cores suggests 1.5–2.5 hours per aarch64 kernel build on a hosted runner. That is an estimate, **(unverified)**.

*GNOME OS bootc OCI image, `oci/gnomeos/image.bst`.* This is the closest upstream, unmodified bootable OCI target.
- I generated GNOME's public "snakeoil" development keys (`make -C files/boot-keys IMPORT_MODE=snakeoil`) so the signed boot pieces match CI's and come from the cache.
- I started `bst build oci/gnomeos/image.bst` for aarch64 at 00:07:41, running alongside the kernel build, and stopped it at 00:58:29 (51 minutes).
- By then it had pulled 634 of the roughly 1,107 artifacts it needed, and had compiled nothing; it had not reached the 26 composition steps.
- Throughput from `gbm.gnome.org` fell to about 1.5 MB/s while it fetched the two WebKitGTK builds, GCC and gRPC, and the 16 GB machine was swapping (about 5.8 GB of swap in use).
- I stopped it because the remaining pulls would not fit the time box at that rate.
- **The finding:** on the from-source route the bottleneck for a cold aarch64 build from public caches was downloading, not compiling. A cold build needs a fast mirror of the caches we depend on.

**Step (d): `bootc container lint`.**
- None of my builds produced an OCI image, so I linted the newest published from-source aarch64 image instead: `ghcr.io/projectbluefin/dakota:aarch64`, built 2026-09-02.
- The pull took 28 minutes: one 3.22 GB zstd layer, 8.63 GB once unpacked.
- `bootc container lint`, using the image's own bootc 1.16.10, **passed**: 11 checks passed, 1 skipped, 2 warnings, exit code 0.
  - The warnings: build leftovers in `/tmp` (`/tmp/.cache`, `/tmp/.cmake/packages/gflags`), and a `pulse-access` group in `/etc/group` with no sysusers.d entry.
- So a BuildStream-built aarch64 image is a structurally valid bootc image. Whether it boots was not tested, by me or by Dakota.

**Disk and resources.**
- The spike machine peaked at 49.3 GB, as reported by `orb list` (BuildStream caches, the `bst2` image and the pulled Dakota image), against a 60 GB budget.
- The OrbStack VM is shared by every machine on this Mac. During the spike, seven machines were building at once, so every timing above is pessimistic for the compile and integration steps. Download rates were limited by the remote caches, not by the VM.

**Spike summary.** In about 1 hour 45 minutes of wall-clock time I got:
- full graph resolution;
- cache-coverage counts for three targets;
- about 30 GB of artifacts pulled into BuildStream caches;
- a lint pass on a published aarch64 image.

I did not get a locally built image or a kernel compile time. Pulling from public caches was the binding constraint: 2–10 MB/s, about 1,100 artifacts per image. The second constraint was building inside a memory-starved shared VM.

**Comparison with the Fedora route.** The other agent's aarch64 Fedora bootc build in this repository (`build/aarch64.build.txt`, read at 00:05 UTC) took 351 s, producing a 2.81 GB uncompressed image from pinned RPMs.

## 6. Recurring ownership costs, estimated

These are my estimates, in agent and owner time, for the hybrid in section 4.5. They are not measured.

| Task | Frequency | Effort per occurrence |
|---|---|---|
| Kernel point release: bump, build on both architectures, boot-test both, sign, publish | About weekly | Compute: about 30 minutes on a 32-thread server (Dakota, x86_64), and an estimated 1.5–2.5 hours on a 4-vCPU hosted arm64 runner (unverified). People: a review plus a boot check. Real-hardware testing needs the owner. |
| fdsdk stable bump: junction ref, re-sync kernel config helpers, rebuild what misses the cache | Every 2–5 weeks | Hours of agent time, plus CI time |
| fdsdk major bump | Yearly | Days (ABI changes, element renames, our overrides) |
| Nvidia driver bump and rebuild per kernel | Monthly, plus on every kernel bump | Hours; regressions as in Dakota #1897 |
| Shim pin bump on SBAT revocation | A few times a year | Hours, plus a boot test with Secure Boot on |
| User Secure Boot enrollment support | Every new user | Documentation and installer polish; failure reports such as Dakota #1921 and #1936 |
| CVE triage from SBOM reports between fdsdk releases | Weekly | An agent can do the scan; deciding to patch ahead of upstream is a judgement call |
| Cache server operation | Continuous | A server to pay for and keep up; Dakota's history shows weeks of instability |
| Installer maintenance | Ongoing | Ours alone |

## 7. Risks

| Risk | Likelihood / impact | Mitigation |
|---|---|---|
| Public caches slow, down or rate-limited (no policy or SLA). Measured at 2–10 MB/s. | Medium / high: cold builds become days | Mirror everything we use into our own cache; pull through it. |
| A patch to fdsdk forces large local rebuilds | High if we patch / high | Do not patch fdsdk; push fixes upstream and wait for releases. |
| Every user must enroll a key; some firmware breaks or users fail the MOK step | Certain / medium | Installer-driven enrollment, clear documentation, an unsigned fallback boot path. |
| Kernel regressions on hardware we cannot test (aarch64 laptops especially) | Medium / high | VM boot tests on both architectures in CI; a small real-hardware matrix; keep the previous deployment (bootc rollback). |
| aarch64 lags x86_64 upstream (no openQA, 64 KB page quirks) | Medium / medium | Our own aarch64 boot tests; report upstream. |
| Upstream capacity: fdsdk relies on a few Codethink engineers and volunteers; GNOME security tracking is unstaffed | Low–medium / high | We depend only on fdsdk, not GBM; budget for CVE patching ourselves. |
| Fedora's shim policy changes, or using it for a non-Fedora OS is objected to (unverified either way) | Low / high | Fall back to setup-mode enrollment (GNOME OS model), or apply for our own shim later. |
| The project spends months on base work instead of the desktop, as Dakota did | Medium–high / high | Time-box the switch; adopt only if the two-week plan below meets its exit criteria. |

## 8. The first two weeks of a switch (to the hybrid)

Adopted as the plan by D19, with the product layer as BuildStream elements instead of a Containerfile (D18) and caching as in D20 and D105.

**Week 1: a booting base on both architectures.** **Done in part; results in [08](08-base-build.md).** Items 1 and 2 met their exit criteria. Item 3: the image is built and linted, but moves between jobs as a workflow artifact, not through GHCR. Item 4: both architectures reach a login prompt, x86_64 under KVM in CI and aarch64 under HVF on the owner's Mac; the aarch64 boot under TCG in CI did not finish, and aarch64 is boot-tested on the Mac for now (D104).
1. Create a BuildStream project that junctions fdsdk `26.08.6`, unpatched. Start from `vm/desktop`'s dependency list minus Weston. Add bootc (copy GBM's element) and fdsdk's `build-oci` composition. Exit: `bst artifact show` reports more than 95% cached on both architectures.
2. Override the kernel element with our certificate and config delta, and build it natively on GitHub's `ubuntu-24.04-arm` and `ubuntu-24.04` runners. Measure time and disk. Exit: both finish within the job limit without a self-hosted runner.
3. Export to an OCI image, run `bootc container lint`, and push to GHCR as a multi-arch manifest.
4. Boot both architectures under QEMU: x86_64 with KVM in CI; aarch64 under TCG in CI and with HVF on the owner's Mac (Q30). Exit: reaches `multi-user.target`.

**Week 2: the product layer, signing and the comparison.** **Done in part, on x86_64 only; results in [08](08-base-build.md).** Item by item:
- Item 1, the stand-in Wayland session: not done; spec 08 does not report it.
- Item 2, signing: done differently. On x86_64, in GitHub Actions, our own kernel with every module signed and lockdown on, one signed UKI and a signed systemd-boot boot under Secure Boot with throwaway test keys enrolled directly in the firmware's db; every judged tamper test passes ([08](08-base-build.md) sections 7 to 9). No shim and no MOK were used. aarch64 images are built but not sealed or booted this week (D104).
- Item 3, our cache: done (D105, [08](08-base-build.md) section 4.2). A warm rebuild after a kernel bump was not measured: a timed kernel bump is not done.
- Item 4: spec 08 does not report fdsdk's `buildstream-reprotest`. Our own comparison ran on x86_64: two cold builds on separate runners (`repro.yml`, [08](08-base-build.md) section 11).
- Item 5, the comparison with the Fedora slice: not done; spec 08 does not report it.

1. Add a BuildStream element that builds a stand-in Wayland session against freedesktop-sdk and puts it into the image (no Containerfile, D18). Build twice and diff.
2. Sign the kernel, modules and systemd-boot with a test key. Chain from Fedora's pinned `shim-x64` and `shim-aa64`. Test MOK enrollment under OVMF and AAVMF with Secure Boot on.
3. Keep our own elements' build results between runs with GitHub's built-in cache (D105) and measure a warm rebuild after a kernel bump.
4. Run fdsdk's `buildstream-reprotest` on our graph for one architecture.
5. Write the comparison against the Fedora slice: build time, image size, bit-for-bit status, Secure Boot UX, and the open-ended work in section 4.6.

**Exit criteria for adopting the switch:** both architectures boot from GHCR images built entirely in GitHub Actions (with the public caches and GitHub's built-in cache, D20, D105); the Secure Boot chain works with one enrollment step; our layer rebuilds bit-for-bit; a kernel bump goes from tag to signed image in under a day.

**Exit criteria after week two** ([08](08-base-build.md); every result from GitHub Actions, with throwaway test keys):
- **Both architectures boot from GHCR images built entirely in GitHub Actions: not met.** The images are built entirely in GitHub Actions with the public cache and GitHub's cache, but nothing is published to a registry; images move between jobs as workflow artifacts ([08](08-base-build.md) section 2). The sealed image boots on x86_64. aarch64 is built but not booted in sealed form (D104, [08](08-base-build.md) section 17).
- **The Secure Boot chain works with one enrollment step: met on x86_64 with test keys, in a VM.** The firmware's variables are prepared with the test keys enrolled, and the signed chain boots ([08](08-base-build.md) sections 7.3 and 9). Enrollment on a real machine is not tested; neither is aarch64.
- **Our layer rebuilds bit-for-bit: met for the unsigned image with freedesktop-sdk's kernel; not met with our kernel or for the sealed image.** Two pairs of cold builds on separate runners gave identical images down to the OCI manifest digest. Our kernel and the sealed image are not reproducible, because a key is generated in each build or sealing job ([08](08-base-build.md) sections 8.1 and 11). This needs the key-custody choice (Q104).
- **A kernel bump from tag to signed image in under a day: not measured.** A timed kernel bump is not done. Our kernel alone builds in 51 minutes on x86_64 and 43 on aarch64 ([08](08-base-build.md) section 8.2).
- **Resolved on 2026-12-12:** the kernel logged fs-verity errors on correct data; the cause was a btrfs bug in Linux 7.2 to 7.3.7, fixed in 7.3.8, and our 7.3.8 image shows none ([08](08-base-build.md) section 9.1, Q109).

**Decided at the checkpoint (D109, 2026-12-11):** the project stays on the from-source base and does not fall back to the Fedora image, with the criteria above that are not met left as work to do. The owner accepted the orchestrator's recommendation; the orchestrator's view was that none of the unmet criteria points to a dead end. Week two's written comparison against the Fedora slice (item 5) was not done. The Fedora image stays under `reference/` as a comparison baseline.

## 9. What this work left outside the project folder

Inventory as of 2026-12-11 01:30 UTC:

| What | Location | Size | Status |
|---|---|---|---|
| OrbStack machine `dakota-spike` (Fedora 44, arm64) with BuildStream caches, checkouts of Dakota, fdsdk and GBM, the `bst2` image and Dakota's aarch64 image | OrbStack | 49.3 GB at peak (46.5 GB just before deletion) | **Deleted.** Everything in it can be downloaded again, and a follow-up should start from a fresh fdsdk-only project, not these caches. |
| Shallow clones of Dakota, fdsdk and GBM used for reading | The agent session's temporary scratch folder on the Mac (`dakota/`, `up/`) | 26 MB | **Deleted.** |
| Research agents' downloads (Bluefin blog sources, API dumps, fdsdk and GBM config copies) | Same scratchpad (`blog/`, `fd/`, `gbm/`, `tags.json`, `gbm_tree.json`, `paths.txt`, `ci.md`, `rep_x86.log`, `rr.html`) | 2.5 MB | **Deleted.** Attributed to this work by creation time; other files in that scratchpad belong to other sessions and were left alone. |
| A guard script | Same scratchpad (`orbguard.sh`) | under 1 KB | **Deleted.** |
| Spike logs and results worth keeping (cache-coverage listings, build logs, kernel build logs, lint output, timestamps) | Inside the project: `build/from-source-spike/` (gitignored) | 1.4 MB | **Kept.** Evidence for section 5. |

Nothing was installed on the Mac itself.

## 10. Questions only the owner can answer

1. **Bit-for-bit from source: v1 requirement or measured goal?** D10 says goal. If it becomes a requirement, the from-source route is the only one with a credible path for a desktop stack, short of Nix.
2. **Is a key enrollment step for *every* user at install acceptable?** This is Q33, sharpened. Today D13 accepts it for Nvidia users only. The from-source route makes it universal unless we pass shim review ourselves.
3. **Are we willing to run and pay for a build cache server**, and to own the kernel (weekly bumps on two architectures)?
4. **Is a Containerfile that only layers our product on a BuildStream-built base "Dockerfile-type config"?** This is Q34. The OS itself would be BuildStream YAML.
5. **Is depending on Fedora's shim acceptable** after leaving Fedora, or should we plan for setup-mode enrollment or our own shim review?
6. **Timeline tolerance.** Dakota's experience suggests the base work alone can take months. Is it acceptable for the desktop work to wait on it, or must base work run behind the desktop?
7. **Hardware scope for v1** (Q8). The from-source route makes us responsible for kernel and firmware behaviour on every machine we claim to support, especially aarch64 laptops. **Answered in part by D117 (2026-12-11):** the first real hardware is a MacBook Air M5 and a Mac mini M6 on aarch64, a Framework 13 and probably an Alienware desktop on x86_64. The full v1 hardware scope is not set.

## 11. Desktop dependencies checked against freedesktop-sdk 26.08.6

Added by the orchestrator on 2026-12-10, after the switch (D18). The desktop work's provisional list of native dependencies (section 11 of [02-desktop-environment.md](02-desktop-environment.md)) was checked against the element files of tag `freedesktop-sdk-26.08.6`. This is a check by file name and, for Mesa, by build options. Versions, the options each library is built with, and whether an element is part of the default image were not checked.

| Need | In freedesktop-sdk 26.08.6? |
| --- | --- |
| Wayland, wayland-protocols, libxkbcommon, xkeyboard-config | Yes |
| Mesa EGL, GLES, GBM, libdrm | Yes |
| Software rendering: llvmpipe (OpenGL) and lavapipe (Vulkan) | Yes, on both architectures (`extensions/mesa/mesa.yml`) |
| Vulkan loader and headers | Yes (`vulkan-icd-loader`) |
| pixman, fontconfig, FreeType, SQLite, at-spi2-core | Yes |
| D-Bus (daemon and dbus-broker) | Yes |
| libseat, libinput, systemd with udev, libei | Yes |
| Podman with crun, conmon, netavark, aardvark-dns, passt, fuse-overlayfs | Yes (no slirp4netns; passt takes its place) |
| Flatpak, bubblewrap, xdg-desktop-portal (frontend), ostree, composefs | Yes |
| PipeWire, WirePlumber, ALSA, NetworkManager, BlueZ, iwd, wpa_supplicant | Yes |
| Kernel, linux-firmware, shim, sbsigntools, fwupd, tpm2-tss, cryptsetup, btrfs-progs | Yes |
| Fonts: Noto (all hinted families, which covers Arabic, Hebrew, Devanagari and Thai), Noto CJK, Noto Emoji | Yes |
| Rust toolchain, LLVM | Yes |
| OpenSSL, libxcb, libX11 (only if GPUI is chosen) | Yes |
| GTK 3 | Yes |
| Input-method framework (fcitx5, D263) | **No.** Only the client libraries `fcitx5-gtk` and `libibus` are present. Ours to add. |
| JavaScript runtime (Node.js or Bun) | **No.** Ours to add if TypeScript apps go ahead. |
| Orca and a speech synthesizer | **No.** Ours to add if screen-reader output is in scope. |
| GTK 4, libadwaita, Qt | **No.** Not needed on the host if third-party apps run as Flatpaks with their own runtimes; needed only if a host component links them. |
| xdg-desktop-portal-gtk (fallback portal backend) | **No.** |
| bootc | **No.** Expected; to be added as our element. |
| AccountsService, efibootmgr | **No.** |

On aarch64, Mesa's Vulkan drivers do not include the virtio (Venus) driver that the x86_64 build has, so Vulkan inside an aarch64 VM would fall back to lavapipe.

## 12. What counts as a source: published JavaScript packages (decided, D179)

**Decided (2026-12-19, [D179](../decisions/D179-published-javascript-packages-as-sources.md)).** A package published on the npm registry by its own project may be a source of an element when all three hold:

- it is pinned by the hash in our lock file, and the element's list is generated from that lock file, with a check that fails when the two disagree;
- it holds JavaScript text only: no native module, no executable, no WebAssembly. The element's build fails when a package holds any of these;
- its licence is recorded, and shipped when any of its content reaches the image.

Machine code that a package would bring is built from its own source instead (the bundler from Go, the style compiler's parser from Rust). A prebuilt binary inside an element stays refused, as for Node (T231), and so does a bundle made outside the image build and taken in as a file.

**Open.** Nothing here says how many such packages are acceptable; the list is six today.

**One named exception (2026-12-28, [D468](../decisions/D468-zigs-one-compiled-file.md)).** Zig's official source package holds one compiled file, `stage1/zig1.wasm`, from which its compiler is first made. It may be used, pinned by hash and only while building. Nothing of it goes on an image. Another compiled file in a source is asked about again.

**A second one, for the TEST and development images only (2026-12-30, [D570](../decisions/D570-a-ready-made-web-engine-on-the-development-image.md)).** They may carry the ready-made files of the Chromium Embedded Framework, pinned by hash, until our own engine is built. A product image never does.
