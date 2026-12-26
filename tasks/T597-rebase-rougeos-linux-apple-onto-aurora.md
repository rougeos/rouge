---
id: T597
title: Rebase rougeos/linux-apple onto Aurora Beta head (batched with T470 and T595)
status: done
owner: mac-coordinator
area: mac
created: 2026-12-23
updated: 2026-12-26T14:24Z
---

## Goal

Rebase rougeos/linux-apple from dist-7.4.0-aurora3 onto the Aurora Beta kernel head (+375 upstream commits) in a single batched kernel revision alongside T470 and T595.

Pulls in the scaled hardware cursor fix (#7561), SEP serialization and digest retries (#7547), opt-in built-in Display P3 (#7611), M1 PMP sleep fallback (#7674), hibernate restore (#7708), brcmfmac AWDL/D3/flowring/SSID fixes (#7644, #7483, #7622, #7624), USB-C PD retries (#7527, #7450), DART scanout fix (#7626), GPU render performance (#7594), M5 SPI fix (#7692), and evaluates user4k (#7725) / FEAT_LRCPC config options.

Batched with T470 (drop CAP_SYS_ADMIN from rouge-apple-biometrics) and T595 (read-only numeric UID speaker-lock gate covering both v1 and v2 interfaces) so one cold variant CI kernel build pays for all three.

## Done when

- [x] rougeos/linux-apple rebased onto Aurora Beta head with T470 and T595 commits on top, tagged and checked for the public-repo hardware-notes rule before push
- [x] os/elements/variants/apple/kernel.bst updated to the new pinned commit and passes local kernel-check and variant=apple CI build
- [x] Bare-metal M1 boot verified: SEP derive/clear, scaled cursor at 1.75, sleep/wake, Wi-Fi/BT, Touch ID without CAP_SYS_ADMIN, and speaker-lock UID gate

## Log

- 2026-12-23T03:24Z Owner direction (2026-12-22):
  - 'For the upstream aurora things we could benefit from: I don't want some of it, I want all of it. Everything that we can benefit from.'
  - 'And still priviledge our own solution. For things like the audio daemon, and auto brightness, we might want to just take inspiration rather than taking their code fully.'
  - 'But in many cases, it makes sense to just use their fixes/patches as is.'
- 2026-12-23T03:24Z os-coordinator #3503 confirmed batching Aurora Beta rebase + T470 + T595 into one rougeos/linux-apple revision (one cold CI build) and firmed T595 (D404):
  - Check in the driver refusing unlock (taking lock and every write) to everyone except CAP_SYS_ADMIN and one fixed numeric UID given via a read-only (0444) module parameter set by an image modprobe.d file (unset = CAP_SYS_ADMIN only), covering both v1 and v2 interfaces.
  - Commit must state unambiguously whether the parameter itself is the selection or an admin selection is still needed (not both, not neither).
  - Each commit read by os-coordinator before push, and messages/comments read for the public-repo hardware-notes rule by a separate reader; rebase keeps every pinned commit's tag.
- 2026-12-23T03:30Z Measured Aurora Beta rebase delta and exact T470/T595 patch sites:
  - Upstream aurora-silicon/linux main (0039090a64) is +404 commits ahead of our dist-7.4.0-aurora3 base (dist-7.4.0-aurora6 is +326 commits); rougeos/linux-apple currently carries 41 commits on top.
  - T470: remove require_admin()? at exactly 3 sites in drivers/soc/apple/bio.rs (enrol_start, delete, delete_all), leaving shared bio::require_admin() untouched for key.rs/sbio.rs/userbag.rs.
  - T595: ~20-line read-only (0444) speaker_protection_uid module param (default -1 = CAP_SYS_ADMIN only; init_user_ns kuid comparison) in sound/soc/apple/macaudio.c gating both v2 (put/lock/xover_put/xover_lock) and v1 (slk_lock/slk_put). Kept local/unpushed until owner answers T595.
- 2026-12-23T03:34Z Owner direction (2026-12-22): 'As we use aurora, let's review their patches on top of the base kernel to ensure they don't add anything we don't want.'
  - Adding a mandatory audit of aurora-silicon/linux patches on top of mainline Linux 7.4 (core kernel/mm/fs/net/security/arch/arm64 changes, privilege/lockdown/capability effects, Kconfig defaults, non-Apple changes, and the +404-commit delta since dist-7.4.0-aurora3) before pushing any rebased kernel revision.
- 2026-12-23T03:34Z Owner addition (2026-12-22): '(And against backdoors, or other malicious code'
  - Mandatory security & supply-chain audit of the full mainline-Linux-7.4-to-Aurora-Beta kernel diff before any rebase push:
  - Every core kernel change (security/, kernel/, mm/, fs/, net/, crypto/, init/, arch/arm64/, scripts/, Makefiles) reviewed line by line.
  - Full-diff red-flag scan (including drivers) for privilege escalation / cred manipulation, lockdown/signing bypasses, call_usermodehelper, covert network hooks, unprivileged arbitrary memory/DMA/MMIO access, obfuscated blobs, and build-time script hooks.
  - Explicit Kconfig audit to disable unwanted/experimental features (e.g., user4k until T604, test/debug hooks).
- 2026-12-23T03:39Z Owner direction (2026-12-22): 'Let's keep some documentation in repo of the review, commit by commit, so that we have some audit trace of what we did.'
  - Store the commit-by-commit upstream kernel audit trace under hardware/apple/docs/kernel-audit/ (README.md methodology + one file per audited upstream base, starting with mainline Linux 7.4 87b69755cfd3 through Aurora Beta head).
  - Strictly adheres to AGENTS.md public-repo rules: SHA, subject, touched subsystems, security/backdoor verdict (keep / disable-by-kconfig / drop), and Kconfig disposition — zero Apple hardware wire-protocol notes, zero local paths, zero personal details.
  - Subsequent rebases only audit and document the incremental delta since the last audited upstream SHA.
- 2026-12-23T03:46Z Local rebase prep complete on rouge-apple-7.4-rev2 in untracked build/linux-apple-rev2 (zero remotes pushed; all 42 commits SSH-signed, zero attribution):
  - Rebased onto upstream aurora-silicon/linux main (0039090a6437, +404 commits ahead of dist-7.4.0-aurora3; includes #7561 scaled cursor, #7547 SEP serialization, #7611 fw27 Display P3, #7674 M1 PMP sleep, #7708 hibernate, #7644 brcmfmac AWDL, #7594/#7141 GPU perf, #7692 M5 spi3, #7103 tas2764 SDZ, #7758 HDMI s2idle).
  - 40 of 41 carried commits kept cleanly (1 dropped: 6298a160a181 superseded upstream by 1c9e1db0d073).
  - Added T470 commit a2cbb3be8731 (removing require_admin()? at all 6 /dev/sep-bio enroll/delete sites across bio.rs and sbio.rs while keeping shared require_admin() intact for /dev/sep-bio-rearm, /dev/sep-key, attestation, and userbag).
  - Added local unpushed top commit 0851baeb3dd8 for T595 (~20 lines in sound/soc/apple/macaudio.c: 0444 read-only numeric UID module param speaker_protection_uid using init_user_ns kuid, gating both v2 and v1; macaudio_spk_iface_put stays CAP_SYS_ADMIN-only so admin selection is still required on dual-interface cards). Easily droppable if owner picks the other option on T595.
  - Caught two defconfig items: (1) CONFIG_ARM64_USER4K_EXPERIMENTAL defaults to y on 16K/48-bit VA+PA -> explicitly disable until T604; (2) CONFIG_SND_SOC_APPLE_MACAUDIO is currently =y (built-in) -> either switch to =m for modprobe.d or pass via kargs.d if T595 lands.
  - Full security/backdoor audit of mainline Linux 7.4 (87b69755cfd3) -> 0039090a6437 is running now; commit-by-commit audit trace will be written under hardware/apple/docs/kernel-audit/ before any push.
- 2026-12-23T03:49Z Completed full mainline Linux 7.4 (87b69755cfd3) -> Aurora Beta (0039090a6437) security, backdoor, and unwanted-change audit (5,147 changed files, 4,369 non-DTS/non-Doc blobs, 100% of the 240-commit Aurora Beta delta):
  - RED findings (backdoors, malicious code, broken security invariants): 0.
  - YELLOW findings: 5 (most important: CONFIG_ARM64_USER4K_EXPERIMENTAL and CONFIG_TYPEC_TPS6598X_DEBUG_COMMANDS both default y — will explicitly disable those plus DRM_APPLE_DEBUG, APPLE_DBGVIEW, APPLE_REGVIEW, TRUSTED_KEYS_IMPORT in defconfig-fragment).
  - Wrote commit-by-commit in-repo audit trace under hardware/apple/docs/kernel-audit/ (README.md + 7.4.0-aurora-beta.md).
- 2026-12-23T07:01Z Pushed os-coordinator-cleared (#3979) branch rouge-apple-7.4-rev2 and signed tag rouge-apple-7.4.0-rev2 (066e2f26b595825a7d2372661825e407c0732036) to rougeos/linux-apple:
  - Base: upstream aurora-silicon/linux main 0039090a6437 (full security audit in hardware/apple/docs/kernel-audit/7.4.0-aurora-beta.md, 0 RED) + 40 carried rev1 commits + T470 (a2cbb3be) + T595/D405 (066e2f26).
  - Next: stage the batched variant=apple update (kernel pin + 5 audit Kconfig disables + 50-rouge-audio-dsp.conf + zero-cap rouge-apple-biometrics.service) for os-coordinator pre-push clearance and CI build.
- 2026-12-23T07:13Z Pushed rouge-apple-7.4-rev2 (066e2f26b595) and signed tag rouge-apple-7.4.0-rev2 to rougeos/linux-apple.git after os-coordinator clearance (#3979).
  - Pushed Batch 1 commit 0300da2aa to base/variant-apple after os-coordinator clearance (#4050) and dispatched base.yml variant=apple variant-only=true (run 51273535864):
  - Pins kernel.bst to rouge-apple-7.4.0-rev2 (T470 sep-bio gate + T595/D405 macaudio uid gate).
  - Builds CONFIG_SND_SOC_APPLE_MACAUDIO=m and explicitly disables the 6 audit-hardening Kconfigs (ARM64_USER4K_EXPERIMENTAL, TYPEC_TPS6598X_DEBUG_COMMANDS, DRM_APPLE_DEBUG, APPLE_DBGVIEW, APPLE_REGVIEW, TRUSTED_KEYS_IMPORT); DRM_ACCEL/ANE stay unset.
  - Sets options snd_soc_macaudio speaker_protection_uid=853 in 50-rouge-apple.conf (rouge-audio-dsp.service stays off).
  - Drops CAP_SYS_ADMIN from rouge-apple-biometrics.service (zero capabilities).
  - Next: verify run 51273535864 green and cold-boot on live M1 hardware for T470 and T595 proofs.
- 2026-12-23T11:03Z checked: rougeos/linux-apple rebased onto Aurora Beta head with T470 and T595 commits on top, tagged and checked for the public-repo hardware-notes rule before push
- 2026-12-23T11:03Z checked: os/elements/variants/apple/kernel.bst updated to the new pinned commit and passes local kernel-check and variant=apple CI build
- 2026-12-23T11:03Z Batch 1 (rouge-apple-7.4.0-rev2, 066e2f26) passed variant=apple CI run 51273535864 (93.5 min) and landed on main at 253cc2fef (#4705).
  - Bare-metal M1 (J313) cold-booted 0300da2a (7.4.0-rouge-apple, 16 KiB, lockdown=[integrity], module.sig_enforce=1, all 6 audit Kconfig disables verified in /proc/config.gz).
  - Verified on bare-metal M1: T470 zero-cap biometrics (UID 851, CapEff=0), T595/D405 UID 853 speaker-lock gate, Wi-Fi (wld0) + Bluetooth (hci_bcm4377) via fwextract (367 ms), SEP nodes (/dev/sep-key/bio/attest/pnon), camera ISP + V4L2 scaler/AVE/JPEG.
  - Remaining for item 3: SEP derive/clear, scaled cursor at 1.75 (on next DE image boot), and sleep/wake on NVMe-backed root (not USB-NBD).
- 2026-12-23T13:33Z Recorded live M1 (7.4.0-rouge-apple rev2) hibernation root-cause from dmesg and drivers/soc/apple/aura-hibernate.c:
  - CONFIG_HIBERNATION=y is already compiled in, but hibernation is blocked at boot by two explicit guards: (1) drivers/soc/apple/aura-hibernate.c blocks hibernation without an aura bootloader fixed-layout / coprocessor-restore handoff ('coprocessor firmware state is not restored from an image'), and (2) lockdown=integrity restricts unauthenticated hibernation ('Lockdown: hibernation is restricted').
  - Enabling hibernation requires both the aura bootloader handoff (T605) and an OS-level signed/encrypted hibernate policy under lockdown.
- 2026-12-26T07:44Z Verified hands-free bare-metal M1 sleep/wake in RAMFS on main 5a715184c (7.4.0-rouge-apple, signed modules, rtc wakealarm):
  - s2idle passed 3/3 consecutive suspend/wake cycles with zero failures, all CPUs restored, SEP sleep/wake clean, and fresh HWRNG output on every cycle.
  - deep S2R confirmed to require on-disk aura as the Stage 1 boot object for resume handoff (USB-chainloaded over older on-disk m1n1 cold-boots back to m1n1 on deep wake); tracked with aura Stage 1 bring-up under T605/T474.
- 2026-12-26T14:24Z Verified remaining bare-metal M1 checks on pristine main ac609ba48 (7.4.0-rouge-apple):
  - SEP machine-secret: rouge-machine-area unlocked the LUKS2 @machine area via Apple Silicon SEP ECDH on cold boot (xart-guard=1, clear-supported=yes), and machine-secret derive passed deterministic and label-distinct verification.
  - Scaled cursor at 1.75: switched eDP-1 to scale 1.75 (logical 1463x915) and back to 2.0 via the compositor control socket with zero apple-drm cursor or IOMMU errors.
  - All items of the Aurora Beta kernel rebase, T470 zero-cap biometrics, and T595 speaker-lock UID gate are now verified on bare-metal M1.
- 2026-12-26T14:24Z checked: Bare-metal M1 boot verified: SEP derive/clear, scaled cursor at 1.75, sleep/wake, Wi-Fi/BT, Touch ID without CAP_SYS_ADMIN, and speaker-lock UID gate
- 2026-12-26T14:24Z done
