# 24. Performance in the manner of CachyOS: what it means for our build

Status: **Desk research, 2026-12-12. Nothing here is measured by us, built, or decided beyond D132,** except section 12 (2026-12-15 to 17), which records start-up changes made and measured in a VM (and, in section 12.8, on the lab desktop), and an inventory of what runs at boot. This spec answers the first step of Q119: read what CachyOS actually ships and why, then turn the direction in D132 into options with their costs. Sources were read on 2026-12-12 unless marked. Every claim carries one of three marks: **(sourced)** read in the primary source or documentation linked beside it; **(search summary)** seen only in a search result or a secondary page, not in the source; **(inferred)** our reasoning from sourced facts; **(unverified)** recalled or reported without a source we could read. Phoronix's pages refused automated reading on that day, so no Phoronix figure in this spec was read in full.

## What is decided

- **D132** (owner, 2026-12-12): performance tuning takes inspiration from CachyOS, compiler flags and scheduler tuning, for the best possible user experience. A direction, not a design.
- **D119**: sleep and power on laptops are not traded for anything. Where speed conflicts with battery or sleep, sleep and power win.
- **D102** ([21](21-boot-integrity.md)): kernel lockdown in `integrity` mode, module signatures enforced, the integrity guarantee. Not negotiable.
- **D10** and the goal in D2: builds stay bit-for-bit reproducible.
- **D18** and the rule in `AGENTS.md`: we do not patch freedesktop-sdk elements, because a change loses the public build cache for everything above it ([07](07-from-source-base.md), [08](08-base-build.md) section 4).
- **D122**: our code is MIT; code from GPL projects is reference only for our own code.
- **D130**: the Framework 13 with the Intel Core Ultra X7 358H is the reference machine for sleep and power.

Everything else in this spec is research, options or a proposal.

## Summary (one page)

**What CachyOS ships.** Packages rebuilt for x86-64-v3, v4 and Zen 4, chosen per machine by asking the dynamic loader which levels it supports. Userspace built with GCC at `-O3` with LTO. Profile-guided builds (PGO) for a few toolchain and interpreter packages, trained during the build; no profile files are committed. No package is BOLT-optimised. The default kernel is EEVDF with CachyOS's tuning, built with Clang ThinLTO, at 1000 Hz, full tick-less mode and full preemption; AutoFDO and Propeller profiles are applied outside the public build recipes. Variants carry BORE. sched-ext schedulers are offered at run time. A settings package sets sysctls, I/O schedulers, zram, systemd limits and a process-priority daemon (section 1).

**What the gains are.** Most are the project's own claims without published method. The best independent evidence is about processor levels: Canonical rebuilt Ubuntu for x86-64-v3 and found "around 1%" for most packages, more for numerical ones; Red Hat chose v3 for RHEL 10 while saying it could not show gains for most of its software. CachyOS claims 5% to 20%. No independent measurement was found for its kernel profiles, its settings, or its battery life. scx_lavd has power and frame-rate figures, all from its developers (section 1.7).

**What our build looks like today.** freedesktop-sdk 26.08.6 builds everything with GCC 16.2 at `-O2`, the plain x86-64 baseline on x86_64 and Armv8-A on aarch64, frame pointers kept, LTO on for meson elements (Mesa excepted). It offers one supported switch, an experimental `x86_64_v3` project option, which changes the compiler's default at bootstrap and therefore rebuilds every element. Our kernel already has, by inference from its configuration: 1000 Hz on x86_64 and 250 Hz on aarch64, tick-less idle, lazy preemption, sched-ext built in, MGLRU, zswap on, BFQ available (section 2).

**The renderers do not need a higher baseline.** pixman, llvmpipe and vello_cpu all choose their fast paths at run time from CPU detection. A higher build baseline would speed up only their plain C or Rust code around those paths. pixman has no AVX2 path at all (section 4). This removes the strongest reason for raising the minimum processor level.

**sched-ext works under our lockdown, by reading the source.** Lockdown in `integrity` mode blocks BPF writes to user memory, which no scx scheduler uses. It does not block BPF reads of kernel memory, which every scx scheduler uses on its exit path; those are blocked only in `confidentiality` mode. Loading needs root-level capabilities (CAP_BPF and CAP_PERFMON), no kernel module. Not tested (section 5.3).

**Recommendation (ours, section 8).** Spend effort where it is cheap and where a user can feel it: the kernel and the scheduler, measured on the Framework 13 first. Keep the base at freedesktop-sdk's baseline and do not set a higher minimum processor level now. Try Clang ThinLTO with AutoFDO on our kernel, with the profile as a pinned file. Offer scx_lavd as an optional, measured scheduler; do not carry BORE until a measurement says it is worth it. Write our own system settings, using CachyOS's list as a checklist, and reject the ones that cost power. Rebuild selected libraries only into glibc's hardware-capability directories, and only where a measurement shows a hot spot.

## 1. What CachyOS ships, and the measured effect

Read from CachyOS's repositories at these commits: linux-cachyos `5f92263` (2026-12-11), CachyOS-Settings `984681c` (2026-12-07, package 1.4.9), CachyOS-PKGBUILDS `be8c91e` (2026-12-12), cachyos-repo-add-script `5b27dc1` (2026-11-12). Shallow copies are under `build/perf-study/cachyos/`, read as data only.

### 1.1 Repository levels and how a machine gets one

- Four levels: generic `x86-64`, `x86-64-v3`, `x86-64-v4` and `znver4` (Zen 4 and 5), each with its own `cachyos-vN`, `cachyos-core-vN` and `cachyos-extra-vN` repositories (sourced: [linux-cachyos README](https://github.com/CachyOS/linux-cachyos/blob/master/README.md), [wiki, optimised repositories](https://wiki.cachyos.org/features/optimized_repos/), updated 2026-11-14). The README calls each a "full package set"; whether that means all of Arch's core and extra was not established.
- znver4 packages are labelled `x86_64_v4` and served from the v4 mirror list (sourced: [docker-makepkg znver4 makepkg.conf](https://github.com/CachyOS/docker-makepkg/blob/HEAD/docker-makepkg-znver4/makepkg.conf)).
- No aarch64 builds (sourced for the repo script and wiki, which are x86 only; search summary for [the forum](https://discuss.cachyos.org/t/arm-future-for-cachyos/727)).
- **How a level is picked.** The repo script runs `/lib/ld-linux-x86-64.so.2 --help` and looks for `x86-64-v4 (supported, searched)` and so on; for Zen it runs `gcc -march=native -Q --help=target` and looks for `znver4` or `znver5`. Order: znver4, then v4, then v3 (sourced: [cachyos-repo.sh](https://github.com/CachyOS/cachyos-repo-add-script/blob/develop/cachyos-repo.sh), lines 106 to 178). The wiki warns that some Intel 12th-generation processors report v4 but cannot run AVX-512 (sourced: wiki above).
- The README's table of which processors each level covers is wrong (it puts Nehalem at v3 and Haswell at v4); do not cite it (sourced: README lines 235 to 236, compared with the psABI in section 3).

### 1.2 Compiler and linker flags

From the public build containers (sourced: [CachyOS/docker-makepkg](https://github.com/CachyOS/docker-makepkg), last pushed 2025-04-09):

- `CFLAGS="-march=<level> -mtune=generic -O3 -pipe -fno-plt -fexceptions -Wp,-D_FORTIFY_SOURCE=3 -Wformat -Werror=format-security -fstack-clash-protection -fcf-protection -mpclmul"` (znver4 uses `-march=znver4` and no `-mtune`).
- `CXXFLAGS="$CFLAGS -Wp,-D_GLIBCXX_ASSERTIONS"`; `LDFLAGS="-Wl,-O1 -Wl,--sort-common -Wl,--as-needed -Wl,-z,relro -Wl,-z,now -Wl,-z,pack-relative-relocs"`; `LTOFLAGS="-flto=auto"`, with `lto` and `!debug` in `OPTIONS`.
- `RUSTFLAGS="-C opt-level=3 -C target-cpu=<level> ..."` (znver4 uses `x86-64-v4` for Rust).
- GCC for userspace; Clang per package (the kernel, LLVM). No frame pointers, unlike Arch. No mold or lld.
- **Caveat:** CachyOS's devtools fork has an `x86_64_v3.conf` with `-O2` and frame pointers, like Arch's (sourced: [devtools x86_64_v3.conf](https://github.com/CachyOS/devtools/blob/master/config/makepkg/x86_64_v3.conf)). Which of the two the live builders use is **unverified**.
- The `makepkg.conf` shipped to users for local builds uses `-march=native -O3` and `target-cpu=native` (sourced: CachyOS-PKGBUILDS `pacman/makepkg.conf`, `rust.conf`).

### 1.3 LTO, PGO, BOLT, AutoFDO

- **Userspace PGO, trained during the build** (sourced: CachyOS-PKGBUILDS at `be8c91e`): LLVM and Clang 23.1.7 (two-stage instrumented PGO plus ThinLTO, trained by building LLVM and a Linux `x86_64_defconfig`); Python 3.14.10 (CPython's standard PGO task); GCC 16.2.1 (`profiledbootstrap`); bash, git, Node.js, zstd and sqlite (each with its own training script). No `.profdata`, `.afdo` or `.fdata` file is committed anywhere in the tree. The zstd recipe excludes one file from PGO because it was "2-8% slower" with it, the only measurement found in the recipes.
- Mesa: PGO only as a user option in `mesa-git`. Firefox: not in this repository.
- **BOLT:** no package is BOLT-optimised. The Python recipe says BOLT is disabled because its instrumented binary crashes and hangs during training (sourced: same tree).
- **Kernel AutoFDO and Propeller:** off by default in the public recipe (`_autofdo:=no`, `_propeller:=no`), with profiles supplied by hand; no profile files in the repository (sourced: [linux-cachyos PKGBUILD](https://github.com/CachyOS/linux-cachyos/blob/master/linux-cachyos/PKGBUILD)). CachyOS says AutoFDO has been on the default kernel since December 2024, profiled "on a Zen5 machine", with "minimal" gains (sourced: [December 2024 release](https://cachyos.org/blog/2412-december-release)), and Propeller on all levels since February 2025, "around 10%, depending on the workload", no data given (sourced: [February 2025 release](https://cachyos.org/blog/2502-february-release/)). So the shipped profiles are made and applied outside the public recipes (inferred). The profiling workload script runs CachyOS's benchmarker, sysbench, a kernel build, `find /` and `rg` (sourced: [kernel-autofdo.sh](https://github.com/CachyOS/cachyos-benchmarker/blob/master/kernel-autofdo.sh), stale: it still names 6.12). Method: `perf` sampling of taken branches with LBR, converted with `create_llvm_prof` (sourced: [AutoFDO blog post, 2024-11-03](https://cachyos.org/blog/2411-kernel-autofdo/)).

### 1.4 Kernels

`linux-cachyos` 7.3.8-2, built from a pre-patched CachyOS tree (sourced: PKGBUILD above).

| Setting | Default kernel | Source |
| --- | --- | --- |
| Scheduler | `_cpusched:=cachyos`: EEVDF with CachyOS tuning. The description says "EEVDF + LTO + AutoFDO + Propeller" | sourced: PKGBUILD; the 7.3 base tree has no `SCHED_BORE` symbol, so the BORE line in the script does nothing for this variant (inferred) |
| Tick rate | 1000 Hz (`_HZ_ticks:=1000`); options from 100 to 1000 | sourced |
| Tick mode | `_tickrate:=full`: `NO_HZ_FULL`, `NO_HZ_FULL_NODEF` | sourced |
| Preemption | `_preempt:=full`: `PREEMPT`, `PREEMPT_DYNAMIC` | sourced |
| Compiler | Clang with ThinLTO, `LLVM=1` | sourced |
| Optimisation | `-O3` (`_cc_harder:=yes`), but size-optimised when built in CI | sourced |
| CPU target | native by default; repo builds use generic, v3, v4 or Zen 4 | sourced |
| Other | sched-ext on, MGLRU on, `schedutil`, amd-pstate active mode, ADIOS I/O scheduler available, transparent huge pages `always`, BBRv3 off by default | sourced |

- **CachyOS's tuning patches** (`CONFIG_CACHY`, default on): EEVDF base slice 0.4 ms (mainline 0.7 ms) and migration cost 0.4 ms; `vm.swappiness` 100; BFQ for single-queue and mq-deadline for multi-queue devices; split-lock mitigation off; proactive compaction and watermark boosting off; working-set protection for MGLRU. Other patches: more tick rates, `-O3`, processor-specific `-march` choices, larger readahead, ACS override, a sysctl to refuse unprivileged user namespaces, ADIOS (sourced: [CachyOS/linux 7.3/cachy commits](https://api.github.com/repos/CachyOS/linux/commits?sha=7.3/cachy)).
- **Variants:** `-bore`, `-rt-bore` and `-hardened` carry BORE; `-bmq` Project C; `-eevdf` stock EEVDF; `-server` 300 Hz, lazy preemption, GCC without LTO; `-lts` (6.18) and `-deckify` CachyOS's EEVDF, GCC without LTO. Only the default kernel uses Clang ThinLTO (sourced: README lines 50 to 61 and each PKGBUILD). The wiki says `-lts` and `-deckify` use BORE; their recipes say otherwise (sourced: [wiki, kernel](https://wiki.cachyos.org/features/kernel/), updated 2026-08-31). This is the disagreement D132 noted.

### 1.5 The settings package

From [CachyOS-Settings](https://github.com/CachyOS/CachyOS-Settings) at `984681c` (sourced throughout):

- **sysctl:** `vm.swappiness=100`, `vm.vfs_cache_pressure=50`, `vm.dirty_ratio=10`, `vm.dirty_background_ratio=3`, `vm.page-cluster=0`, `kernel.nmi_watchdog=0`, `kernel.unprivileged_userns_clone=1`, `kernel.kptr_restrict=2`, `kernel.sysrq=1`, larger network backlog and file limits.
- **zram:** zram the size of memory, zstd, priority 100; when zram appears, swappiness 150 and zswap off.
- **udev:** BFQ for rotating disks, mq-deadline for SATA SSDs and SD cards, `none` for NVMe; SATA link power policy `max_performance`; spinning disks never spin down (`hdparm -B 254 -S 0`); writeback limits for removable and USB disks; HD-audio power saving off on mains, back on battery; Nvidia runtime power management on; audio group access to CPU DMA latency and HPET.
- **systemd:** stop timeout 10 s; file-descriptor limits raised; journal capped at 50 MB; systemd-oomd kills on swap and memory pressure; huge-page defragmentation `defer+madvise`.
- **Modules:** watchdog drivers blacklisted; `ntsync` loaded; Nvidia and amdgpu options.
- **Priorities:** depends on `ananicy-cpp` and CachyOS's rule set; a `game-performance` wrapper asks power-profiles-daemon (or TLP) for the performance profile and inhibits sleep for the game's lifetime; a PCI latency-timer script.
- **Laptops and power:** nothing specific beyond the audio rule. power-profiles-daemon is an optional dependency; tuned and power-profiles-daemon are packaged; no governor or processor-driver mode is forced by the settings package.

### 1.6 Licences

| Component | Licence | Source |
| --- | --- | --- |
| CachyOS-Settings | GPL-3.0 (its `LICENSE.md`); the package metadata says `GPL-1.0-only`, a conflict | sourced |
| linux-cachyos recipes | GPL-3.0; the kernel itself GPL-2.0-only | sourced |
| CachyOS kernel-patches repository | no licence file; patches to the kernel are GPL-2.0 derivative works (inferred) | sourced (no file) |
| CachyOS-PKGBUILDS | no top-level licence | sourced |
| BORE | GPL-2.0 | sourced: [bore-scheduler](https://github.com/firelzrd/bore-scheduler) |
| ADIOS | GPL-2.0 | sourced: [adios](https://github.com/firelzrd/adios) |
| sched-ext/scx and its schedulers (lavd, bpfland, rusty, cosmos, p2dq) | GPL-2.0 (BPF code `GPL-2.0` by SPDX header; Rust parts `GPL-2.0-only`) | sourced: [scx](https://github.com/sched-ext/scx) |
| scx_loader | GPL-2.0 | sourced: [scx-loader](https://github.com/sched-ext/scx-loader) |
| ananicy-cpp | GPL-3.0-or-later | sourced: [ananicy-cpp](https://gitlab.com/ananicy-cpp/ananicy-cpp) |
| CachyOS ananicy rules | GPL-3.0 | sourced |

### 1.7 Measurements

| Claim | Who measured, how | Result | Kind |
| --- | --- | --- | --- |
| v3 and v4 repositories: 5% to 20% | CachyOS, no method published | — | own claim (sourced: wiki) |
| CachyOS v3 and v4 against generic, Threadripper PRO 7995WX, February 2024 | Phoronix | Compiling consistently faster; PHP gained most; Blender, Python, OpenSSL unchanged; the levels had different package versions | independent (search summary: [Phoronix](https://www.phoronix.com/review/cachyos-x86-64-v3-v4), [OpenBenchmarking](https://openbenchmarking.org/result/2402021-NE-CACHYOSTH81)); no overall figure read |
| Ubuntu rebuilt for x86-64-v3 | Canonical | "most packages show a slight (around 1%) performance improvement … some packages, mostly those that are somewhat numerical in nature, improve more"; no method | other distribution (sourced: [Ubuntu discourse, 2025-10-30](https://discourse.ubuntu.com/t/introducing-architecture-variants-amd64v3-now-available-in-ubuntu-25-10/71312)) |
| Ubuntu amd64v3, 25.10 desktop and 26.10 EPYC | Phoronix | "minor & rare" desktop gains; "slightly faster" over 200+ tests | independent (search summary: [Phoronix 26.10 EPYC](https://www.phoronix.com/review/ubuntu-2610-amd64v3-epyc)) |
| RHEL 10 at x86-64-v3 | Red Hat | Chose v3 for one image and for independent vendors; "cannot show performance improvements" for most RHEL software | other distribution (search summary: [Red Hat Developer](https://developers.redhat.com/articles/2024/01/02/exploring-x86-64-v3-red-hat-enterprise-linux-10)) |
| PGO packages | none published | only the zstd recipe comment | unmeasured |
| Kernel AutoFDO, Propeller | CachyOS | "minimal", then "around 10%", no data | own claim, unmeasured independently |
| BORE | Phoronix, June 2026 | figures not read | independent (search summary: [via LXer](https://lxer.com/module/newswire/view/365371/index.html)); older student studies compare it with CFS, not EEVDF (search summary: [hackmd](https://hackmd.io/@foxhoundsk/bore-sched)) |
| scx_lavd on Steam Deck OLED | its developer (Igalia), LPC 2024 | energy per run equal or lower than EEVDF (Forza Horizon 5 1419 J against 1424 J; Tomb Raider 753 J against 896 J); average and 1%-low frame rates equal or better | developer's own (search summary: [slides](https://lpc.events/event/18/contributions/1713/attachments/1425/3058/scx_lavd-lpc-mc-24.pdf)) |
| Battery life of CachyOS | Phoronix on the Framework 13 Pro | processor power (RAPL) no significant difference from Arch | independent (search summary: [Phoronix](https://www.phoronix.com/review/framework-laptop-13-pro-linux)); forum reports go both ways |
| Settings package | none found | — | unmeasured |

**Reading of the evidence (inferred).** The processor level gives about 1% for general desktop software and more for compilers, PHP and numerical code. Nothing independent supports a felt difference from the kernel profiles or the settings. The scheduler is where CachyOS's users report the felt difference, and it is the least measured part.

## 2. Our build today

### 2.1 freedesktop-sdk's flags and baseline (26.08.6, `build/fdsdk-src`)

- **C and C++:** `-O2 -pipe -g -Wp,-D_FORTIFY_SOURCE=3 -Wp,-D_GLIBCXX_ASSERTIONS -fexceptions -fstack-protector-strong -grecord-gcc-switches`, plus on x86_64 `-fasynchronous-unwind-tables -fstack-clash-protection -fcf-protection -fno-omit-frame-pointer -mno-omit-leaf-frame-pointer`, and on aarch64 the same with `-mbranch-protection=standard` instead of `-fcf-protection` (sourced: `include/flags.yml`).
- **Linker:** `-Wl,-z,relro,-z,now -Wl,--as-needed` (sourced: same file).
- **Rust:** `-Cforce-frame-pointers=yes -C debuginfo=2`, no `target-cpu` (sourced: same file); Rust's default target CPU is the plain `x86-64` (sourced: [rustc target spec](https://github.com/rust-lang/rust/blob/main/compiler/rustc_target/src/spec/targets/x86_64_unknown_linux_gnu.rs)) and `+v8a,+outline-atomics` on aarch64 (sourced: [aarch64 target spec](https://github.com/rust-lang/rust/blob/main/compiler/rustc_target/src/spec/targets/aarch64_unknown_linux_gnu.rs)).
- **Processor baseline:** GCC 16.2 is configured `--with-arch_64=x86-64 --with-tune=generic` on x86_64 and with no `--with-arch` on aarch64, which is GCC's Armv8-A default (sourced: `elements/bootstrap/include/gcc-arch-opts.yml`, `elements/include/gcc-source.yml`).
- **LTO:** on for every meson element (`-Db_lto=true`, `include/_private/meson-conf.yml`); Mesa turns it off (`meson-lto-flags: ''` in `elements/extensions/mesa/mesa.yml`); Python is built with `--with-lto` and `-O3` (sourced: `elements/components/python3.bst`). No PGO in Python's build options (sourced: same file); no BOLT anywhere (sourced: grep). The kernel is built with GCC (sourced: `elements/components/linux.bst`).
- **Toolchain available to our elements:** GCC 16.2, LLVM and Clang 22.1.8 with lld and the BPF target, `perf`, `libbpf` 1.7, `bpftool`, `pahole` (sourced: `elements/include/llvm.yml`, `elements/components/llvm.bst`, `perf.bst`, `libbpf.bst`, `_private/bpf.bst`). BOLT is not built (`enabled-projects: clang;compiler-rt;lld;clang-tools-extra`).
- **glibc 2.44** (sourced: `elements/bootstrap/include/glibc-source.yml`), which searches `glibc-hwcaps/x86-64-v4`, `v3` and `v2` directories on x86_64 (section 3.4).
- **Power and priority tools:** no power-profiles-daemon, tuned, ananicy or irqbalance element; `gamemode` and `upower` are present (sourced: element names in `elements/components/`; our image no longer lists gamemode's daemon, section 12.10). This settles a point spec 22 section 5 left unverified.

### 2.2 The one supported switch: `x86_64_v3`

freedesktop-sdk has a project option `x86_64_v3`, described as "Enable x86_64-v3 (EXPERIMENTAL)", default off (sourced: `project.conf`). It changes GCC's configured default to `--with-arch_64=x86-64-v3 --with-tune=skylake` at bootstrap and adds `-march=x86-64-v3 -mtune=skylake` to the kernel (sourced: `gcc-arch-opts.yml`, `elements/components/linux.bst`). Our junction sets it to `false` (sourced: `os/elements/freedesktop-sdk.bst`).

Because the compiler itself changes, every element's cache key changes: turning it on is a build of the whole base from source, about 770 elements per image (inferred; element count from [08](08-base-build.md) section 4.1). freedesktop-sdk's CI file never mentions the option, so its public cache is unlikely to hold any v3 artifact (inferred from `.gitlab-ci.yml`; unverified on the server). There is no per-element switch, and no aarch64 equivalent.

**How flags reach elements.** The variables in `flags.yml` are evaluated per project. Setting `local_flags`, `target_flags` or `rust_local_flags` in our own `project.conf` or elements changes only our elements; freedesktop-sdk's elements keep their keys (inferred from BuildStream's per-project variable model; consistent with [08](08-base-build.md) section 4.1, where our options leave fdsdk's keys unchanged). A junction override that replaces an fdsdk element changes the keys of every element that depends on it (inferred: cache keys include dependency keys, [07](07-from-source-base.md) section 1).

### 2.3 Our kernel's configuration

`os/elements/kernel/linux.bst` runs `make defconfig`, then freedesktop-sdk's `files/linux/fdsdk-config.sh`, then our signing and lockdown settings. Neither script sets the tick rate or the preemption model (sourced: both files). So:

| Setting | x86_64 | aarch64 | Source |
| --- | --- | --- | --- |
| Tick rate | 1000 Hz: `x86_64_defconfig` sets `CONFIG_HZ_1000=y` | 250 Hz: arm64 `defconfig` sets none and the Kconfig default is `HZ_250` | sourced: [x86_64_defconfig](https://raw.githubusercontent.com/torvalds/linux/v7.3/arch/x86/configs/x86_64_defconfig), [arm64 defconfig](https://raw.githubusercontent.com/torvalds/linux/v7.3/arch/arm64/configs/defconfig), [Kconfig.hz](https://raw.githubusercontent.com/torvalds/linux/v7.3/kernel/Kconfig.hz); result inferred |
| Tick mode | tick-less idle (`NO_HZ_IDLE`) | tick-less idle | sourced: same defconfigs and [kernel/time/Kconfig](https://raw.githubusercontent.com/torvalds/linux/master/kernel/time/Kconfig); result inferred |
| Preemption | lazy (`PREEMPT_LAZY`, set by fdsdk), switchable at boot with `preempt=full` (`PREEMPT_DYNAMIC` defaults on for x86) | lazy, set by fdsdk; `PREEMPT_DYNAMIC` defaults off on arm64 in 7.3, so no switch at boot | sourced: `fdsdk-config.sh` "Scheduler" block, [Kconfig.preempt](https://raw.githubusercontent.com/torvalds/linux/v7.3/kernel/Kconfig.preempt); result inferred |
| Scheduler | EEVDF; sched-ext built in (`SCHED_CLASS_EXT`, BPF JIT, BTF, `BPF_JIT_ALWAYS_ON`); autogroup and core scheduling on | same | sourced: `fdsdk-config.sh` "BPF and sched_ext" |
| Memory | MGLRU on, zswap on by default with zstd and its shrinker, zram as a module, transparent huge pages built, PSI for systemd-oomd | same | sourced: `fdsdk-config.sh` |
| I/O | BFQ built; the default per device is the kernel's | same | sourced: same |
| Processor frequency | `schedutil` default; amd-pstate built | CPPC and DT drivers | sourced: same |
| Compiler | GCC, `-O2`, generic x86-64 | GCC, Armv8-A | sourced: `linux.bst` has no `LLVM=1` or `KCFLAGS` |

Since 7.0, x86 and arm64 offer only full and lazy preemption; `none` and `voluntary` are gone on architectures with lazy preemption (sourced: [Kconfig.preempt history](https://api.github.com/repos/torvalds/linux/commits?path=kernel/Kconfig.preempt)). **To check:** read `/usr/lib/modules/*/config` from a built image on both architectures; the table above is inferred from the configuration scripts and has not been compared with a built kernel.

So most of CachyOS's kernel choices are already ours by inheritance: 1000 Hz on x86_64, MGLRU, sched-ext, zstd swap compression. What differs: their full tick-less mode and full preemption, Clang ThinLTO with profiles, `-O3`, the 0.4 ms base slice, and BORE in variants.

## 3. The minimum processor level

### 3.1 What each x86-64 level requires and excludes

Levels are cumulative (sourced: [x86-64 psABI](https://gitlab.com/x86-psABIs/x86-64-ABI/-/raw/master/x86-64-ABI/low-level-sys-info.tex)):

- **v2:** CMPXCHG16B, LAHF-SAHF, POPCNT, SSE3, SSE4.1, SSE4.2, SSSE3. Excludes Intel before Nehalem (Core 2, 2006 to 2008) and AMD K8 and K10 (unverified for AMD).
- **v3:** AVX, AVX2, BMI1, BMI2, F16C, FMA, LZCNT, MOVBE, and the operating system must have enabled the AVX state. Excludes:
  - Intel Sandy Bridge and Ivy Bridge (2011 to 2012) (unverified, recalled); Haswell (2013) was Intel's first v3 part and Excavator (2015) AMD's (sourced: [Red Hat Developer](https://developers.redhat.com/articles/2024/01/02/exploring-x86-64-v3-red-hat-enterprise-linux-10)).
  - AMD Bulldozer, Piledriver, Steamroller (unverified). Every Zen part is v3 or higher.
  - **Low-power Intel without AVX:** Goldmont and Goldmont Plus (Apollo Lake, Gemini Lake), Tremont (Jasper Lake, such as the N5105; Elkhart Lake) (unverified, recalled; consistent with Gracemont being the first Atom-class core to add AVX2, [Wikipedia](https://en.wikipedia.org/wiki/Gracemont_(microarchitecture))). Intel kept shipping Atom-class parts without AVX after 2021, among them Parker Ridge (2022) and an Elkhart Lake variant (2023) (sourced: Red Hat article above).
  - **Core-based Pentium and Celeron with AVX fused off,** for example the Comet Lake Pentium Gold G6400 (search summary: [Intel ARK](https://www.intel.com/content/www/us/en/products/sku/199288/intel-pentium-gold-g6400-processor-4m-cache-4-00-ghz/specifications.html), [Phoronix](https://www.phoronix.com/review/celeron-pentium-cometlake)). AVX2 reached these brands only with Tiger Lake mobile parts (search summary: [TechPowerUp](https://techpowerup.com/273516/)).
  - Intel N100 and N200 (Alder Lake-N, 2023) are v3 (sourced: [GCC `gracemont`](https://gcc.gnu.org/onlinedocs/gcc/x86-Options.html)).
- **v4:** AVX-512 F, BW, CD, DQ, VL. Present on Intel Xeon from Skylake-SP, client Ice Lake, Tiger Lake and Rocket Lake (unverified, recalled), and AMD Zen 4 and Zen 5 (sourced: GCC `znver4`, `znver5`). **Absent on every Intel hybrid client chip from Alder Lake on**, Meteor Lake, Lunar Lake, Arrow Lake and Panther Lake included (sourced: GCC entries). Nova Lake adds AVX10.2 and APX (sourced: GCC `novalake`); whether it is v4 depends on 512-bit support, which AVX10.2 does not require (search summary: [HotHardware](https://hothardware.com/news/intel-nova-lake-avx512-all-cores)).
- **The reference laptop:** the Core Ultra X7 358H (Panther Lake) is **v3, not v4** (inferred from GCC's `pantherlake` entry; no per-model Intel document read). So a v4 build would not run on the reference machine at all.
- The Alienware desktop's processor is not recorded (D117 says "probably"), so its level is unknown.

### 3.2 Virtual and cloud processors (agent desktops, D40)

- **QEMU's default model, `qemu64`, is v1:** no SSSE3, SSE4 or POPCNT; `kvm64` is the same (sourced: [qemu target/i386/cpu.c](https://gitlab.com/qemu-project/qemu/-/raw/master/target/i386/cpu.c), [QEMU CPU documentation](https://www.qemu.org/docs/master/system/i386/cpu.html)). QEMU has no models named after the levels; it documents which named models reach which level (sourced: QEMU `docs/system/cpu-models-x86.rst.inc`). With host pass-through, the guest sees the host's level.
- **Proxmox:** new VMs default to its own `x86-64-v2-AES` model since version 8 (2023); VMs without a CPU type fall back to `kvm64` (search summary: [Proxmox list](https://lore.proxmox.com/all/20230608095106.2238253-1-aderumier@odiso.com/t)). Both fail v3.
- **GitHub's hosted runners** report AMD EPYC 7763 (Zen 3), which is v3 and not v4 (search summary: [Geekbench upload](https://browser.geekbench.com/v6/cpu/baseline/15363094); GitHub documents no CPU model, [GitHub docs](https://docs.github.com/en/actions/reference/runners/github-hosted-runners)).
- **Google Cloud:** N1 can still land on Sandy Bridge or Ivy Bridge, v2 only, unless a minimum platform is set; E2 lands on Broadwell, Skylake or Zen 3, v3 at least; T2D (Zen 3) is v3; N2, C3, C3D, N4, C4 and C4D are v4 (sourced: [Google Cloud CPU platforms](https://docs.cloud.google.com/compute/docs/cpu-platforms)). Arm: T2A (Ampere Altra), C4A (Axion), N4A.
- **AWS and Azure:** m5 and c5 v4, m6a v3, m7a v4, Graviton for aarch64; Azure Dv5 v4, Dasv5 v3 (unverified, recalled).
- **Hetzner:** Xeon Scalable and EPYC under KVM; whether features are masked is unverified (search summary: [Hetzner FAQ](https://docs.hetzner.com/cloud/technical-details/faq)).
- **Inferred:** current mainstream cloud instances are v3 or better. A v3 minimum fails on old Google N1 hosts, on conservative or migration-safe virtual CPU models (qemu64, kvm64, Proxmox's defaults), in some nested setups, and on hypervisors that hide the AVX state. Red Hat warns that hypervisors may need reconfiguring for v3 (sourced: Red Hat article). A v2 minimum fails only on qemu64 and kvm64.

### 3.3 aarch64

- Fedora and CentOS Stream 10 build aarch64 with no `-march`, so GCC's Armv8-A default (sourced: [Fedora rpmrc](https://src.fedoraproject.org/rpms/redhat-rpm-config/raw/rawhide/f/rpmrc), and their `gcc.spec` has no aarch64 `--with-arch`). freedesktop-sdk does the same (section 2.1). Arch's aarch64 port proposes Armv8.2 (search summary: [Arch aarch64 issue](https://gitlab.archlinux.org/archlinux/ports/aarch64/project-management/-/issues/6)).
- Raspberry Pi 4 is Armv8.0 without LSE atomics; Pi 5, Graviton 2 and Ampere Altra are Armv8.2; Graviton 3 has 256-bit SVE, Graviton 4 128-bit SVE2 (search summaries: [Arm learning path](https://learn.arm.com/learning-paths/servers-and-cloud-computing/lse/intro/), [Ampere](https://amperecomputing.com/tuning-guides/locking-primitives-and-memory-ordering), [Graviton SVE](https://ashvardanian.com/posts/aws-graviton-checksums-on-neon-vs-sve/)). Apple M-series are about Armv8.5 to 8.6 with no SVE (unverified).
- The main gain of a higher Arm baseline, LSE atomics, is already chosen at run time: GCC defaults to `-moutline-atomics` since 10.1, with negligible overhead against `+lse` on Graviton 2 (search summary: [AWS Graviton guide](https://aws.github.io/graviton/c-c++.html)). So an Armv8.0 baseline loses little (inferred).
- Our aarch64 machines are Macs (D117), and Rouge in an aarch64 VM on a Mac. There is no case for an aarch64 baseline change (inferred).

### 3.4 One image for several levels

- **glibc hardware-capability directories.** glibc's loader on x86_64 searches `glibc-hwcaps/x86-64-v4`, `x86-64-v3` and `x86-64-v2` under each library directory before the plain one, chosen by the running processor (sourced: [dl-hwcaps-subdirs.c](https://sourceware.org/git/?p=glibc.git;a=blob_plain;f=sysdeps/x86_64/dl-hwcaps-subdirs.c;hb=HEAD)). Only shared libraries benefit, not executables. **aarch64 has no such directories** (sourced: glibc tree; an "atomics" directory was proposed in 2020 and not merged, search summary: [glibc-cvs](https://sourceware.org/pipermail/glibc-cvs/2020q4/070735.html)).
- openSUSE Tumbleweed ships optional `-x86-64-v3` subpackages for a limited set of libraries into these directories (search summary: [openSUSE news](https://news.opensuse.org/2023/03/02/tw-gains-optional-optimizations/), [openSUSE wiki](https://en.opensuse.org/openSUSE:X86-64-Architecture-Levels)). Fedora approved a similar change and appears never to have implemented it; its separate v3 architecture is deferred to Fedora 46 at the earliest (search summary: [Fedora change](https://fedoraproject.org/wiki/Changes/Build_x86-64-v3_Packages)).
- **Size cost:** each copied library once more; no published figure was found (unverified). A library copy in a hwcaps directory adds to the image and to the integrity-verified file set, nothing else (inferred).
- **Run-time dispatch already in place:** glibc's string and memory functions have SSE2, AVX2, EVEX and AVX-512 versions chosen at run time (sourced: glibc `sysdeps/x86_64/multiarch/`); aarch64 has generic, SVE and MOPS versions (sourced: same tree). GCC's `target_clones` attribute and `ifunc` do the same per function for code we write (unverified as to cost; the mechanism is standard).
- **For our cache rule, a hwcaps copy is the cheap form of option (b):** our own element builds, say, `libfoo` at v3 and installs only into `glibc-hwcaps/x86-64-v3/`. freedesktop-sdk's `libfoo` and everything depending on it keep their keys and their cache, and the image composes both (inferred).

## 4. The CPU renderers: run time, not build time

| Renderer | How it picks its fast path | What a higher baseline changes | Source |
| --- | --- | --- | --- |
| **pixman** 0.46 (compositor) | At run time. `pixman-x86.c` reads CPUID in `detect_cpu_features()` and chains the MMX, SSE2 and SSSE3 implementations, each built as a separate library with its own flags; `PIXMAN_DISABLE` can turn them off. On aarch64 the NEON implementation is always used. **There is no AVX2 path and no build option for one.** | Only the plain C paths. | sourced: [pixman-x86.c](https://gitlab.freedesktop.org/pixman/pixman/-/raw/master/pixman/pixman-x86.c), `pixman-arm.c`, `meson.build`, `meson.options` |
| **llvmpipe and lavapipe** (Mesa 26.2) | At run time. gallivm's JIT targets `llvm::sys::getHostCPUName()` with features from `util_get_cpu_caps()` (SSE to AVX-512); the vector width is the host's, capped at 256 bits by default (`LP_NATIVE_VECTOR_WIDTH` overrides). | Only Mesa's non-JIT C code (state, format packing, setup), not the generated shaders. | sourced: [lp_bld_misc.cpp](https://gitlab.freedesktop.org/mesa/mesa/-/raw/main/src/gallium/auxiliary/gallivm/lp_bld_misc.cpp), [u_cpu_detect.c](https://gitlab.freedesktop.org/mesa/mesa/-/raw/main/src/util/u_cpu_detect.c), `lp_bld_init_common.c`; lavapipe sharing gallivm is unverified |
| **vello_cpu** (apps) | At run time on x86. `RenderSettings::default()` uses `Level::try_detect()`; fearless_simd detects SSE2, SSE4.2, AVX2 (about v3) and AVX-512 and its `dispatch!` macro compiles a copy per level. Needs the default `std` feature; without it, the compile-time baseline. On aarch64, NEON always, no detection. | Nothing for the dispatched kernels; something for surrounding Rust code. | sourced: [vello_cpu render.rs](https://github.com/linebender/vello/blob/main/vello_cpu/src/render.rs), [fearless_simd lib.rs](https://github.com/linebender/fearless_simd/blob/main/fearless_simd/src/lib.rs) (read on `main`, not the 1.1.0 tag) |
| tiny-skia (if used) | At build time only (`cfg(target_feature = "avx")`). | Its AVX paths appear only with a v3 build. | sourced: [tiny-skia f32x8_t.rs](https://github.com/linebender/tiny-skia/blob/main/src/wide/f32x8_t.rs) |

**Consequence (inferred).** A higher processor baseline does little for software-rendered agent desktops: their hot loops already use the best instructions the cloud machine offers. The software renderers do not argue for a higher minimum. Two things to keep in our own desktop code: build vello_cpu with its `std` feature, and use run-time dispatch (fearless_simd, `target_clones`) for any hot loop of our own rather than a raised baseline.

## 5. Schedulers

### 5.1 EEVDF, mainline

- The mainline scheduler since 6.6. The base slice is 0.7 ms, settable only through debugfs (`/sys/kernel/debug/sched/base_slice_ns`); there is no sysctl (sourced: [fair.c](https://raw.githubusercontent.com/torvalds/linux/master/kernel/sched/fair.c), [debug.c](https://raw.githubusercontent.com/torvalds/linux/master/kernel/sched/debug.c)).
- **Under our lockdown that debugfs file cannot be written:** integrity mode allows only read-only debugfs files (sourced: `debugfs_locked_down()` in [fs/debugfs/file.c](https://raw.githubusercontent.com/torvalds/linux/master/fs/debugfs/file.c), `LOCKDOWN_DEBUGFS` in [security.h](https://raw.githubusercontent.com/torvalds/linux/master/include/linux/security.h)). CachyOS's 0.4 ms slice would have to be a compiled-in default, which is a kernel patch, or a sched-ext scheduler.
- **Per-task slices without a patch:** `sched_setattr()` with `sched_runtime` sets a task's own slice, clamped to 0.1 to 100 ms, and an unprivileged task may do it for its own threads (sourced: `__setparam_fair()` in fair.c, [syscalls.c](https://raw.githubusercontent.com/torvalds/linux/master/kernel/sched/syscalls.c)). Our compositor and shell could ask for short slices for themselves (inferred).
- Default scheduler features include `RUN_TO_PARITY`, `PREEMPT_SHORT`, `DELAY_DEQUEUE` (sourced: [features.h](https://raw.githubusercontent.com/torvalds/linux/master/kernel/sched/features.h)).
- No independent interactivity study of EEVDF was found.

### 5.2 BORE, a carried patch

- Adds a per-task "burst score" from CPU time since the task last slept; less bursty tasks get more weight and preempt more readily. Tunables are sysctls (`kernel.sched_bore`, `sched_burst_*`), so not gated by lockdown; one, `min_base_slice_ns`, is in debugfs and is (sourced: [bore-scheduler README and patch](https://github.com/firelzrd/bore-scheduler)).
- Patches exist for 7.3 (stable BORE 7.0.0 for 7.3-rc2) and testing up to 7.4-rc4; last commit 2026-11-24. The 7.3 patch touches 14 files, 947 lines added and 11 removed, including a new `kernel/sched/bore.c` and 186 lines of `fair.c`, and `SCHED_BORE` defaults on (sourced: patch diffstat).
- GPL-2.0 kernel code: it is part of the kernel we already distribute under GPL-2.0, not our MIT code (inferred; D122 governs our own code).
- **Cost:** a patch rebased on every kernel update, on the single maintainer's schedule; the patch is for an `-rc` of 7.3, not for 7.3.8. Our kernel is our own element, so the build-cache cost is nothing beyond the kernel itself (inferred).
- **Evidence:** a Phoronix benchmark of June 2026 (figures not read); older studies compare it with CFS, not with EEVDF (search summaries above). No battery measurement found.

### 5.3 sched-ext, schedulers loaded at run time

- **Kernel side:** `SCHED_CLASS_EXT` is built in, needs `BPF_SYSCALL`, `BPF_JIT` and `DEBUG_INFO_BTF`; BTF needs pahole 1.22 or later by Kconfig and 1.26 in practice (sourced: [Kconfig.preempt](https://raw.githubusercontent.com/torvalds/linux/master/kernel/Kconfig.preempt), [lib/Kconfig.debug](https://raw.githubusercontent.com/torvalds/linux/master/lib/Kconfig.debug), [changes.rst](https://raw.githubusercontent.com/torvalds/linux/master/Documentation/process/changes.rst); search summary for the pahole failure, [Red Hat bug 2515445](https://bugzilla.redhat.com/show_bug.cgi?id=2515445)). Our kernel has all of these (section 2.3). Some schedulers also want `KALLSYMS_ALL` (sourced: [scx README](https://raw.githubusercontent.com/sched-ext/scx/main/README.md)); whether ours has it is **to check**.
- **No kernel module is involved,** so module signature enforcement does not apply (sourced: `SCHED_CLASS_EXT` is a `bool`).
- **Privileges:** creating the struct_ops map needs CAP_BPF; loading the programs needs CAP_BPF and CAP_PERFMON; no `capable()` check in the sched-ext code itself (sourced: [kernel/bpf/syscall.c](https://raw.githubusercontent.com/torvalds/linux/master/kernel/bpf/syscall.c), `kernel/sched/ext/ext.c`). In practice the loader runs as root (unverified).
- **Lockdown.** `integrity` mode blocks `LOCKDOWN_BPF_WRITE_USER` (the `bpf_probe_write_user` helper) and `LOCKDOWN_DEBUGFS` writes, among others; `confidentiality` mode adds `LOCKDOWN_BPF_READ_KERNEL` (`bpf_probe_read_kernel`), `LOCKDOWN_KPROBES`, `LOCKDOWN_PERF` and `LOCKDOWN_TRACEFS` (sourced: [security.h](https://raw.githubusercontent.com/torvalds/linux/master/include/linux/security.h), [bpf_trace.c](https://raw.githubusercontent.com/torvalds/linux/master/kernel/trace/bpf_trace.c)). No scx scheduler calls `bpf_probe_write_user`; every scheduler's exit path calls `bpf_probe_read_kernel_str` through `UEI_RECORD()`; programs attach as struct_ops, `tp_btf`, `fentry` and `syscall`, with kprobes only in the experimental scx_chaos and scxtop (sourced: [scx user_exit_info.bpf.h](https://github.com/sched-ext/scx/blob/main/scheds/include/scx/user_exit_info.bpf.h) and tree). **So scx schedulers should load under `lockdown=integrity`, our mode, and fail under `confidentiality`** (inferred from source; not tested; no report either way found). This matters if the owner's choice of lockdown mode (spec 21 section 12, question 9) ever moves to `confidentiality`.
- **Signed BPF:** the kernel can verify a PKCS#7 signature on a BPF program against a `.bpf` keyring, but does not refuse unsigned programs on its own; enforcement would need an LSM policy, and a signed program cannot carry the CO-RE relocations scx's build relies on (sourced: [kernel/bpf/verifier.c](https://raw.githubusercontent.com/torvalds/linux/master/kernel/bpf/verifier.c), `kernel/bpf/keys.c`, [lsm_hook_defs.h](https://raw.githubusercontent.com/torvalds/linux/master/include/linux/lsm_hook_defs.h)). The release it landed in is unverified (about 6.18). **For D102 (inferred):** a root attacker can already load a BPF scheduler today, whether or not we ship one; it can degrade scheduling until reboot but not change the kernel's code or persist. That is within the existing "root at run time" row of spec 21 section 1.5. Restricting BPF loading to signed programs is a separate hardening question.
- **Safety:** an error, a stall caught by the watchdog (at most 30 s), or SysRq-S drops every task back to the fair scheduler (sourced: [sched-ext.rst](https://raw.githubusercontent.com/torvalds/linux/master/Documentation/scheduler/sched-ext.rst), `ext.c`).
- **Suspend:** on suspend-prepare the kernel puts the BPF scheduler into a bypass mode (a simple kernel-side queue) and leaves it after resume, because frozen user-space parts could otherwise stall it (sourced: `scx_pm_handler()` in `ext.c`). A scheduler without CPU hotplug callbacks is ejected with a restart request on hotplug, and user space must restart it (sourced: `handle_hotplug()`). Whether suspend's processor offlining reaches that path while bypassed is unverified. No suspend or resume bug report specific to scx was found; a loader that does not restart a stalled scheduler is reported (search summary: scx issue #937).
- **Schedulers and power:** scx_lavd has `--autopower`, which follows power-profiles-daemon's profile over D-Bus and falls back to the processor's energy preference, plus `--powersave` and core compaction (sourced: scx_lavd `main.rs`, `scx_utils/src/autopower.rs`). Its developer reports equal or lower energy than EEVDF on the Steam Deck (section 1.7, developer's own). We have no power-profiles-daemon (section 2.1); spec 22's power service would have to provide the profile or drive the scheduler's mode directly (inferred).
- **Packaging:** `scx.service` reading `/etc/default/scx`, or the separate D-Bus `scx_loader` (sourced: scx `services/README.md`, [scx-loader](https://github.com/sched-ext/scx-loader)). Building scx needs Rust, Clang with the BPF target, libbpf and bpftool, all in freedesktop-sdk (section 2.1); scx's Cargo dependencies would be vendored and pinned as for the desktop (inferred).
- GPL-2.0 programs shipped as separate programs, as we ship the kernel and systemd; not copied into our MIT code (inferred; owner question O4).

### 5.4 Tick rate and preemption against power

- Tick-less idle is what saves battery: the kernel documentation says periodic-tick kernels drain batteries two to three times faster (search summary: [no_hz.rst](https://docs.kernel.org/next/timers/no_hz.html)). Both our architectures have it.
- **1000 Hz against 250 Hz:** Ubuntu measured 2.02 W against 2.03 W idle and slightly lower power under load at 1000 Hz, on one machine with turbostat (search summary: [Ubuntu discourse](https://discourse.ubuntu.com/t/enable-low-latency-features-in-the-generic-ubuntu-kernel-for-24-04/42255), [Launchpad 2051342](https://launchpad.net/bugs/2051342)); in the 2025 kernel discussion on making 1000 Hz the default, a participant said 250 Hz raised power on Chromebooks (search summary: [LKML](https://lkml.iu.edu/2502.2/11204.html)). No independent battery-life study found. So 1000 Hz on x86_64 is not shown to cost battery (inferred), and aarch64 at 250 Hz is an inconsistency to measure, not a known problem.
- **Full tick-less mode** (`NO_HZ_FULL`, CachyOS's default) adds work to every kernel entry and exit and helps mostly isolated, single-task processors (unverified as to size; mechanism per the kernel documentation above). It suits no case of ours that we know of (inferred).
- **Full preemption against lazy:** on x86_64 we can compare at boot with `preempt=full` without rebuilding; on arm64 7.3 only a rebuild switches it (section 2.3).

## 6. Reproducibility of profile-guided builds

- **The rule (inferred from D10 and BuildStream):** a profile is a source like any other. It is a file in the repository or a pinned download with a checksum, it enters the element's cache key, and no profile is ever generated inside a build. A profile change is a reviewed commit, like a version bump. CachyOS trains its userspace PGO during the build (section 1.3); we would not.
- **Why training in the build breaks reproducibility:** openSUSE names PGO as a main blocker for reproducible builds and disables it in reproducibility checks; the variance comes from the training run (address randomisation, parallel counters); a reproducible PGO GCC build was achieved with randomisation off and serial training (search summary: [openSUSE factory list](https://lists.opensuse.org/archives/list/factory@lists.opensuse.org/thread/CDIFFRNRSCI5BBXW7QSQSZVKE45YFTTH), [rb-general 2018](https://lists.reproducible-builds.org/pipermail/rb-general/2018-June/001068.html)). Debian's reproducibility tests build GCC and binutils with `nopgo` (search summary: [Debian policy list](https://lists.debian.org/debian-policy/2023/09/msg00169.html)). Committing the profile was proposed as the fix (search summary: [rb-general 2022](https://lists.reproducible-builds.org/pipermail/rb-general/2022-June/002633.html)).
- **Kernel AutoFDO and Propeller:** `AUTOFDO_CLANG` (marked experimental) takes `CLANG_AUTOFDO_PROFILE=<file>`; `PROPELLER_CLANG` (Clang 19 or later) takes `CLANG_PROPELLER_PROFILE_PREFIX`; both need `LLVM=1` (sourced: [arch/Kconfig](https://raw.githubusercontent.com/torvalds/linux/master/arch/Kconfig), [Makefile.autofdo](https://raw.githubusercontent.com/torvalds/linux/master/scripts/Makefile.autofdo), [autofdo.rst](https://raw.githubusercontent.com/torvalds/linux/master/Documentation/dev-tools/autofdo.rst), [propeller.rst](https://raw.githubusercontent.com/torvalds/linux/master/Documentation/dev-tools/propeller.rst)). Profiles come from `perf` with Intel LBR or AMD BRS or LBRv2 on x86, and Arm SPE or ETM on arm64 (sourced: same). With a fixed profile the compile is a function of its inputs; no kernel report either way was found (unverified). The profile describes kernel code only (inferred); still to check that it carries no path or host name from the machine it was recorded on before committing it to the public repository.
- **Clang ThinLTO kernels:** the kernel's reproducible-builds guide says nothing about LTO (sourced: [reproducible-builds.rst](https://raw.githubusercontent.com/torvalds/linux/master/Documentation/kbuild/reproducible-builds.rst)). The ThinLTO cache was removed from the kernel build because it gave stale output (search summary: [kernel stable list, 2024](https://lore.kernel.org/stable/20240501-kbuild-llvm-drop-thinlto-cache-v1-1-c117cc50a24b@kernel.org/)); today's Makefile passes no cache directory (sourced: [Makefile](https://raw.githubusercontent.com/torvalds/linux/master/Makefile)). No report of run-to-run nondeterminism was found, and none of reproducibility either (unverified). Android builds its kernels with Clang LTO and calls the build "hermetic" (search summary: [Android](https://source.android.com/docs/setup/build/building-kernels)); bit-for-bit is not claimed there in what we read. **Our own two-builds comparison in CI is the test** ([08](08-base-build.md) section 11).
- **Only Clang can LTO the kernel:** `HAS_LTO_CLANG` needs Clang, lld and LLVM's assembler; there is no GCC LTO for the kernel in mainline (sourced: arch/Kconfig; the 2022 GCC LTO series was not merged, search summary: [LKML](https://lore.kernel.org/lkml/20221114114344.18650-1-jirislaby@kernel.org)). Our kernel enables Rust (fdsdk sets `RUST`); whether Rust and Clang LTO combine in 7.3, and whether freedesktop-sdk's rustc uses an LLVM compatible with its Clang 22, is **unverified** and the first thing a spike would hit.
- **BOLT:** its developers treat different output for the same input as a bug and have fixed ordering issues; a `--deterministic-debuginfo` flag exists, which implies parallel debug-info output can otherwise vary (search summary: [llvm-commits](https://lists.llvm.org/pipermail/llvm-commits/Week-of-Mon-20230417/1149438.html), [BOLT options](https://llvm.googlesource.com/llvm-project.git/+/refs/heads/main/bolt/docs/CommandLineArgumentReference.md)). freedesktop-sdk does not build BOLT (section 2.1), so using it means adding LLVM's BOLT as our own element (inferred).
- **The kernel relink kit:** our sealing step rebuilds the boot image from `vmlinux` and checks it bit for bit (`os/elements/kernel/linux.bst`). A Clang build changes the files the kit records; the check in the element would catch a mismatch (inferred). Propeller reorders code at link time, which interacts with the kit's relink most directly (inferred; to check in a spike).

## 7. Options, by where they apply and what they cost

"Cache cost" is what the change does to freedesktop-sdk's public cache and to our 10 GB GitHub cache ([08](08-base-build.md) section 4). "Evidence" is what section 1.7 and section 5 found.

### 7.1 Where flags can apply

| Option | What it is | Cache and build cost | Other costs | Evidence of gain |
| --- | --- | --- | --- | --- |
| **(a) Our elements only** | Flags on the kernel and, later, the desktop: `local_flags`, `rust_local_flags`, `LLVM=1` and `KCFLAGS` for the kernel | Only our elements rebuild. The kernel already builds in every changed run (67 to 87 min in CI); Clang ThinLTO is likely slower (unverified) | Desktop flags must still run on every supported machine, cloud agent desktops included | Kernel: own claims only. Desktop: the renderers dispatch at run time (section 4), so a higher `target-cpu` buys little |
| **(b1) Selected libraries, overriding fdsdk's** | A junction override replacing, say, Mesa with our build | Every element above it rebuilds: for Mesa, about 78 elements such as xwayland and GStreamer plugins, as in the week-three cache misses (inferred from [08](08-base-build.md) section 4.1); they must then live in our GitHub cache (about 1.9 GB per architecture for that set) | We maintain the element on every fdsdk update | None measured for our use |
| **(b2) Selected libraries, as extra copies in `glibc-hwcaps/x86-64-v3/`** | Our element builds the library again at v3 and installs only that copy | Only the new element builds; fdsdk's keys untouched (inferred) | Image size grows by each copy; x86_64 only; libraries only, not programs | Depends on the library; about 1% general, more for numerical code (Ubuntu) |
| **(c) The whole base at v3** | Turn on fdsdk's `x86_64_v3` option | Every element, about 770 per image, from source, and no public cache for it (inferred); a cold build is hours and its artifacts far exceed what the 10 GB GitHub cache holds per build (inferred from the 1.9 GB for 78 elements) | Experimental upstream; excludes the processors in section 3.1 and the VMs in 3.2; does not reach Flatpak apps; x86_64 only | Canonical: about 1% for most packages |

Which libraries matter most for (b2), if any: those on the desktop's hot path that do not already dispatch at run time. Candidates by reasoning, not measurement: zstd and zlib (snapshot and image I/O), libjpeg-turbo, libpng and libwebp (image decoding; these mostly dispatch already, unverified), Mesa's non-JIT code, and our own Rust dependencies (inferred). glibc, pixman, llvmpipe's shaders and vello_cpu do not need it (section 4).

### 7.2 The kernel

| Option | Cost | Risk | Evidence |
| --- | --- | --- | --- |
| K0. Keep today's configuration | none | — | Already has most of what CachyOS's kernel has (section 2.3) |
| K1. Small configuration changes: aarch64 to 1000 Hz for parity, confirm `KALLSYMS_ALL`, keep lazy preemption or switch to full after measuring | a kernel rebuild | Power: to measure on battery (D119) | Mixed and small (section 5.4) |
| K2. Clang ThinLTO, no profile | kernel element gains `llvm.bst` and `LLVM=1`; longer build (unverified) | Rust in the kernel with Clang LTO (unverified); reproducibility to measure; relink kit to adapt | CachyOS uses it; no independent figure |
| K3. K2 plus AutoFDO, profile pinned | a profile file per architecture, refreshed by hand, recorded on the Framework (LBR) and on an aarch64 machine with SPE (the Macs have none, unverified) | profile staleness across kernel updates; aarch64 may not be profilable on our hardware | CachyOS: "minimal" |
| K4. K3 plus Propeller | as K3, plus a second profile and a relink step | interacts with the relink kit | CachyOS: "around 10%", no data |
| K5. `-O3` for the kernel | a flag | unusual for mainline; unmeasured | none |

### 7.3 The scheduler

| Option | Cost | Lockdown (D102) | Power and sleep (D119) | Evidence |
| --- | --- | --- | --- | --- |
| S0. EEVDF as is | none | no conflict | the mainline baseline | the baseline every other distribution ships |
| S1. EEVDF plus per-task slices from our session: the compositor and the focused app's threads ask for short slices with `sched_setattr()`; cgroup CPU weights favour the foreground session | our code only; no kernel patch | no conflict (no debugfs) | to measure; should be neutral (inferred) | none yet; uses mainline interfaces |
| S2. BORE patch | 947-line patch rebased each kernel update, on one maintainer's schedule | no conflict (sysctls) | unmeasured | Phoronix 2026, figures not read |
| S3. sched-ext with scx_lavd, opt-in or default | an scx element (Rust, BPF, vendored crates), a service, our power service driving its mode | loads under `integrity` by source reading; untested | developer reports equal or lower energy; suspend uses bypass; hotplug restart path to test | developer's own |
| S4. CachyOS's tuned EEVDF (0.4 ms slice) | a small kernel patch | no conflict | unmeasured | none |

### 7.4 System settings

Write our own files; do not copy CachyOS-Settings (GPL-3.0, its metadata contradicting itself). Values and ideas are not code, but our files should carry our own reasons and measurements (inferred; owner question O4). Against D119 and D102:

- **Built and measured (task T085, branch base/memory, 2026-12-18):** zram swap the size of memory (at most 16 GiB), zstd, priority 100, zswap off while it is in use, `vm.swappiness=100`, `vm.page-cluster=0`, and systemd-oomd acting on a user's `app.slice` only (30% memory pressure for 10 s, and its swap rule), as the protection until the memory guard of D173 exists and the backstop behind it later ([32](32-guarantees-base-system.md) section 2.2). Element `rouge/memory.bst`; the measurements and what a VM cannot tell are in [32](32-guarantees-base-system.md) section 2.2; checked in every build by integrity test M1.
- **Take as candidates to measure:** `vm.swappiness` and zram or zswap sizing (fdsdk already turns zswap on; zram and zswap together should not both be active, as CachyOS's rule handles), dirty-page ratios, per-device I/O scheduler rules (`none` for NVMe), systemd-oomd policy, journal size, `kernel.nmi_watchdog=0` (saves a periodic interrupt, inferred good for power).
- **Reject, because they cost power:** SATA link power `max_performance`, disks never spinning down, HD-audio power saving off (unless only on mains, as CachyOS does), Nvidia runtime power management only where spec 22 wants it, transparent huge pages `always` until measured.
- **Reject, because they touch security:** `kernel.unprivileged_userns_clone` (ours depends on the agent sandbox design in [05](05-agent-runtime.md)), split-lock mitigation off, `kernel.sysrq=1` beyond what spec 21 allows.
- **Process priorities:** instead of ananicy-cpp and its rule lists, the compositor knows which app has focus and which agent desktops are in the background; it can set cgroup CPU and I/O weights through systemd slices directly (inferred; ties into S1). `gamemode` is in fdsdk if apps ask for it.

Since T513 the image turns off the loading of unused kernel modules by a socket (`os/files/hardening`): netlink families and Bluetooth's protocols that nothing uses are not loaded, and a Bluetooth adapter's protocols load when it appears.

### 7.5 What reaches Flatpak apps

Apps and their runtimes come built from Flathub (D21, D124). They get: the kernel and its configuration, the scheduler, memory and I/O settings, cgroup weights, and run-time dispatch inside their own libraries. They do not get our compiler flags or processor level (sourced for the model: D132 record; inferred for the list). Flathub's runtimes are freedesktop-sdk-based and built at the same baseline as ours (inferred from section 2.1).

## 8. Recommendation (ours, not decided)

1. **Processor level: keep freedesktop-sdk's baseline for the image** (x86-64 v1 as built, Armv8-A). Do not turn on `x86_64_v3`. Reasons: a whole-base rebuild with no public cache, about 1% measured gain for general software, the renderers already dispatch at run time, and v3 would exclude conservative virtual CPUs that agent desktops may land on. Publish a *supported* minimum of x86-64-v2 if one must be stated, since nothing we know needs more (owner question O1). Revisit only if a measurement on our own machines shows a felt gain.
2. **Desktop code:** build at the baseline, keep vello_cpu's run-time detection, use run-time dispatch for any hot loop of ours. Turn on LTO for our Rust (`lto = "thin"` or `"fat"`, `codegen-units = 1`) and measure; it changes nothing outside our elements.
3. **Kernel first, on the Framework 13:** measure K0, then K1 (aarch64 tick rate, full against lazy preemption by boot parameter on x86_64), then a K2 spike (Clang ThinLTO) to answer the Rust and reproducibility questions. Go to K3 (AutoFDO with a pinned profile) only if K2 builds identical bits twice. Leave K4 and K5 until K3 shows a gain.
4. **Scheduler:** keep EEVDF as the default. Build S1 into the compositor and session as part of normal desktop work. Package scx_lavd (S3) as an optional element, first for measurement, with the power service setting its mode; make it a default only if it wins on the measurements in section 9 and costs nothing on D119's. Do not carry BORE (S2) or a slice patch (S4) unless S1 and S3 both fail to deliver and a measurement shows BORE does.
5. **Settings:** write our own sysctl, udev and systemd files from the checklist in 7.4, each with a reason and, where it affects power, a measurement.
6. **Libraries:** none now. If a profile shows a hot library that does not dispatch, add a v3 copy in `glibc-hwcaps` (option b2), never an override (b1).
7. **Profiles as inputs:** any PGO or AutoFDO profile is a committed or checksummed file, never generated in a build, refreshed by a recorded procedure, and checked for host details before it goes into the public repository.

## 9. Measurement plan (a plan, not measurements)

### 9.1 Machines

- **Framework 13, Core Ultra X7 358H (D130):** x86-64-v3, Intel LBR for profiles, the reference for battery and sleep. Uses the rig in spec 22 section 6.1.
- **Alienware desktop:** processor to record; Nvidia; mains power. For gaming-style frame pacing and compile times.
- **A cloud machine without a GPU, two kinds:** one current v3 or v4 instance (for example Google Cloud T2D or C3D, or AWS m7a; 4 to 8 virtual processors) and one deliberately conservative virtual CPU (QEMU `x86-64-v2-AES` or `kvm64`), running agent desktops on pixman and llvmpipe.
- **aarch64:** a Mac VM, for regressions only; it says nothing about power.

### 9.2 What to measure, and the tool

| What a user feels | Measure | Tool (proposal) |
| --- | --- | --- |
| Input latency under load | Time from input event to the frame that shows it, median and 99th percentile, idle and with all cores busy (a kernel build or `stress-ng`) | Compositor timestamps (input event time against presentation feedback); a high-speed camera once, to calibrate |
| Frame pacing | Frame-time distribution, missed frames per minute, while scrolling and while dragging, idle and under load | Presentation-time feedback from our compositor; `perf sched` for wake-up latency |
| Scheduler latency | Wake-up latency percentiles | `schbench`, `cyclictest` |
| App start | Cold and warm start of a few Flathub apps and our own shell surfaces | `hyperfine` with caches dropped (cold) and not (warm) |
| Compile time in a container | Kernel defconfig build and a mid-size Rust project in a rootless Podman container | wall time, three runs |
| Agent desktops | CPU per agent desktop at 1080p, scrolling a terminal; agent desktops per machine before frame times slip | `pidstat`, compositor frame times |
| Battery, idle | Screen on, nothing changing, 1 hour: average power and package idle residency | USB-C meter and RAPL, `turbostat`; spec 22 promise P8 and P9 |
| Battery, under load | A scripted browsing and video loop until 20% | spec 22 rig |
| Sleep | Time to sleep, time to the lock screen on wake, deepest-state residency, failures in 200 cycles, with each scheduler | `sleepgraph`, `/sys/power/suspend_stats` (spec 22 section 6.2) |

Each configuration runs on the same image apart from the one change, three or more times, with the order randomised (proposal).

### 9.3 What would count as worth shipping (proposal)

- **A gain:** at least 5% on a throughput measure (compile time, app start), or at least 10% on a 99th-percentile latency or frame-time measure, on at least one reference machine, beyond run-to-run noise.
- **No loss:** no measure worse than noise on any reference machine, and on the Framework none of spec 22's measures worse at all: idle power, drain asleep, residency, the 200-cycle sleep test.
- **Cost:** reproducible bit for bit in the two-builds comparison; no change to fdsdk's cache keys unless the owner accepts the rebuild; a carried patch only with a named reason and an exit condition.

## 10. Open questions

### 10.1 For the owner

- **O1. Minimum x86_64 processor level.** Options: (a) v1, what freedesktop-sdk builds today, no exclusions; (b) state v2 as the supported minimum without changing the build; (c) v3 for the whole image, a full rebuild without public cache, excluding pre-2013 Intel, Atom-class and fused Pentium and Celeron chips, and conservative virtual CPUs; (d) v1 image with v3 copies of chosen libraries in `glibc-hwcaps`. Our recommendation: (a) for the build, (b) as the stated minimum, (d) later if measured. v4 is ruled out by the reference laptop, which lacks AVX-512.
- **O2. Do we carry a scheduler patch at all?** Our recommendation: not without a measurement; prefer mainline interfaces and sched-ext.
- **O3. sched-ext as a shipped default, an opt-in, or not shipped.** Our recommendation: opt-in for measurement first.
- **O4. Licences.** Is shipping unmodified GPL-2.0 programs (scx schedulers and loader) as separate parts of the image acceptable under D122, as for the kernel and systemd? And do we treat CachyOS-Settings (GPL-3.0) as reference only, writing our own settings? Our recommendation: yes to both.
- **O5. A CI budget for a Clang kernel.** A longer kernel build in every kernel-changing run; size unknown until the spike.
- **O6. Lockdown mode.** If spec 21's question on `integrity` against `confidentiality` ever chooses `confidentiality`, sched-ext schedulers stop loading (section 5.3). Worth noting in that choice.

### 10.2 To measure or check

- Our kernel's actual `.config` on both architectures: tick rate, preemption, `KALLSYMS_ALL`, BTF (section 2.3).
- That an scx scheduler loads and runs under our signed image with `lockdown=integrity`; that it survives 200 suspend cycles; what happens on processor hotplug.
- Whether Clang ThinLTO builds our 7.3 kernel with Rust enabled, using freedesktop-sdk's Clang and rustc; whether two builds are identical; what it does to the relink kit.
- Whether an AutoFDO profile can be recorded under lockdown on the Framework (perf is not blocked in `integrity` mode, sourced: `LOCKDOWN_PERF` is a confidentiality reason) or needs the debug image (D107); whether any aarch64 machine of ours has SPE.
- Whether freedesktop-sdk's public cache holds any `x86_64_v3` artifact.
- The Alienware's processor and level.
- The baseline in section 9 on the Framework 13, before any change.
- Phoronix's figures for the CachyOS level comparison and for BORE, which we could not read.

## 11. Not verified

- Which compiler flags CachyOS's live package builders use (section 1.2).
- Where CachyOS's shipped kernel profiles come from (section 1.3).
- Every row marked (search summary) in section 1.7, Phoronix's included.
- That sched-ext loads under `integrity` lockdown: read in source, not run.
- The kernel configuration table in section 2.3: inferred from scripts, not read from a built kernel.
- Processor-level membership of several older and Apple chips (section 3).
- Size cost of `glibc-hwcaps` copies.
- Reproducibility of Clang ThinLTO and AutoFDO kernel builds.

## 12. Start-up: what runs, and why

Added on 2026-12-15 under D140 ("starts as quickly as possible"). Sections 12.1 and 12.2 are a change made and measured; 12.3 and 12.4 are an inventory with our judgement, **not decisions**: nothing was removed beyond 12.1, and what else goes is for the orchestrator and the owner. The homed rows of 12.3 and 12.4 are as they were then: our own account service replaced homed (D134), and the front end over it, with `vm/config/systemd-homed-firstboot`, is no longer in any build (T1503).

### 12.1 The network wait, and what was changed

**Measured first on the lab desktop** (`main`'s lab image, no desktop, 2026-12-15): 28.2 s in all, of which userspace 15.8 s, and `systemd-analyze blame` put 14.3 s of it on `systemd-networkd-wait-online.service`. `systemctl list-dependencies --reverse network-online.target` named `iscsi.service` and `podman-restart.service` (enabled), and `fwupd-refresh.service` and `podman-auto-update.service`.

**Why they were enabled.** The image is composed with `systemctl preset-all`, and freedesktop-sdk ships no catch-all preset, so every unit with an `[Install]` section is enabled unless a preset line disables it (spec [08](08-base-build.md) section 2.2). Of the units that want `network-online.target`, three were enabled into the boot (read from the unit files of `main`'s image, base run [49601279447](https://github.com/rougeos/rouge/actions/runs/49601279447)):

| Unit | Shipped by | Pulled in by | Wants `network-online.target` |
| --- | --- | --- | --- |
| `iscsi.service` | `components/open-iscsi.bst` | `remote-fs.target`, which systemd's own preset enables in `multi-user.target` | yes |
| `podman-restart.service` | `components/podman.bst` | `default.target` | yes |
| `podman-auto-update.service` | `components/podman.bst` | `default.target` (enabled as a service, not only through its timer) | yes |
| `fwupd-refresh.service` | `components/fwupd.bst` | its timer only, hourly with a random delay of up to an hour | yes, but not at boot |

`systemd-imds-import.service` (cloud instance metadata) also wants the target; its generator did not activate it in the VM, and nothing enables it.

**What changed** (branch `base/startup`):

- **open-iscsi is out of the image.** Nothing in the image depends on it: in freedesktop-sdk 26.08.6 only `components.bst`, `vm/desktop/deps.bst` (the example our list was copied from) and a test stack name it; `udisks` is built without its iSCSI module and `libblockdev` has no iSCSI plugin. Removing it also removes `open-isns`, which nothing else uses, and with them `iscsid`, `iscsiuio`, `iscsi-init`, `isnsd` and their four sockets, and `ibft-rule-generator`. The initramfs already left dracut's `iscsi` module out.
- **Our first preset file.** `rouge/presets.bst` installs `10-rouge.preset`, which sorts before every other preset file and therefore wins: `disable podman-restart.service` and `disable podman-auto-update.service`. Nothing restarts or updates containers at boot; dev environments will start their own containers when they are opened. podman's daily `podman-auto-update.timer` stays enabled (see 12.3).
- Networking itself was unchanged by this (NetworkManager has since taken the place of `systemd-networkd`, T897, [D411](../decisions/D411-networkmanager-now-our-own-later.md)): `systemd-networkd` with fdsdk's `20-wired.network` (DHCP on every wired card), `systemd-resolved`, `wpa_supplicant`. `systemd-networkd-wait-online.service` is still installed and still wanted by `network-online.target`, so anything started later that asks for the network (the fwupd refresh, a `bootc` update by hand) still waits for it; only the boot no longer asks.

**The test that keeps it that way.** S1 in `os/tests/integrity.py` boots the TEST image (Secure Boot, the same disk as the other tests), waits for `systemctl is-system-running --wait`, and **fails** if `network-online.target` or any `*-wait-online.service` left the inactive state before the boot finished (the manager's `FinishTimestampMonotonic`; a timer firing later is reported, not counted). It records, in `results.json` and `results.md`, the `systemd-analyze` line, the top 15 of `systemd-analyze blame` (and the top 15 without device units, which fill the top in a VM), `systemd-analyze critical-chain`, the whole blame, the active sockets, timers and paths, and the network state. No time threshold: these are timings in a VM on a shared runner. It is in the integrity suite because that suite boots the installed, sealed image under Secure Boot on every build; the suite runs on x86_64 only (aarch64 boots are by hand on the Mac, spec 08 section 9.3), so S1 runs on x86_64 only.

### 12.2 Before and after, in the VM

QEMU with KVM on a GitHub runner (4 virtual processors, 4 GiB), OVMF with Secure Boot, swtpm, user-mode network (DHCP answered at once by QEMU). `systemd-analyze` reports no firmware or loader time under this OVMF.

| | Run | `systemd-analyze` | `network-online.target` in the boot | wait-online in blame |
| --- | --- | --- | --- | --- |
| Before (`main`'s images, S1 run by hand) | integrity [49650404445](https://github.com/rougeos/rouge/actions/runs/49650404445) against base [49601279447](https://github.com/rougeos/rouge/actions/runs/49601279447) | 1.074 s (kernel) + 2.949 s (initrd) + 6.240 s (userspace) = 10.265 s | yes: S1 **fails** | 1.875 s |
| After (`base/startup`) | base [49655221502](https://github.com/rougeos/rouge/actions/runs/49655221502), its integrity job | 1.040 s (kernel) + 2.932 s (initrd) + 6.816 s (userspace) = 10.789 s | no: S1 **passes** (both units inactive, never started) | absent |
| After, merged with `main` (tree of commit 535fc5c, built as ce2b2ca) | base [49687737483](https://github.com/rougeos/rouge/actions/runs/49687737483), its integrity job | 908 ms (kernel) + 2.979 s (initrd) + 6.836 s (userspace) = 10.724 s | no: S1 **passes** | absent |

The VM shows the mechanism, not the size of the gain: QEMU's network answers DHCP at once, so the wait costs 1.9 s here against 14.3 s on the lab desktop's real network. The hardware measurement is the orchestrator's to do. In the VM the total did not drop: userspace went from 6.24 s to 6.82 s, within the variation of single boots on shared runners (`systemd-tpm2-setup.service` alone took 1.48 s in one and 2.18 s in the other), and the 1.9 s wait was not on the critical chain because QEMU answered DHCP before the rest of the boot was done. After the change, `systemctl list-dependencies --reverse network-online.target` lists only `fwupd-refresh.service` and `podman-auto-update.service`, neither started at boot. In both runs the update tests (`updates.yml`: `bootc switch` from a registry, and SSH to the VM through a forwarded port) and every other integrity and accounts test passed.

**What else the VM's critical chain shows** (before, 6.24 s of userspace): the TPM. `systemd-tpm2-setup.service` (1.48 s) and `systemd-tpm2-setup-early.service` (0.57 s), then four `systemd-pcrlock-*` services (2.2 s together: `make-policy` 0.64 s, `firmware-config` 0.56 s, `secureboot-authority` 0.54 s, `firmware-code` 0.47 s), all before `sysinit.target`, then `rouge-machine-area.service` (0.77 s). The pcrlock services run only because no preset disables them; their state is already an open question on hardware (Q131). TPM timings under swtpm are not hardware timings.

### 12.3 Units: what is enabled or runs at boot

Read from `main`'s product image (base run 49601279447: the composefs dump of the sealed image, the unit files in its layers, and layerkeep's plan for which element installed each file) and from S1's whole blame in integrity run 49650404445, before the change. The product and TEST images enable the same units; the TEST image adds only drop-ins that log root in on `getty@` and `serial-getty@`. **Time** is from that VM boot; "–" means the unit is not in blame: skipped by a condition, not started at boot, or started with no measurable activation time (for example a `Type=simple` service). Units systemd always runs for itself (journald, udevd, the mount and tmpfiles units, logind, the initrd's units) are left out unless something about them matters here.

**Judgement:** needed; not needed (for a desktop OS as the vision describes it); unsure. With the reason. "Enabled by preset-all" means the unit is on only because nothing disables it (spec 08 section 2.2).

| Unit | Shipped by | What it does | Time | Judgement and reason |
| --- | --- | --- | --- | --- |
| **Network waits and iSCSI (changed, 12.1)** | | | | |
| `systemd-networkd-wait-online.service` | systemd | Waits until every managed link is configured | 1.875 s (14.3 s on the lab desktop) | needed as a unit, not at boot: only `network-online.target` pulls it, and since 12.1 nothing in the boot pulls that |
| `iscsi.service`, `iscsid`, `iscsiuio`, `iscsi-init` (+ 3 sockets) | open-iscsi | iSCSI initiator | 23 ms, 20 ms, 19 ms, 34 ms | **removed** (12.1) |
| `isnsd.service`, `isnsd.socket` | open-isns | iSCSI name server | 10 ms | **removed** with open-iscsi |
| `podman-restart.service` | podman | Restarts containers marked to restart, after the network | 44 ms (plus the network wait) | **disabled** (12.1) |
| `podman-auto-update.service` | podman | Pulls newer images for containers that ask for it | 87 ms (plus the network wait) | **disabled** (12.1) |
| **Containers** | | | | |
| `podman.service` | podman | The root podman API service, started at boot | 31 ms | not needed: `podman.socket` starts it on the first request; enabled by preset-all |
| `podman.socket` | podman | Root podman API socket | – | off since 2026-12-22: containers are per person only (D400) |
| `podman-clean-transient.service` | podman | Prunes podman's transient storage at boot | 186 ms | not needed: `/var` is new at every boot on our image, so there is nothing to prune; enabled by preset-all |
| `podman-auto-update.timer` | podman | Runs the auto-update daily | – | not needed today (no container asks for it); it waits for the network when it fires, not at boot |
| `netavark-dhcp-proxy.service`, `.socket` | netavark | DHCP proxy for containers on macvlan networks | 39 ms | not needed at boot: the service is enabled as well as its socket, so it starts at boot instead of on demand; enabled by preset-all |
| `netavark-firewalld-reload`, `netavark-nftables-reload` | netavark | Re-adds container rules when firewalld or nftables reloads | – | harmless: wanted only by services we do not run |
| **Network and devices** | | | | |
| `systemd-networkd.service` and its sockets | systemd | Wired network (DHCP) | 87 ms | needed |
| `systemd-resolved.service` | systemd | DNS | 50 ms | needed |
| `systemd-timesyncd.service` | systemd | Clock from NTP | 69 ms | needed |
| `systemd-network-generator.service` | systemd | Network units from `ip=` on the kernel command line | 114 ms | not needed: our signed command line carries no `ip=`; in systemd's preset |
| `wpa_supplicant.service` | wpa-supplicant | Wi-Fi client | 33 ms | needed (could start on demand over D-Bus instead of at boot) |
| `bluetooth.service` | bluez | Bluetooth, started when an adapter appears | – | needed |
| `avahi-daemon.service`, `.socket` | avahi | mDNS and service discovery (`.local`, printers) | 160 ms | unsure: printer and `.local` discovery are desktop features, but it answers on the network; enabled by preset-all |
| `avahi-dnsconfd.service` | avahi | Sets DNS servers that are announced over mDNS | – | not needed: resolved handles DNS; enabled by preset-all |
| `cups.service`, `cups.socket`, `cups.path` | cups | Print server | 30 ms | unsure: printing is a desktop feature; how it is offered is not decided |
| `cups-lpd.socket` | cups | Legacy LPD print server, listening on TCP port 515 | 10 ms | not needed: a desktop does not serve printers to the network; enabled by preset-all |
| `pcscd.socket` | pcsc-lite | Smart-card daemon on demand | 30 ms | unsure: smart cards |
| `udisks2.service` | udisks | Disks and removable media | 218 ms | needed; since T322 the system bus starts it when a program first asks. That is the disk service `rouge-disks` (T2034), which starts with the first service manager of a user: the sign-in screen's where one is shown, else the first person's. S1 checks, with a USB disk and no sign-in screen, that neither runs before a sign-in |
| `upower.service` | upower | Battery and power | 220 ms | needed (as udisks) |
| `rtkit-daemon.service` | rtkit | Real-time priority for PipeWire | 136 ms | needed (could start on demand over D-Bus) |
| `seatd.service` | libseat, enabled by fdsdk's `vm/config/seatd` | Seat manager for compositors | – | removed from the product image (T140, section 12.10): logind is the only seat manager |
| `systemd-imdsd.socket` | systemd | Cloud instance metadata, on demand | – | unsure: useful only for agent desktops in a cloud; enabled by preset-all |
| `sshd-unix-local.socket` | systemd's ssh generator, openssh | `ssh` to the local machine over a Unix socket | 1 ms | unsure: whether the product ships an SSH server at all |
| **Security, TPM, audit** | | | | |
| `systemd-tpm2-setup.service`, `-early` | systemd (static) | Creates the TPM storage key systemd's TPM features use | 1.481 s, 567 ms | needed: homed and the machine area use the TPM (D110, D120) |
| `systemd-pcrlock-*` (7 services) | systemd | Builds and locks a TPM PCR policy at every boot | 2.24 s together, before `sysinit.target` | unsure, the largest item after the network wait: nothing of ours uses a pcrlock policy yet; spec 21 proposes using it later; its state leaks a TPM NV index per new disk (Q131); enabled by preset-all |
| `systemd-pcrphase*`, `systemd-pcrmachine`, `systemd-pcrfs-root`, `systemd-pcrproduct`, `systemd-pcrosseparator`, `systemd-pcrnvdone` | systemd (static links and generators) | Measure boot phases into PCRs | 53 to 163 ms each | needed if the TPM policy of spec 21 binds to these PCRs; otherwise unsure |
| `systemd-tpm2-clear.service` | systemd | Clears the TPM on a factory reset | – | unsure: a factory reset that clears the TPM must fit the machine area's design (D110); in systemd's preset |
| `apparmor.service` | apparmor | Loads AppArmor profiles | – | unsure: it did not run (its condition needs AppArmor active in the kernel); whether we use AppArmor is not decided |
| `auditd.service`, `audit-rules.service`, `systemd-journald-audit.socket` | audit, systemd | Kernel audit log | 24 ms, 83 ms | unsure: nothing reads the audit log; costs a little at boot and in the kernel |
| `polkit-agent-helper.socket` | polkit | polkit's authentication helper | 1 ms | not enabled in the product image: no account there has a password that it could check (T2530); the TEST image has it for G16 |
| **Storage, boot loader, updates** | | | | |
| `rouge-machine-area.service` | ours | Opens the machine area (D110) | 773 ms | needed |
| `rouge-accounts.service` | ours | The account service (D114) | – | needed |
| `systemd-homed.service`, `-activate` | systemd | Users' folders | 27 ms | needed |
| `systemd-boot-update.service` | systemd | Copies a newer systemd-boot from `/usr` to the ESP | 58 ms | unsure: our boot loader is signed at sealing; it must be checked that this never replaces it; in systemd's preset |
| `systemd-boot-clear-sysfail.service` | systemd | Clears a failed-boot marker | – | harmless: skipped unless a failed boot was recorded; in systemd's preset |
| `bootc-fetch-apply-updates.timer` | bootc | Every 8 h, fetches and applies an update **and reboots** | – | unsure: it did not run (its condition `/run/ostree-booted` is false on our composefs boot), but if it ever does, it reboots without asking; the update policy is not decided |
| `bootc-publish-rhsm-facts.service` | bootc | Publishes facts to Red Hat Subscription Manager | – | not needed: Red Hat specific; skipped by its condition |
| `ostree-remount.service` | ostree | Remounts an ostree deployment's paths | – | not needed: skipped on our composefs boot (no `ostree=` argument) |
| `fwupd-refresh.timer` | fwupd | Refreshes firmware metadata from LVFS, daily and after a start, with a random delay (T1508; upstream: hourly) | – | needed for firmware updates; unsure about contacting LVFS unasked (D138) |
| `mdmonitor` timers | mdadm | RAID checks, only when `mdmonitor` runs | – | harmless |
| `systemd-sysext`, `systemd-confext` (+ sockets) | systemd | Merge system and configuration extensions | – | unsure: skipped, no extensions; whether we use extensions is not decided |
| `systemd-pstore.service` | systemd | Saves kernel crash records | – | needed |
| `systemd-factory-reset.socket`, `systemd-repart`, `systemd-storage-*`, `systemd-mountfsd`, `systemd-nsresourced`, `systemd-report-*` sockets | systemd | systemd's on-demand services | `systemd-nsresourced.service` 1.603 s; sockets ~0 | unsure: `nsresourced` was started during boot (by a user database lookup, not established) and took 1.6 s in the VM |
| `ldconfig.service` | systemd (static) | Rebuilds the dynamic linker cache | 941 ms | not needed: the image ships `/etc/ld.so.cache`, but `/etc` is new at every boot, so `ConditionNeedsUpdate` makes it run every time |
| `systemd-journal-catalog-update.service`, `systemd-update-done.service` | systemd (static) | Same mechanism for the journal catalog | 62 ms, 16 ms | not needed, for the same reason |
| `plymouth-start`, `-read-write`, `-quit`, `-quit-wait` | plymouth (static) | Boot splash; `quit-wait` holds the login prompts until it ends | 92, 59, 26, 28 ms | removed (T1495, section 12.13): there is no splash |
| `dracut-shutdown.service` | dracut | Unpacks the initramfs for shutdown | 5 µs | harmless |
| `getty@tty1`, `serial-getty@ttyS0` | systemd | Login prompts (root logged in automatically in the TEST image) | – | needed until there is a desktop |
| **User services (each session, not the boot)** | | | | |
| `pipewire`, `pipewire-pulse` (+ sockets), `wireplumber` | pipewire, wireplumber | Sound | – | needed |
| `filter-chain.service` | pipewire | PipeWire filter-chain daemon | – | unsure: no filter is configured |
| `gamemoded.service` | gamemode | GameMode | – | removed (T140, section 12.10) |
| `mpris-proxy.service` | bluez | Media keys from Bluetooth headsets | – | needed if Bluetooth audio is |
| `xdg-user-dirs.service` | xdg-user-dirs | Creates `Desktop`, `Documents` and the like in the home folder | – | not needed, and against the home layout: each user's Home holds exactly `files`, `apps`, `config` and `trash` (vision, D577) |
| `xdg-desktop-portal-rewrite-launchers.service` | xdg-desktop-portal | Fixes Flatpak launchers | – | needed |
| `podman.socket`, `podman.service`, `podman-restart`, `podman-auto-update` (+ timer), `podman-clean-transient` | podman | Rootless podman, per user | – | unsure for the socket (dev environments); not needed for the others today |
| `systemd-tmpfiles-setup`, `systemd-tmpfiles-clean.timer` | systemd | Per-user temporary files | – | needed |

**Done on 2026-12-16 (section 12.6):** `disable *` at the end of `10-rouge.preset`, with the units this table keeps named before it. The units started through static links (`/usr/lib/systemd/system/*.wants/`) are not affected by presets; those need a mask or leaving the component out. The table above is the inventory as it was before that change; section 12.6 says what each unit is now.

### 12.4 Components: what the stacks list

`rouge/system.bst` lists the components below (after this change); `oci/stack.bst` adds `rouge/initramfs.bst`, and `oci/test/stack.bst` adds `test/autologin.bst`. Each line is the element named in the stack, not everything it pulls in: `runtime-minimal` and `platform` alone bring several hundred elements. Judgement, as for the units: **needed**, **not needed** for a desktop OS as the vision describes it, or **unsure**. A "not needed" is a proposal, not a removal.

| Component | What it is | Judgement | Why |
| --- | --- | --- | --- |
| `public-stacks/runtime-minimal` | fdsdk's minimal run-time set (glibc, coreutils, bash and the like) | needed | The base every other element runs on. |
| `platform` | fdsdk's Flatpak platform runtime set (GTK, GStreamer, fonts and other desktop libraries) installed in the host | unsure | Brings most of the image's libraries. The desktop is ours and does not use GTK (D54); what the host itself needs from this set has not been listed. Flatpak apps get their own runtime, not the host's. |
| `apparmor`, `apparmor-profiles` | The AppArmor tools and profiles; `apparmor.service` loads them at boot | unsure | Whether our security model uses AppArmor at all is not decided; the profiles fdsdk ships are generic. |
| `bash-completion`, `bash-config` | Shell completion and bash defaults | unsure | No terminal on the host (vision pillar 6), but the test image and recovery use a root shell. |
| `btrfs-progs` | btrfs tools | needed | The OS, users' and machine subvolumes are btrfs (D36, D101); the machine area and the account service call it. |
| `ccid` | Driver for USB smart-card readers (with `pcsc-lite`) | unsure | Smart cards and security keys in the CCID mode; FIDO keys do not need it. |
| `cups-daemon` | The CUPS print server | unsure | Printing is a desktop feature, but nothing decides how it is offered (host daemon or a portal); see the units table for what it starts. |
| `dbus` | The system and session bus | needed | Everything uses it. |
| `dmidecode` | Reads firmware tables | unsure | A diagnostic; hardware detection (D137) may want it, fwupd does not need it. |
| `dosfstools` | FAT tools | needed | The EFI system partition. |
| `dracut` | Builds the initramfs | needed | Run by `rouge/initramfs.bst` and again by `seal-image` inside the image, from the signed modules (spec 08 section 7.1). Its units do nothing on the running system; see the units table. |
| `exfat-progs` | exFAT tools | needed | Formatting and checking USB drives and SD cards (udisks). |
| `f2fs-tools` | F2FS tools | unsure | Rare on removable media. |
| `flatpak` | The app system | needed | D21. |
| `fscrypt` | ext4 and f2fs folder encryption tool | not needed | Users' folders are encrypted by homed (D120), not fscrypt. |
| `fwupd` | Firmware updates | needed | Firmware updates are part of the product. |
| `gamemode-daemon` | Feral's GameMode, enabled as a user service | removed (T140, section 12.10) | A performance switch for games; it overlaps with our own tuning (Q119) and starts in every session. |
| `gnupg`, `pinentry-ncurses` | GnuPG and its terminal prompt | unsure | Flatpak and podman verify signatures through `gpgme`, which they pull in themselves; the `gpg` tools and a terminal prompt are for a person at a shell. |
| `hosts` | `/etc/hosts` | needed | |
| `iio-sensor-proxy` | Accelerometer and light sensor service | needed | Laptops and tablets (rotation, brightness). |
| `iproute2` | `ip` and `ss` | needed | Network diagnostics and the tests use it. |
| `iptables` | iptables (nftables back end) | unsure | podman's netavark uses nftables directly; nothing else known needs it. |
| `linux-firmware`, `sof-firmware` | Device firmware, Intel audio firmware | needed | Hardware support. |
| `linux-pam`, `shadow` | Authentication and account tools | needed | Sign-in and homed. |
| `open-iscsi` | iSCSI initiator | **removed** | See 12.1. |
| `openssh-systemd` | OpenSSH server and client, `sshd.service` disabled by fdsdk's preset | unsure | Not enabled; the test lab starts `sshd` by hand. Whether the product ships a server at all is not decided. |
| `os-release` | fdsdk's `os-release` | not needed | `oci/image.bst` replaces the file with ours; the element only contributes the file it replaces. Harmless. |
| `pcsc-lite` | Smart-card daemon, socket activated | unsure | As `ccid`. |
| `plymouth` | Boot splash | removed (T1495, section 12.13) | The initramfs left it out already (`dracut-rouge.conf`), and it showed nothing in the main system. An early picture of ours does not need it ([35-early-picture.md](35-early-picture.md)). |
| `podman` | Containers | needed | Dev environments run in containers (vision pillar 6). Several of its units are enabled; see the units table. |
| `polkit` | Authorisation for system services | needed | udisks, homed, logind and our account service rely on it. |
| `steam-devices` | udev rules for game controllers and VR headsets | unsure | Small; gives users access to those devices. |
| `sudo` (with `vm/config/sudo`) | sudo and its default configuration | unsure | Administration is through our own front end (D112); the test image logs in as root. |
| `systemd` | systemd | needed | |
| `tpm2-pkcs11` | A PKCS#11 module backed by the TPM | unsure | Nothing of ours uses it yet. |
| `tpm2-tools` | TPM tools | needed | The machine area uses them (D110). |
| `tzdata` | Time zones | needed | |
| `udisks` | Disk service | needed | Removable media. |
| `upower` | Power and battery service | needed | Laptops. |
| `usbutils` | `lsusb` | unsure | A diagnostic. |
| `util-linux-full` | util-linux | needed | `mount`, `losetup` and the rest; our services call them. |
| `wireless-regdb-bin`, `wpa-supplicant` | Wi-Fi regulatory database and client | needed | Wi-Fi (D35). Whether the client stays wpa_supplicant or becomes iwd is open. |
| `xdg-desktop-portal` | Portals for Flatpak apps | needed | D21. |
| `xwayland` | X11 apps under Wayland | needed | D118. |
| `vm/base-filesystem` | The root directory layout | needed | |
| `vm/config/flathub` | Flathub as a configured remote | needed | D127. |
| `vm/config/journald` | journald settings | needed | |
| `vm/config/networkd` | `20-wired.network` (DHCP on every wired card) and a preset enabling networkd | needed | The network comes up by itself. |
| `vm/config/pipewire` | Enables PipeWire's user sockets | needed | Sound. |
| `vm/config/resolved` | resolved settings and preset | needed | DNS. |
| `vm/config/seatd` | Enables `seatd` | removed (T140, section 12.10) | logind is the only owner of seats and devices (coordinator, 2026-12-18). |
| `vm/config/systemd-homed-firstboot` | Disables homed's first-boot account prompt | needed | Accounts are created through our front end (D114). |
| `vm/config/useradd-default` | Defaults for `useradd` | unsure | Accounts are homed's; only system users and the test image use `useradd`. |
| `vm/mesa-default` | Mesa as the default GL and Vulkan driver | needed | Graphics. |
| `rouge/bootc`, `rouge/bootc-config` | bootc and our configuration of it | needed | Updates and the verified root (D18, D102). |
| `rouge/machine-area`, `rouge/accounts` | The machine area and the account service | needed | D110, D114. |
| `rouge/presets` | Our preset file | needed | 12.1. |
| `components/linux` or `kernel/linux` | The kernel | needed | |
| `rouge/initramfs` (in `oci/stack.bst`) | The initramfs | needed | |
| `test/autologin` (in `oci/test/stack.bst`) | Root logged in on the consoles, wake-on-LAN | test image only | Never shipped. |

### 12.5 Not verified

- The gain on hardware: the VM's network answers at once; the lab desktop's 14.3 s is the figure to check again (the orchestrator's measurement).
- aarch64: S1 runs on x86_64 only, and the change was not booted on aarch64. The change is the same for both (one stack, one preset file).
- Who starts `systemd-nsresourced.service` during boot, and why it takes 1.6 s in the VM.
- That `systemd-boot-update.service` never replaces the signed boot loader.
- Times in 12.3 are from one VM boot under swtpm and KVM, not from hardware.

### 12.6 Round two: the list of what runs is ours (2026-12-16)

Built on the branch `base/startup-2` under D140. **Measured** means read from CI's integrity test S1 (one boot in QEMU with KVM on a shared runner, swtpm, Secure Boot) or from the image job's report; everything else is marked as read from unit files or inferred.

**What changed.**

- **A catch-all preset.** `os/files/presets/10-rouge.preset` names every system unit the product image enables, each with a one-line reason (or "unsure" with what it waits on), and ends with `disable *`. A user preset of the same form (`/usr/lib/systemd/user-preset/10-rouge.preset`) does the same for user units. Both sort before every other preset file, so freedesktop-sdk's own files no longer decide anything. One file of ours sorts before them and adds units: `05-rouge-test.preset` (TEST image only, `test/sleep-evidence.bst`: the on-disk journal's unit).
- **Units turned off** (they were on only because nothing disabled them): `podman.service` (its socket starts it), `podman-clean-transient.service`, `podman-auto-update.timer`, `netavark-dhcp-proxy.service` (its socket stays), `netavark-firewalld-reload`, `netavark-nftables-reload`, `avahi-dnsconfd`, `cups-lpd.socket`, `remote-fs.target`, `remote-cryptsetup.target`, `remote-integritysetup.target`, `remote-veritysetup.target`, `machines.target`, `systemd-udev-load-credentials`, `systemd-userdb-load-credentials`, `systemd-homed` with `-activate` and `-firstboot` (own accounts), `bootc-publish-rhsm-facts`, `ostree-remount`, mdadm's three RAID timers, and the initrd's `dracut-*` units' links in the system (dracut wires them inside the initramfs itself). User units: podman's service, restart, auto-update (and timer) and clean-transient, `xdg-user-dirs.service` (against the home layout, D25) and `machines.target`. The reasons are in the preset files.
- **A limit of presets** (checked with the image's own `systemctl` 261.5 on the aarch64 image): enabling a unit follows its `Also=` whatever the presets say about the other unit. `systemd-networkd.service` enables `systemd-network-generator.service` this way. It is on our list, with that reason, and a drop-in of `rouge/presets.bst` gives it a condition that is never met (it turns `ip=` on the command line into network configuration; our signed command line has none). Measured: it no longer appears in blame.
- **homed.** Its units are no longer enabled (the preset names none of them; before, `systemd-homed.service` was enabled and kept from starting only by the drop-in of `rouge/accounts.bst`, which stays). `pam_systemd_home` is taken out of `system-auth` and `password-auth` by an initial script carried by `rouge/accounts.bst` (public data `initial-script`, which fdsdk's `prepare-image.sh` runs on the composed root before `preset-all`). No freedesktop-sdk element is changed. Checked: the script run on `main`'s image leaves no `pam_systemd_home` in `/etc/pam.d` and changes nothing else in those two files. Not done: leaving homed's files out of the image. They are about 1.4 MB (`systemd-homed`, `systemd-homework`, `homectl`, `pam_systemd_home.so`, units, D-Bus and polkit files), all installed by fdsdk's `components/systemd.bst`; a compose element can only leave out whole split domains, so removing them means deleting files from the composed root in `include/oci-image.yml`, a list to keep in step with systemd's. Proposed only if the bytes matter.
- **Work done at build time instead of at every boot.** `/etc` and `/var` are new at every boot, so systemd's `ConditionNeedsUpdate=` found them older than `/usr` each time and ran `ldconfig.service` (1.0 to 1.3 s, on the critical chain), `systemd-sysusers.service`, `systemd-journal-catalog-update.service` and `systemd-update-done.service`. The image now ships `/etc/.updated` with `/usr`'s time (written in `include/oci-image.yml`; systemd compares modification times, and with whole seconds equal and no nanoseconds the condition is false), a `tmpfiles.d` line creates `/var/.updated` at boot (newer than `/usr`), and the journal's message catalog is built when the image is composed (`journalctl --root --update-catalog`) and linked to `/var/lib/systemd/catalog/database`. The caches and users these units would rebuild are already in the image (`ldconfig` runs as fdsdk's integration command, `systemd-sysusers --root` in the image script). Measured: none of the five `ConditionNeedsUpdate` units ran; the catalog lists 99 entries.
- **Stage two, after a kernel stop (D157).** `rouge/crash-logs.bst` (the collector, its unit, pstore's settings) and the restart 10 s after a panic (`kargs.d/70-rouge-panic.toml`, renamed from the TEST image's `70-rouge-test-panic.toml`) moved from the TEST image into the product image; `rouge-crash-logs.service` is on the product list. The TEST-only preset keeps only the on-disk journal's unit. Integrity test P2 checks the product image's own boot (spec 22 section 11).
- **The check.** S1 fails if an enable link under `/etc/systemd` in the booted TEST image is for a unit whose first matching rule in our preset files is not `enable`, if an `enable` rule of ours matches no enabled unit, if a `10-rouge.preset` does not end with `disable *`, or if a `ConditionNeedsUpdate` unit ran or the catalog is empty. The image job writes each image's enable links to `enabled-units-<variant>-<arch>.txt` in its report and fails if a TEST-only file reaches the product image.

**Before and after, in the VM** (x86_64, same runner type; single boots, so the timings carry the variation of 12.2).

| | Run | `systemd-analyze` | Services that ran (in blame) | Units in blame | Enable links, product / TEST |
| --- | --- | --- | --- | --- | --- |
| Before (`main`) | base [49908830377](https://github.com/rougeos/rouge/actions/runs/49908830377) | 1.200 s + 3.151 s + **10.869 s** = 15.222 s | 90 | 209 | 130 / 132 (composefs dump of base 49820361991) |
| Before (`main`, earlier) | base [49820361991](https://github.com/rougeos/rouge/actions/runs/49820361991) | 992 ms + 2.940 s + **9.467 s** = 13.400 s | 90 | 209 | 130 / 132 |
| After (`base/startup-2`, 7a5aaa4) | base [49911626874](https://github.com/rougeos/rouge/actions/runs/49911626874) | 1.061 s + 2.984 s + **8.452 s** = 12.498 s | 82 | 200 | 89 / 91 |
| After, with stage two (9750039) | base [49929894940](https://github.com/rougeos/rouge/actions/runs/49929894940) | 914 ms + 2.835 s + **5.430 s** = 9.179 s | 82 | 200 | 90 / 91 |

The critical chain lost `ldconfig.service` and `systemd-update-done.service`; it now runs through `systemd-tpm2-setup.service` (3.9 s under swtpm) and `systemd-pcrlock-firmware-code` and `-make-policy` to `sysinit.target`. Enabled units: 77 in the product image (63 system, 14 user), 79 in the TEST image (two TEST-only system units). After stage two (below) the crash-log collector moves to the product list: 78 and 79. Every test of both runs passed (integrity, accounts short and O, updates). The two after-runs differ by 3 s of userspace with the same units (`systemd-tpm2-setup` 3.9 s against 1.2 s, `systemd-nsresourced` 3.9 s against 1.4 s): single VM boots on shared runners vary by that much, so the table shows which units ran, not a time gain.

**What still runs at every boot, and why** (read from unit files and S1's blame):

- `systemd-tpm2-setup.service` (3.9 s in the VM, 1.5 to 4.1 s across runs): makes sure the TPM's storage key exists and writes its public key under `/var/lib/systemd`, which is new at every boot, and sets up systemd's NvPCRs. Machine-specific TPM work; it cannot be done at build time. Part of spec 21's design.
- `systemd-nsresourced.service` (3.9 s, not on the critical chain): started on demand during the boot. Inferred, not shown: its socket also listens in `/run/systemd/userdb/`, so a user lookup during boot (our account service makes users known through userdb) starts it. Kept on as "unsure": what it serves (unprivileged user namespaces for nspawn, mountfsd) is not used by anything of ours known today; turning its socket off would stop the start.
- The seven `systemd-pcrlock-*` services (about 1.9 s together, two on the critical chain): see below.
- `rouge-machine-area.service` (0.9 s): opens the machine area; needed.
- `plymouth-*` (statically wanted by the component; `plymouth-quit-wait` is on the critical chain, 34 ms): no splash is shown. Removed since: `components/plymouth.bst` is no longer in `rouge/system.bst` (T1495, section 12.13).

**The pcrlock services** (read from the unit files of the image's systemd 261.5 and its manual; not disabled, the decision is spec 21's and Q131's). All have `ConditionSecurity=measured-uki` and run before `sysinit.target`.

| Unit | What it does | Writes |
| --- | --- | --- |
| `systemd-pcrlock-firmware-code` | Records the firmware's code measurements (PCR 0, 2) from the event log as the expected values | `/var/lib/pcrlock.d/250-…`, `550-…` |
| `systemd-pcrlock-firmware-config` | The same for firmware configuration (PCR 1, 3) | `/var/lib/pcrlock.d/` |
| `systemd-pcrlock-secureboot-policy` | Secure Boot variables (PCR 7) | `/var/lib/pcrlock.d/230-…` |
| `systemd-pcrlock-secureboot-authority` | The Secure Boot certificates that approved this boot (PCR 7) | `/var/lib/pcrlock.d/620-…` |
| `systemd-pcrlock-file-system` | The root file system's identity as measured into PCR 15 | `/var/lib/pcrlock.d/060-…` |
| `systemd-pcrlock-machine-id` | The machine ID as measured into PCR 15 | `/var/lib/pcrlock.d/820-…` |
| `systemd-pcrlock-make-policy` | Computes the set of acceptable PCR values from all of the above and stores it in a TPM NV index (allocated if none is known) as a `PolicyAuthorizeNV` policy | the TPM NV index; `/var/lib/systemd/pcrlock.json`; a credential on the ESP |

What consumes it: systemd's own TPM users when told to bind to pcrlock (`systemd-cryptenroll --tpm2-pcrlock=`, `systemd-creds`, `systemd-repart`, which pick up `pcrlock.json` when it exists). Nothing of ours uses those: the machine area and the machine ID use `tpm2-tools` directly with no PCR policy, the account service uses passwords, and no LUKS volume of ours carries a systemd TPM token. **Measured** in S1 of base [49929894940](https://github.com/rougeos/rouge/actions/runs/49929894940): all seven ran and succeeded; `make-policy` wrote its policy to a new TPM NV index (`0x19EC6B6`, beside systemd's NvPCR indices `0x1D10200` to `0x1D10203`), to `/var/lib/systemd/pcrlock.json` and to `/boot/loader/credentials/pcrlock.<machine id>.cred`, binding PCRs 0, 1, 2, 3, 7, 13, 14 and 15 (it dropped 4, 5 and 11 as not recognized); the machine area's LUKS header has no token. Nothing in that boot read the policy. What disabling costs: nothing today, by that reading; later, the work of spec 21 (PCR 7 through pcrlock's updatable NV policy) would have to turn them back on with their state kept on disk, since with `/var` in memory each boot recomputes everything and, on a disk without the ESP credential, allocates a new NV index (Q131 (a)). What keeping them costs: about 1.9 s of the boot in the VM, two of them on the critical chain, and the NV index leak on hardware.

**Unsure, kept on** (as of this round; settled since in 12.14, and what is left in Q157): `getty@` on the product image, `avahi-daemon`, `cups` (service, socket, path), `pcscd.socket`, `seatd`, `systemd-oomd`, the pcrlock services and `systemd-pcrextend.socket`, `systemd-tpm2-clear` and `systemd-factory-reset.socket`, `apparmor`, `auditd` with `audit-rules` and the journal's audit socket, `systemd-boot-update`, `bootc-fetch-apply-updates.timer`, `dracut-shutdown`, `systemd-sysext`, `systemd-confext` and the sysext socket, `systemd-mountfsd.socket`, `systemd-nsresourced.socket`, the two `systemd-report` sockets, the two `systemd-storage` sockets (system and user), `systemd-imdsd.socket`, `podman.socket` (system and user), `netavark-dhcp-proxy.socket`; user units `obex`, `filter-chain`, `gamemoded`.

**Not verified.** The gain on hardware (the lab desktop was not used). aarch64: S1 runs on x86_64 only; the aarch64 image builds with the same files, and the preset result was simulated on it with its own `systemctl`, not booted. The `accounts=homed` build was not built or run on this branch. That nothing uses pcrlock's output is read from our sources and from one boot's state (no consumer can be proven absent by a test). Who starts `systemd-nsresourced` during boot.

### 12.7 Round three: pcrlock and the update timer off, the loader update, nsresourced (2026-12-16)

Decided by the orchestrator on 2026-12-16 from section 12.6's findings; built on `base/startup-2` and measured in base run [49944737192](https://github.com/rougeos/rouge/actions/runs/49944737192).

- **The seven `systemd-pcrlock-*` services are off.** Nothing reads the policy they build (12.6, measured), they cost about 1.9 s in the VM, and with `/var` in memory a disk without their credential gets a new TPM NV index at every boot, which filled the lab machine's index space (Q131). Spec 21's design, when built, brings them back with their state kept on disk. `systemd-pcrextend.socket` stays on. **Measured:** the TPM holds 4 NV indices after each of four boots of the same disk (systemd's NvPCR indices `0x1D10200` to `0x1D10203`); S1 now records the count at each boot, so a leak would show.
- **`bootc-fetch-apply-updates.timer` is off.** It fetches, applies and reboots without asking; the update policy is not decided, and such a timer must not be one condition away from running.
- **`systemd-boot-update.service` stays on, guarded.** What it does, read from systemd 261.5's `bootctl` source (`src/bootctl/bootctl-install.c`) and its unit: at every boot it runs `bootctl --variables=no --graceful update`, which looks in `/usr/lib/systemd/boot/efi/` for `systemd-boot<arch>.efi`, **skips the plain file when a `.efi.signed` file of the same name is beside it** and copies the signed one instead, and replaces `/EFI/systemd/systemd-boot<arch>.efi` (and `/EFI/BOOT/BOOT<ARCH>.EFI` if that is a systemd-boot) only if the one in `/usr` is a newer version of the same boot loader. Our sealing step (`os/tools/seal-image`, step 2) signs the loader with the image's `db` key and writes `systemd-boot<arch>.efi.signed` there, so in every sealed image, product or TEST, the copy it would make is the signed one, signed with the same key as the image's UKI. It could copy an unsigned loader only from an image without the signed file (an unsealed build); a drop-in (`ConditionPathExistsGlob=/usr/lib/systemd/boot/efi/systemd-boot*.efi.signed`) now keeps it from running then. **Who updates the loader at an OS update today:** only this unit, at the first boot of the new image. bootc 1.17.6 runs `bootctl install` only in `bootc install` (`install_composefs_bootloader`, called from `setup_composefs_boot`); its upgrade and switch write boot entries (UKIs), not the loader. **The updates test does not show it:** every image it updates between carries the same systemd, so `bootctl update` finds the same version and copies nothing (its message goes to the journal, not the console, so the test's logs show only the unit starting and finishing, 18 times). Not checked: an update that brings a newer systemd-boot; and a key change, where a loader signed with a new key would be copied before the firmware trusts that key (the same question as for the UKI, spec 21).
- **`systemd-nsresourced` is no longer started at boot.** Confirmed what started it: its socket links itself into `/run/systemd/userdb/`, and every user lookup through the user database asks each socket there. A drop-in resets the socket's `Symlinks=` to the varlink registry link only. **Measured:** the socket is active and the service inactive after each of four boots, where it had taken 1.4 to 3.9 s. What still reaches it: programs that connect to `/run/systemd/io.systemd.NamespaceResource` directly (systemd-nspawn and systemd-mountfsd for unprivileged containers and mounts). What we ship does not use it: bubblewrap (Flatpak) makes its own user namespaces, rootless podman uses `newuidmap` and `/etc/subuid`, and our account service's users are answered by its own socket (`com.rougeos.Accounts`) through userdbd. What is lost: user names for user ID ranges nsresourced has handed out, of which there are none while nothing asks it.

**Before and after, in the VM** (several boots in one run since this round: S1 restarts the same disk three times after the first boot; the first boot also creates the machine area).

| | Run | Userspace, boot 1 (and boots 2 to 4) | Services that ran | Units in blame | Enable links, product / TEST |
| --- | --- | --- | --- | --- | --- |
| Before this round | base [49929894940](https://github.com/rougeos/rouge/actions/runs/49929894940) | 5.430 s (one boot) | 82 | 200 | 90 / 91 |
| Before this round, earlier | base [49911626874](https://github.com/rougeos/rouge/actions/runs/49911626874) | 8.452 s (one boot) | 82 | 200 | 89 / 91 |
| After | base [49944737192](https://github.com/rougeos/rouge/actions/runs/49944737192) | 4.405 s (4.088, 4.092, 4.131 s) | 73 (73, 73, 73) | 191 | 82 / 83 |

Enabled units: 70 in the product image, 71 in the TEST image. Every test of the run passed.

**What the critical chain shows now.** `systemd-boot-update.service` is on it, at about 1.0 s (it was 52 ms in 12.3), as is `systemd-boot-random-seed.service` off the chain at about 0.95 s: both are the first units to touch the ESP, and the pcrlock services no longer come before them. Inferred, not shown: they wait for the ESP's device and mount, not for their own work. (Shown in 12.11: they wait for the ESP's mount, which PID 1 holds back while its limit on reading the mount table is in force.) The unit is upstream's, ordered `Before=sysinit.target`, which a drop-in cannot remove; if the wait is confirmed, the update could run later in the boot from a unit of ours.

### 12.8 On the lab desktop, stage by stage (2026-12-17)

The same machine (the lab's x86_64 desktop, the lab image built from `main`), measured by the coordinator with `systemd-analyze` after each stage landed. The VM figures above overstate the gain: on real hardware the first two stages changed almost nothing, and the third is the one that shows.

| Image from `main` | Userspace | Whole start, power-on to ready | Services that ran |
| --- | --- | --- | --- |
| Before the start-up work (`897f9e8`) | 3.28 to 3.32 s (2 boots) | 15.8 s | not recorded |
| Stages one and two (`a20ad55`) | 3.23 s (1 boot) | 15.6 s | 86 |
| Stage three (`69b080b`) | 2.84, 2.85, 2.85 s (3 boots) | 15.3 s | 77 |

- **Where the rest of the time goes.** Of the 15.3 s, the machine's firmware takes 9.5 s before our boot loader runs, the loader 0.6 s, the kernel 0.9 s, the initrd 1.4 s and userspace 2.85 s. The firmware's share is the machine's, not ours, and is not investigated here.
- **What is left in userspace.** `sysinit.target` is reached at 2.57 s and everything after it takes 0.27 s, so the remaining time is before `sysinit.target`. The slowest units there: `systemd-tpm2-setup.service` 1.25 s, `systemd-boot-update.service` 1.0 s and `systemd-boot-random-seed.service` 1.0 s (the last two were about 0.93 s before stage three, so they were not made slower by it on this machine). Why each takes a second is not established. (Established in 12.11: the ESP's mount waits for PID 1's limit on reading the mount table; `systemd-tpm2-setup` waits for it too.)
- **`systemd-nsresourced`** is inactive after each of the three boots, as in the VM.
- **TPM NV indices.** The TPM held 50 after each of the three boots: no new one per boot. The 50 are the earlier leak ([Q131](open-questions.md)), which this stage stops and does not clean up.
- No failed units at any boot.

### 12.9 A smaller image: firmware without a driver, locales stored once (2026-12-18, task T095)

From the first weekly performance review (task T092), which found two large parts of the image that nothing could use. Both are cut in the build; nothing is removed that the system can ask for.

| | x86_64 before | x86_64 after | aarch64 before | aarch64 after |
| --- | --- | --- | --- | --- |
| Image, uncompressed | 4,860 MB | 3,583 MB | 5,076 MB | 4,067 MB |
| Image, zstd | 1,895 MB | 1,326 MB | 1,928 MB | 1,627 MB |
| TEST image as the registry serves it (gzip) | 2,352 MiB | 1,746 MiB | | |

- **Firmware.** freedesktop-sdk's linux-firmware carries firmware for every device Linux supports; our kernel builds drivers for only some. A new element, `rouge/firmware.bst`, stands in the image for linux-firmware and keeps the part that the kernel as built can ask for (`os/files/oci/firmware.py`): every name a module or a built-in driver declares, every firmware path their code names, judged by directory group so that undeclared older versions stay, and whatever a kept link points to. The only entry written by hand is the AMD processor microcode. Every rule only adds; when in doubt a group is kept (all of `nvidia/`, for the open-source driver, is). 489 of 992 MB go on x86_64 (116 groups: network cards for servers and data centres, about 40 Qualcomm phone and laptop chip folders, and others without a driver here) and 222 MB on aarch64. linux-firmware and the kernel are not changed, so both keep their public cache keys.
- **The check, in every image build:** the build fails if a module or built-in driver in the image declares a firmware file that the unfiltered linux-firmware has and the image lacks, or if a firmware link points to nothing. 2,261 declared names on x86_64 and 2,228 on aarch64, no problem.
- **Locales.** The compiled locales held 1,018 MB for 233 MB of distinct content, because BuildStream's artifacts keep no hard links and each identical file arrived as its own copy. Identical files (same bytes, mode, owner, time and attributes) are now hard links again before the image is packed (`os/files/oci/link-identical.py`): 3,214 of 6,000 files, 786 MB. The layer tool keeps a link with its target, and the sealing check still passes.
- **Updates.** A routine update is unchanged: 62.5 MiB when only our files change, 143.1 MiB when the kernel changes. The one update that crosses this change is large (815 MiB received on the lab desktop).
- **On the lab desktop** (updated through bootc to the cut image, run 50202733479): the kernel log's firmware and microcode lines are the same as on the uncut image (the wireless card's, Bluetooth's and the Intel NPU's firmware, the same microcode revision), the same network, Bluetooth and sound devices are present, Nvidia's driver loads, no unit fails, start-up is 15.3 s as before; the firmware tree went from 1,128 MB and 4,686 files to 658 MB and 4,099. Not compared: a wireless scan.
- **Not verified:** that a real kernel update keeps the firmware layer's digest (the update test swaps only kernel files). A kernel that gains a driver gains its firmware at the same build, because the kept set is derived from the kernel each time.

### 12.10 seatd and gamemode out of the product image (2026-12-18, task T140, on `main`)

Two leftovers of the session layout ([32](32-guarantees-base-system.md) section 2.2.1, points C1 and C5).

**seatd.** logind is the only owner of seats and devices in the product image (coordinator, 2026-12-18; C1). `vm/config/seatd` (its preset, `enable seatd.service`) is no longer listed by `rouge/system.bst`; nothing else in the product image depends on freedesktop-sdk's `components/libseat.bst`, so seatd's program, its unit and libseat leave the product image with it. Our `enable seatd.service` preset line and the `seat` group we created for it (`rouge-seat.sysusers`, spec [08](08-base-build.md) section 7.2) are gone too. The TEST image's compositor `anvil` links libseat, so the TEST image still carries seatd's program and unit, never enabled (our `disable *`). The graphics test tool now starts anvil in a logind session of its own, through libseat's logind backend (freedesktop-sdk builds libseat with `-Dlibseat-logind=systemd`):

```
systemd-run --unit=rouge-test-anvil --collect \
  -p PAMName=login -p TTYPath=/dev/tty7 -p StandardInput=tty-force \
  -p TTYReset=yes -p TTYVHangup=yes -p TTYVTDisallocate=yes \
  --setenv=XDG_SESSION_TYPE=wayland --setenv=XDG_SESSION_CLASS=user \
  --setenv=LIBSEAT_BACKEND=logind  .../anvil --tty-udev
```

The service's PAM stack (pam_systemd) opens a session on tty7, so on seat0 with VT 7; logind lets it take the screen and input devices while VT 7 is the one on screen, and gives it the runtime folder `/run/user/<uid>`. Started as root by the test tool; a desktop session has the same shape with `User=` set to the account and a PAM service of its own. Integrity test G1 checks the session (active, type `wayland`, seat0, its own VT, seatd not running), and the image job's lint step fails if a product image carries seatd or gamemode's daemon.

**gamemode, what it did** (Feral's GameMode 1.8.2, freedesktop-sdk `components/gamemode-daemon.bst`, read in its source at the pinned commit; its configuration CHECKED in the image, spec 32 section 7). `gamemoded` was a user service enabled in every session by our user preset, and D-Bus-activated by any client: a game linked to libgamemode, `gamemoderun`, or a Flatpak app through the portal's GameMode interface. While a client asks, with freedesktop-sdk's `/etc/gamemode.ini`: the processor governor goes to `performance` (`desiredgov`), and `kernel.split_lock_mitigate` to 0 (`disable_splitlock=1`), both through pkexec helpers (`cpugovctl`, `procsysctl`) whose polkit actions refuse everyone but root and members of a `gamemode` group (created by its sysusers file; a polkit rule lets that group in without a password, and a limits file lets it renice to -10); the client's I/O priority goes to best-effort level 0 (`ioprio=0`, no privilege needed); the screen saver is inhibited (`inhibit_screensaver=1`); renice and soft real-time are off; GPU settings are off unless configured. For an ordinary account the governor and split-lock changes failed; anyone an administrator added to `gamemode` could change both machine-wide without a password.

**gamemode, what changed.** `components/gamemode-daemon.bst` is no longer listed, and our `enable gamemoded.service` user preset line is gone. `libgamemode` and `gamemoderun` stay (freedesktop-sdk's `platform.bst` lists them); with no daemon a client is told that game mode is unavailable and runs on.

**Settled by the OS coordinator on 2026-12-18** (a choice of what the image carries, undone by one line in `rouge/system.bst`; not one of the numbered decisions): gamemode is dropped rather than shipped with our own settings. Reasons: nothing of ours uses it; its two machine-wide effects (the governor and split-lock protection) work against D119 and our own power rules, and its per-app effects (I/O priority, screen-saver inhibition) are decisions the session should make from focus and from what is on screen ([32](32-guarantees-base-system.md) section 2, D86), not on an app's request; and a tamed version would still be a daemon in every session that does next to nothing. If games need a "game mode" later, it belongs in the session's own priority and power rules.

### 12.11 The second before `sysinit.target`, the TPM setup, the initramfs (2026-12-18, task T096)

From the first weekly performance review (T092). Built on `base/startup`; read in systemd 261.5's source (the version freedesktop-sdk 26.08.6 builds) and measured in integrity test S1, which now records, for each of its four boots, systemd-analyze's stages and the time of the units below (`startup` in `results.json`).

**Why three units took a second each.** `/boot` is the ESP, mounted on first use by an automount that `systemd-gpt-auto-generator` makes. `systemd-boot-update` and `systemd-boot-random-seed` (`bootctl`) and `systemd-tpm2-setup` (which copies its NvPCR anchor credential to `/boot/loader/credentials`) all touch it before `sysinit.target`. Measured (integrity run [50267047943](https://github.com/rougeos/rouge/actions/runs/50267047943), main's images): `bootctl`'s request at 6.760 s, the ESP's file system check done at 6.900 s, the mount started at 7.600 s, and the three units finished within 50 ms of it; nothing else in the journal in between. Run by hand on the booted system, each `bootctl` call took 22 to 28 ms. The cause, in the source: PID 1 reads `/proc/self/mountinfo` through an event source limited to 5 dispatches a second (`src/core/mount.c`), and while that limit is in force it holds back every mount start job (`unit_start()` in `src/core/unit.c` returns `-EAGAIN`) until the window ends. The mounts early in our boot (the root, `/var`, `/tmp`, `/home`, the users' and machine subvolumes, the journal's bind) reach it: inferred from the mounts and from the fix's effect below; the limit's state is logged only at debug level, which was not turned on. systemd documents an override for this case (`$SYSTEMD_DEFAULT_MOUNT_RATE_LIMIT_BURST`, `docs/ENVIRONMENT.md`).

**What changed.**
- `rouge/presets.bst` installs `/usr/lib/systemd/system.conf.d/50-rouge-mount-rate-limit.conf`: `ManagerEnvironment=SYSTEMD_DEFAULT_MOUNT_RATE_LIMIT_BURST=100`, which PID 1 sets in its own environment before it sets up the mount monitor (`parse_configuration()` before `manager_startup()` in `src/core/main.c`); services do not inherit it. Cost: during a storm of mounts in PID 1's own namespace, PID 1 may read the mount table up to 100 times a second instead of 5; mounts inside containers and Flatpak sandboxes are in their own namespaces.
- `systemd-tpm2-setup.service`, the main system's half of systemd's TPM setup, no longer runs (a drop-in with a condition never met; the unit is static, so a preset cannot). The initrd's half, `systemd-tpm2-setup-early.service`, still runs: it creates systemd's storage key (SRK) if missing, writes its public key under `/run/systemd`, and initializes systemd's NvPCRs. The main half only repeated that and stored copies: the SRK's public key and the NvPCRs' encrypted anchor secret in `/var/lib/systemd` (in memory on our image) and the anchor on the ESP, so that the next initrd reuses it rather than making a new one. Nothing of ours reads any of them: the machine ID and the machine area derive their keys from primary keys of their own (`tpm2_createprimary`, no SRK), the account service uses passwords, no volume of ours has a systemd TPM token, and no policy binds to an NvPCR. Spec 21's planned key list is our own code over `PolicyAuthorizeNV` and does not use the SRK or the NvPCRs; spec 04's encrypted TPM sessions could be salted with the SRK, whose public key the initrd's half still writes. On a disk that already has the anchor on its ESP, it stays and is reused; on a new disk the initrd makes a new anchor at every boot, which changes nothing anything reads. Turning the initrd's half off too (it takes 0.37 to 0.44 s in the VM, inside the initrd) is the larger question of Q131 (b): the NvPCRs are the only TPM objects of ours that count towards the dictionary-attack lockout.

**Before and after, in the VM** (S1, four boots of the same disk; single boots on shared runners vary, see 12.6).

| | Run | Userspace, boots 1 to 4 | `systemd-boot-update` | `systemd-boot-random-seed` | `systemd-tpm2-setup` | `sysinit.target` reached after |
| --- | --- | --- | --- | --- | --- | --- |
| Before (`main`, 6d2e68d) | base [50254138052](https://github.com/rougeos/rouge/actions/runs/50254138052) | 4.404, 4.104, 4.112, 4.093 s | 1.000, 0.963, 0.961, 0.976 s | 0.953, 0.934, 0.907, 0.921 s | 0.990, 0.954, 0.943, 0.964 s | `systemd-boot-update` |
| After (a7d2e9d) | base [50269697812](https://github.com/rougeos/rouge/actions/runs/50269697812) | 3.647, 3.400, 3.196, 3.346 s | 0.242, 0.250, 0.202, 0.267 s | 0.242, 0.227, 0.207, 0.253 s | skipped | `systemd-update-utmp` (the journal's flush, tmpfiles, auditd) |
| After, with the banner (8963d1a) | base [50278627176](https://github.com/rougeos/rouge/actions/runs/50278627176) | 5.154, 3.500, 3.548, 3.598 s | 0.255, 0.260, 0.211, 0.269 s | 0.256, 0.140, 0.248, 0.209 s | skipped | as above |

In the second after-run the first boot was slower in two units that this work did not touch (`initrd-switch-root` 2.27 s against 1.6 to 1.7 s, the machine area 1.22 s against about 0.4 s; the first boot also creates the area), the spread of single boots on shared runners. The ESP's mount now starts 2 ms after its check ends. `sysinit.target` is reached at 2.71 s of userspace instead of after the ESP's units, and the critical chain runs through `rouge-machine-area.service` (0.37 to 0.79 s). The two `bootctl` units still take about 0.2 s, now their own work and the check of the ESP. The lab desktop's numbers are the coordinator's to measure (task T096).

**The switch from the initramfs** (`initrd-switch-root.service`, 1.6 s in the VM, 1.7 s on the lab desktop; read from S1's journal, not dug further). In run 50264150468: "Switching root" at 3.959 s; the initrd's journal receives its stop at 4.39 s (the old manager stopping the initrd's units and processes); the kernel registers the vsock family at 4.80 s, the first sign of the new manager's own start-up (it loads that module before its first message); its first message at 5.49 s; its first job queued at 5.499 s; units loaded and the first ones starting by 5.94 s. So about 0.85 s in the old manager, about 0.7 s in the new manager before it logs anything, and about 0.45 s loading units and running generators. Not established: what the new manager does in its first 0.7 s.

**The initramfs, measured** (the UKI's `.initrd` of the lab image of 6d2e68d, `rouge-lab` on GHCR; x86_64). 44.2 MB in the UKI against 21.4 MB for the kernel: 0.3 MB of processor microcode, 8.8 MB of firmware stored uncompressed because it is already compressed, and 35.1 MB of zstd holding 123 MB (1,886 files). The largest parts, uncompressed: udev's hardware database 13.9 MB, kernel modules 39.5 MB (288 files: XFS 9.0, btrfs 5.0, CIFS 3.0, F2FS 2.1 and others), systemd's libraries 9.9 MB, libcrypto 6.6 MB; and the firmware for Wi-Fi cards and Intel's sensor hub. dracut puts in what its default modules ask for on a generic build: `lvm`, `mdraid`, `crypt`, `systemd-cryptsetup`, `fido2`, `pkcs11`, `nvdimm`, `virtfs`, `virtiofs`, `qemu-net`, `hwdb`, `i18n`, `lunmask`, `resume` and others, none of which our boot uses: the root is a plain btrfs partition, the machine area is opened after the switch, and the initrd asks for nothing (`rd.shell=0`, `rd.emergency=reboot`). Recompressing at dracut's level what a "find the disk" initramfs would keep gives about 21.5 MB of zstd plus 0.9 MB of firmware and the microcode, about 22.7 MB in all: about 21.5 MB less in each kernel update. The groups it would drop, with their compressed size: the hardware database 2.1 MB; file systems other than btrfs, erofs, overlay 3.0 MB; their tools 1.4 MB; LVM, RAID and LUKS 2.4 MB; FIDO2, PKCS#11 and curl 1.5 MB; network and Wi-Fi drivers with their firmware 8.2 MB; virtio-fs, 9p, NVDIMM, FireWire, Thunderbolt, iSCSI, Type-C, Surface, MMC and card readers 1.3 MB; GLib 1.6 MB (who pulls it in was not looked up). **Settled by the OS coordinator on 2026-12-18: the cut is made, with one limit.** Everything that is not about finding the disk goes (the network and Wi-Fi drivers with their firmware, the file systems we do not boot from, LVM, RAID and LUKS, FIDO2 and PKCS#11, the hardware database, keymaps). Every driver for a disk or its controller that dracut puts in today stays, MMC, SD and card readers and USB storage included, and Intel VMD: the image is one for all machines, and a machine whose disk is not found does not start at all, which costs far more than the megabyte or two those drivers take. The image build checks that the drivers of the test VM's and the lab desktop's disks are in the initramfs, and the lab desktop is started from it before it lands. What it gives up is written with it: a root on LVM, RAID or LUKS, a prompt in the initramfs (a keyboard map would have to come back), and a network boot. Its own task follows T096.

### 12.12 An initramfs that only finds the disk (2026-12-18, task T195)

The cut settled in 12.11, built. dracut keeps its generic selection (no host-only build), with these changes in `10-rouge.conf` (`os/files/bootc/dracut-rouge.conf`):

- **dracut modules left out:** `lvm`, `mdraid`, `dmraid`, `dm`, `crypt`, `crypt-lib`, `systemd-cryptsetup`, `fido2`, `pkcs11`, `pcsc`, `virtfs`, `virtiofs`, `qemu-net`, `lunmask`, `i18n` (keymaps, console fonts, `systemd-vconsole-setup`), `ostree` (its `ostree-prepare-root` only runs with `ostree=` on the command line, which a composefs-native bootc image never has; bootc's own `bootc-root-setup` mounts our root; GLib left with it), and `hwdb`.
- **File systems:** `filesystems+=" btrfs erofs overlay "`. Without a list, dracut puts in every file system the kernel has as a module. vfat, for the ESP, is built into our kernel.
- **Drivers left out by name** (`omit_drivers`): Wi-Fi on SDIO (libertas, mt76/mt7921s) with its firmware, `nbd`, `nvme_tcp`, the HID drivers outside the kernel (`hid_*`, I2C HID, Intel's ISH with its firmware, AMD's sensor hub, Surface HID, Wacom, uhid), `applespi`, `gpio_keys`. The keyboard drivers built into the kernel (atkbd, i8042, usbhid, hid-generic) stay, and simpledrm is built in, so the console can still show an error.
- **A hardware database of one entry** (`90rouge-tpm2-hwdb`): `systemd-tpm2-setup-early`, which runs in the initrd, reads `TPM2_BROKEN_NVPCR` from udev's database (`60-tpm2-id.rules` imports it; `src/shared/tpm2-util.c`) to leave alone the NvPCRs of a TPM whose firmware breaks them (an STMicro part, firmware 73.4). No rule that finds a disk reads the database. freedesktop-sdk ships only the compiled database, so the module carries our copy of systemd 261.5's `60-tpm2.hwdb` and fails the build if the system's database has a `TPM2_` property the copy lacks. The result is 256 bytes in place of 13.9 MB, and the initramfs stays bit-for-bit reproducible (two builds of the aarch64 initramfs compared).

**What stayed, deliberately:** every driver for a disk or its controller that dracut put in before (on x86_64: NVMe, Intel VMD, MMC, SD and the card readers, VMware's and Xen's SCSI, the Hyper-V PCI bus, virtio over MMIO, the NVDIMM pmem drivers, FireWire SBP-2, Thunderbolt; on aarch64 also the SoC support dracut adds for its storage: clocks, PHYs, regulators, interconnects, PCIe hosts, UFS hosts, USB host controllers, Type-C); `resume` (hibernation is wanted, D165, and resuming happens in the initrd); the TPM half of systemd in the initrd (`tpm2-tss`, `systemd-pcrextend`: SRK setup, NvPCRs, the phase measurements) and with it libcurl (tpm2-tools and FAPI link it) and libcryptsetup (dracut's `tpm2-tss` module installs it); and, on aarch64, the ADSP driver of Qualcomm sc8280xp and X1 laptops with the DSP firmware (55 MB), which dracut's `qcom-adsp` and `devicetree-firmware` modules put in because restarting the ADSP resets the USB-C ports, and a USB drive found before that restart is lost.

**The guard.** `os/tools/initramfs-check` reads a UKI or an initramfs, prints the size of each part (sections, archives, contents by kind) and fails if a module named in `os/files/bootc/initramfs-required-<arch>` (40 on x86_64, 58 on aarch64: every disk or controller module of the initramfs before the cut, and the root's file systems) is missing, or if a module in it lacks one of its dependencies (dracut skips a dependency silently when its name matches `omit_drivers`). A listed name that the kernel has built in (its `modules.builtin`, as a hardware variant's kernel may) is reported as built in and is not missing. It runs in `seal-image` on the UKI being sealed, and in the lint job of both architectures on each image's initramfs, whose file list is kept in the lint report (`initramfs-files-<image>-<arch>.txt`). Drivers built into the kernel are not modules and are not listed: AHCI, sd_mod, virtio-blk and virtio-scsi, xHCI, USB storage, storvsc, Xen's blkfront on both architectures, and most SoC storage on aarch64.

**Sizes, before and after.** Before: x86_64 the lab image of `main` (6d2e68d, 12.11), aarch64 the product image of `main` (eedc414, base run [50299335904](https://github.com/rougeos/rouge/actions/runs/50299335904)). After: base run [50311364902](https://github.com/rougeos/rouge/actions/runs/50311364902) (325c557): the TEST image's UKI from integrity's sealing, the initramfs of each image from the lint job.

| | Before | After |
| --- | --- | --- |
| x86_64 UKI | 65.8 MB (kernel 21.4, initrd 44.2) | 45.4 MB (kernel 21.4, initrd 23.8) |
| x86_64 initramfs: microcode | 0.3 MB | 0.3 MB |
| x86_64 initramfs: firmware stored uncompressed | 8.9 MB (544 entries: ISH, Wi-Fi, PCMCIA) | 0.0 MB (PCMCIA card descriptions, 11 files) |
| x86_64 initramfs: zstd archive | 35.1 MB holding 123.2 MB | 23.5 MB holding 72.0 MB |
| aarch64 initramfs | 101.5 MB | 87.1 MB |
| aarch64: firmware stored uncompressed | 63.6 MB | 60.8 MB (Qualcomm DSPs, kept) |
| aarch64: zstd archive | 38.0 MB holding 143.7 MB | 26.3 MB holding 93.1 MB |

The x86_64 contents, uncompressed, by kind: the hardware database 13.9 MB to 0; kernel modules 39.5 MB in 288 files to 144 files (XFS 8.9, CIFS 3.0, F2FS 2.1, NTFS 0.7, the HID drivers 3.4, RAID and dm targets 1.2 MB left); libraries 46.7 to 38.5 MB (GLib, gio, libfido2, p11-kit, libcbor, libtasn1, libffi, libdevmapper-event, libaio and the cryptsetup token plugins for FIDO2 and PKCS#11 left); programs 17.9 to 13.2 MB (lvm, mdadm, mdmon, dmsetup, cryptsetup's tools, loadkeys and setfont left); about 670 keymap, font and console-map files left. The rouge-nvidia and product initramfs are the same size as the TEST one.

**Start-up, before and after** (S1, four boots of the same disk in the VM; seconds; before from base run 50299335904's integrity report, after from 50311364902's):

| | Kernel | initrd | Userspace | `initrd-switch-root` | `systemd-tpm2-setup-early` |
| --- | --- | --- | --- | --- | --- |
| Before | 1.03, 1.03, 1.05, 1.02 | 2.70, 2.71, 2.69, 2.75 | 5.67, 3.53, 3.50, 3.50 | 2.63, 1.70, 1.68, 1.70 | 0.47, 0.29, 0.31, 0.33 |
| After | 1.07, 1.04, 1.03, 1.08 | 2.62, 2.53, 2.54, 2.54 | 3.87, 3.27, 3.28, 3.37 | 1.72, 1.62, 1.62, 1.62 | 0.50, 0.45, 0.44, 0.44 |

The initrd is about 0.15 s shorter and the switch about 0.07 s, on single runs on shared runners (12.6). The kernel's own time did not change measurably, although it unpacks half as much.

**On the lab desktop** (the coordinator, 2026-12-18, the lab image of e8ca6a3 against `main`'s of eedc414; one boot each). The machine started from its NVMe disk at the first try. The UKI on the ESP is 45.4 MB against 65.8 MB. Start-up did not change beyond one boot's spread: loader 524 ms against 635 ms, kernel 856 against 859 ms, initrd 1.068 against 1.067 s, userspace 2.12 against 2.16 s, 14.07 against 14.21 s in all (firmware 9.5 s). In the initrd the PCR extensions and `systemd-tpm2-setup-early` ran as before, no unit failed, and the account service's space level is `ok`. So on this machine the gain is the size of a kernel update, not time.

**What is given up.** A root on LVM, software RAID (md or firmware RAID) or LUKS; a prompt of any kind in the initramfs (a passphrase, a keyboard map: `i18n` would have to come back, and a keyboard on I2C or an Intel or AMD sensor hub would need its drivers back); a network boot (NFS, iSCSI, NBD, NVMe over TCP); file systems shared by a VM's host as the root; a root on any file system but btrfs. Crash records written by `ramoops` (a pstore backend on aarch64 boards described by a device tree) before the switch from the initrd are no longer kept: the module was only there because dracut put in every module under `fs/`; after the switch the main system loads it as before. x86_64 records through `efi-pstore`, built into the kernel, are unaffected.

**Not verified.** No aarch64 image boots in CI (only its lint job ran), so the aarch64 initramfs is checked by the guard and by a trial run of dracut in the product image, not by a boot. The lab desktop booted it from its internal NVMe disk; a start from a USB disk was not tried there (the USB storage and host controller drivers are built into the kernel, as are AHCI, SCSI disks and virtio-blk; NVMe, VMD and MMC are modules in the guard's list). The size of a kernel update over the network, rather than the UKI, was not measured.

### 12.13 Nothing waits for the graphics card (2026-12-24, task T1495)

**What was seen.** On a computer with an Nvidia card, everything stood still for a stretch in the middle of every start: the service manager, the bus, the login service, the network, the machine's area.

**How it was found.** The TEST image can record its own start: the word `trace` in the file that chooses the graphics driver (`os/files/test-graphics/rouge-test-gpu-driver`) records for ten seconds which program waits where in the kernel. Then each cause was taken away alone, and together, and the start recorded again.

**Three causes, one behind the other.** Taking away only the first or the second changes nothing, because the next one then holds the start for as long.

1. **The console.** While the driver starts its card it holds the kernel's console lock, and whoever opens `/dev/console` or a text terminal waits for it.
   - The service manager opens the console for each status line it prints ("Started …"). While it waits it starts nothing and answers nobody.
   - The setting that turns those lines off was not enough: Plymouth, the boot splash program, asks the service manager to turn them on as it starts. We show no splash.
   - The journal waited for the lines that five of our own units sent to the console, and the login service for the spare text terminals it opens as it starts.
2. **A module.** The kernel ends the loading of a module only when every driver's work in the background has ended, the graphics driver's too. The machine's area needs `dm_crypt`, and was the only one that loaded a module in that stretch.
3. **The text prompts.** Before it starts a unit that has a terminal, the service manager looks up which console is active, and that takes the same lock.

**What was changed.**

| Change | Where |
| --- | --- |
| Plymouth is not in the image | `os/elements/rouge/system.bst` |
| Status lines on the console only when something fails or takes long | `50-rouge-quiet-console.conf` |
| None of our units writes to the console; the journal has it all. `service-check` refuses one that does | the units, `os/tools/service-check` |
| No spare text logins on the terminals 2 to 6 | `50-rouge-no-spare-text-logins.conf` |
| `dm_crypt` loads without waiting for other drivers | `50-rouge-dm-crypt.conf` |
| A text prompt comes after the account service | `50-rouge-prompt-after-accounts.conf` |

The four files are in `os/files/presets/`, installed by `os/elements/rouge/presets.bst`. Test S1 checks all of it in every full run.

**The result.** On the test PC, with the image as built, the stretch is gone: a start after the update and three more after it agree within 0.03 s, and the sign-in is there sooner by the whole of the stretch. Before that, the settings were tried one after the other, laid over a test image, and each start recorded. The kernel's switch for every module (`module.async_probe`) gave the same, so only the one module is named.

**What is given up.** On a healthy start the screen and the serial line no longer list every unit; a start that fails still does. Ctrl+Alt+F3 no longer brings up a login prompt, and the first terminal's comes a moment later.

**For a new unit.** One with a terminal (`TTYPath=`, a prompt, the session) makes the service manager wait for the console lock as it starts. It is ordered after what a start is for, or does without the terminal.

**What still waits.** The network's service and two others wait for a lock that the Wi-Fi driver holds while it loads its firmware. That holds up neither a sign-in nor the desktop, and is not worked on now.

### 12.14 Every enabled unit has a user (2026-12-25, task T247)

Section 12.6 left about thirty units on without a known user. Each was looked at again: what of ours uses it, and what would miss it. Checked in base run [51753638440](https://github.com/rougeos/rouge/actions/runs/51753638440).

**Off now**, as nothing of ours uses them:

- `systemd-mountfsd.socket` and `systemd-nsresourced.socket`, which hand out mounts and user ID ranges to programs without root. Our containers use their own range.
- The two `systemd-storage` sockets and the two `systemd-report` sockets.
- `systemd-imdsd.socket`, the metadata service of cloud machines, with the generator that would start it. It comes back with desktops in a cloud (D40).
- `netavark-dhcp-proxy.socket`: root's containers only, which we do not offer (D400).
- `systemd-tpm2-clear` and `systemd-factory-reset.socket`. They must fit the machine area's design (D110) first.
- `apparmor.service` (not active in our kernel) and PipeWire's `filter-chain` for each person.
- Two ways of answering for names on the local network in `systemd-resolved`: LLMNR and mDNS. Avahi is the one that answers for `.local` names. Its sample announcements of SSH and file transfer are gone too.

**Still on, each waiting for a product decision** ([Q157](open-questions.md)): printing, network discovery (avahi), smart cards, Bluetooth file transfer, the refresh of firmware news, the login prompt on the console.

**On for now:** `dracut-shutdown`, `systemd-pcrextend.socket`, and the audit log (`auditd`, `audit-rules`, the journal's audit socket). Turning the audit log off moves the kernel's audit lines elsewhere, so it is a change of its own.

**What keeps it so.** The image's lint fails on an enabled unit that is not on our list, in all three images. In the started test image, S1 also fails when anything listens on the network that its list does not name.

## Sources downloaded

For section 12.11, under the gitignored `build/src/`: systemd at v261.5 (`systemd-261.5/`, shallow, about 140 MB) and util-linux at v2.42.4 (`util-linux-2.42.4/`, sparse); and under `build/t096/`, CI reports and the lab image's UKI and initramfs (about 250 MB). Under the gitignored `build/perf-study/`, read as data, nothing executed: `cachyos/` (shallow copies of CachyOS's repositories, about 11 MB), `levels/` (pixman, Mesa, glibc and fearless_simd source files, about 2 MB), `sched/` (kernel source files and talk slides, about 87 MB).
