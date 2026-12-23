---
id: T597
title: Rebase rougeos/linux-apple onto Aurora Beta head (batched with T470 and T595)
status: queued
owner: mac-coordinator
area: mac
created: 2026-12-23
updated: 2026-12-23T03:34Z
---

## Goal

Rebase rougeos/linux-apple from dist-7.4.0-aurora3 onto the Aurora Beta kernel head (+375 upstream commits) in a single batched kernel revision alongside T470 and T595.

Pulls in the scaled hardware cursor fix (#7561), SEP serialization and digest retries (#7547), opt-in built-in Display P3 (#7611), M1 PMP sleep fallback (#7674), hibernate restore (#7708), brcmfmac AWDL/D3/flowring/SSID fixes (#7644, #7483, #7622, #7624), USB-C PD retries (#7527, #7450), DART scanout fix (#7626), GPU render performance (#7594), M5 SPI fix (#7692), and evaluates user4k (#7725) / FEAT_LRCPC config options.

Batched with T470 (drop CAP_SYS_ADMIN from rouge-apple-biometrics) and T595 (read-only numeric UID speaker-lock gate covering both v1 and v2 interfaces) so one cold variant CI kernel build pays for all three.

## Done when

- [ ] rougeos/linux-apple rebased onto Aurora Beta head with T470 and T595 commits on top, tagged and checked for the public-repo hardware-notes rule before push
- [ ] os/elements/variants/apple/kernel.bst updated to the new pinned commit and passes local kernel-check and variant=apple CI build
- [ ] Bare-metal M1 boot verified: SEP derive/clear, scaled cursor at 1.75, sleep/wake, Wi-Fi/BT, Touch ID without CAP_SYS_ADMIN, and speaker-lock UID gate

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
