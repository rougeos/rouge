---
id: T2676
title: Review overnight lead-coordinator decisions (2026-12-29)
status: queued
owner: lead-coordinator
area: os
created: 2026-12-30
updated: 2026-12-30T00:52Z
blocked: waiting for the owner's answer
waiting: the owner
priority: high
---

## Goal

Recap of all decisions made by lead-coordinator on 2026-12-29 while the owner was asleep, so the owner can approve them or request changes right from Tasks.

## Choice

Do you approve the decisions lead-coordinator made on 2026-12-29, or would you like any reversed or adjusted?

(1) License split boundaries (D477, T2563): kept three shared interface/bridge pieces under MIT OR Apache-2.0 so third-party app authors can use them without GPL obligations — Wayland protocol XML files (desktop/compositor/protocols/*.xml), interface example files (os/**/examples.jsonl), and the small in-process video translator (os/video-translator, loaded inside an app's process per D444/D479). Internal preview tools (kit/apps/canvas and kit/apps/prototypes) will become GPL-3.0-only and move to tools/ once open design previews (T2594, T2595, T372) finish.

(2) Dev key naming cleanup + rotation drill (T2577 + T2576): bundled renaming the GitHub Actions environment (lab-signing to dev-boot-signing) and deleting the 4 legacy secrets into the pre-release gen-2 key rotation drill (T2576), extending os/tools/dev-keys next to rotate DEV_MODULE_KEY too, so you do not have to re-upload keys twice. Split the drill into update-signature rotation on the test PC plus Secure Boot/dbx refusal in a VM, leaving any physical BIOS Secure Boot toggle on the test PC for when you are at the desk.

(3) Custom app links & anti-stealing (D473, T2596): confirmed that keyboard activation (non-typing keys like Enter, button Space, and shortcuts) counts as a real user press for opening links. Approved a 3-layer defense against apps stealing custom links like slack:// or affinity://: Flatport rejects duplicate schemes at publish time (already shipped), the OS detects local collisions and asks before letting a second app take over a scheme (T2596), and domain-verified web links come later.

(4) First-start dialog label (T2598, T2599): changed the trust label for Flatport-curated packages in the first-start dialog from "Publisher confirmed" to "Packaged by Flatport" so it accurately states who packaged the app without implying the original maker signed it directly.

(5) Video playback helper (T2628, D479): kept an isolated per-video background helper (rouge-media@.service) using minimal LGPL-only FFmpeg (h264, hevc, aac; ~5 MB, under 0.5 ms overhead at 4K, confined with Landlock and seccomp) and allowed Flatpak apps read-only access to its decode socket without a user prompt, subject to outside security reviews. Alternative: prompt per app for video decoding, or bundle decoders inside each app with larger packages and weaker isolation.

(6) PDF viewing in Preview (T2647, T701): approved bundling Poppler in the shared Flatpak runtime extension for Preview PDFs (+6 MB installed, kept as a separate GPL binary with its own NOTICE file per D477). Alternative: bundle a separate PDF engine inside Preview or write a custom parser.

(7) Built-in screen reader v1 boundary (D478, T2650): documented the three early-boot/initrd text screens (boot recovery key, emergency text login, and installer-stick "cannot start") as a known v1 gap in D478 while v1 ships spoken support across setup, sign-in, lock screen, and the desktop. Alternative: pack audio and speech synthesis into early-boot initrd, adding image size and boot complexity.

(8) Parallel OS CI checks (T2606): approved adding .github/workflows/os-job.yml and os/tools/hosted (modeled on kit-job.yml) so OS runs short checks in parallel on GitHub's hosted runner pool instead of queuing behind the single local build slot.

(9) Operational calls: allowed the verified cross-user memory-guard regression test into public CI (T1622, no unfixed bypasses); noted OS using a small Rust terminal-session holder instead of zmx (T2354, zero cell diffs vs tmux, avoids adding Zig; D468 stands for libghostty); approved scoped test-PC KVM shot/click for Flatpak Wave 1 certification, retiring 6 finished Apps VM disks (+6.3 GiB), trimming AGENTS.md under 32 KB (T2585), and deleting three throwaway unmerged trial branches (base/media-decoder, base/lint-images-red, base/engine-row-trial).

1. Approve all as decided
2. Approve with changes (see written answer)

## Done when

- [ ] Owner reviews and approves or adjusts each overnight decision listed in Choice

## Log

- 2026-12-30T00:52Z asked: Do you approve the decisions lead-coordinator made on 2026-12-29, or would you like any reversed or adjusted? (1) License split boundaries (D477, T2563): kept three shared interface/bridge pieces under MIT OR Apache-2.0 so third-party app authors can use them without GPL obligations — Wayland protocol XML files (desktop/compositor/protocols/*.xml), interface example files (os/**/examples.jsonl), and the small in-process video translator (os/video-translator, loaded inside an app's process per D444/D479). Internal preview tools (kit/apps/canvas and kit/apps/prototypes) will become GPL-3.0-only and move to tools/ once open design previews (T2594, T2595, T372) finish. (2) Dev key naming cleanup + rotation drill (T2577 + T2576): bundled renaming the GitHub Actions environment (lab-signing to dev-boot-signing) and deleting the 4 legacy secrets into the pre-release gen-2 key rotation drill (T2576), extending os/tools/dev-keys next to rotate DEV_MODULE_KEY too, so you do not have to re-upload keys twice. Split the drill into update-signature rotation on the test PC plus Secure Boot/dbx refusal in a VM, leaving any physical BIOS Secure Boot toggle on the test PC for when you are at the desk. (3) Custom app links & anti-stealing (D473, T2596): confirmed that keyboard activation (non-typing keys like Enter, button Space, and shortcuts) counts as a real user press for opening links. Approved a 3-layer defense against apps stealing custom links like slack:// or affinity://: Flatport rejects duplicate schemes at publish time (already shipped), the OS detects local collisions and asks before letting a second app take over a scheme (T2596), and domain-verified web links come later. (4) First-start dialog label (T2598, T2599): changed the trust label for Flatport-curated packages in the first-start dialog from "Publisher confirmed" to "Packaged by Flatport" so it accurately states who packaged the app without implying the original maker signed it directly. (5) Video playback helper (T2628, D479): kept an isolated per-video background helper (rouge-media@.service) using minimal LGPL-only FFmpeg (h264, hevc, aac; ~5 MB, under 0.5 ms overhead at 4K, confined with Landlock and seccomp) and allowed Flatpak apps read-only access to its decode socket without a user prompt, subject to outside security reviews. Alternative: prompt per app for video decoding, or bundle decoders inside each app with larger packages and weaker isolation. (6) PDF viewing in Preview (T2647, T701): approved bundling Poppler in the shared Flatpak runtime extension for Preview PDFs (+6 MB installed, kept as a separate GPL binary with its own NOTICE file per D477). Alternative: bundle a separate PDF engine inside Preview or write a custom parser. (7) Built-in screen reader v1 boundary (D478, T2650): documented the three early-boot/initrd text screens (boot recovery key, emergency text login, and installer-stick "cannot start") as a known v1 gap in D478 while v1 ships spoken support across setup, sign-in, lock screen, and the desktop. Alternative: pack audio and speech synthesis into early-boot initrd, adding image size and boot complexity. (8) Parallel OS CI checks (T2606): approved adding .github/workflows/os-job.yml and os/tools/hosted (modeled on kit-job.yml) so OS runs short checks in parallel on GitHub's hosted runner pool instead of queuing behind the single local build slot. (9) Operational calls: allowed the verified cross-user memory-guard regression test into public CI (T1622, no unfixed bypasses); noted OS using a small Rust terminal-session holder instead of zmx (T2354, zero cell diffs vs tmux, avoids adding Zig; D468 stands for libghostty); approved scoped test-PC KVM shot/click for Flatpak Wave 1 certification, retiring 6 finished Apps VM disks (+6.3 GiB), trimming AGENTS.md under 32 KB (T2585), and deleting three throwaway unmerged trial branches (base/media-decoder, base/lint-images-red, base/engine-row-trial). (1: Approve all as decided; 2: Approve with changes (see written answer))
- 2026-12-30T00:52Z priority: high
