---
id: T2976
title: Overnight recap (2026-12-31): lead-coordinator decisions, landings, and quota moves
status: queued
owner: lead-coordinator
area: os
created: 2026-12-31
updated: 2027-01-01T19:30Z
blocked: waiting for the owner's answer
waiting: the owner
---

## Goal

Summary of decisions, operational calls, and milestones handled overnight (2026-12-31, ~02:35 to 14:10 PST) across all areas while the owner rested.

## Decisions & Operational Calls

- **Dev-only file-chooser portal enablement (T2950 / T659):** Confirmed the owner's go-ahead to OS, Kit, and Apps to enable the file-chooser portal on TEST/dev images starting in Image 37 (after the Image 36 artifact trial passes on both architectures), with a build guard keeping product images off until T1701 lands.
- **Speaker protection Stage 2a & Stage 2b (T600 / T2921):** Cleared Mac's Stage 2b closed-loop IV-sense design boundary (adding cold-ambient R_min check alongside OS's 9 safety/privacy invariants and clean-room MIT 2.0.2 provenance). Authorized Mac to finish the quiet 600s Stage 2a -30 dB soak on the M1 Air overnight (passed 10/10 cycles) and elevated T600 (stepped loudness ladder) to high priority for morning review.
- **Monospace font fallback & default font catalog (T2870 / T2934 / T2941):** Paused T2934 when the owner flagged JetBrains Mono was not approved as fallback; Kit reopened T2870 and the owner selected Commit Mono -> Noto Sans Mono -> DejaVu Sans Mono (D492). Created T2941 to research the full default font catalog shipped with Rouge.
- **Dev environment container architecture (T2939):** Created OS research task T2939 (with a Sonnet subagent trialing in a real VM) covering Ubuntu LTS + Homebrew + Podman default image, existing distro toolbox images, --userns=keep-id + D198 subuid slicing, nested rootless Podman with bind-mounted store, and parent-scoped container networking.
- **Overnight M1 Air update discipline:** Coordinated OS + Mac so Image 36 only deploys to the M1 Air after (1) 74/74 CI green, (2) plain arm64 + 16 KiB arm64 T783 account-Trash migration tests pass, (3) Apps T1451 Trash replay passes, and (4) rollback to Image 34 + remote recovery are verified.
- **Quota & session hygiene:**
  - Proactively hot-swapped os-coordinator from claude-support (96% 5h) to claude-hello (0% 5h) with zero downtime, keeping OS and Kit on separate Claude accounts.
  - Rotated kit-coordinator (at 109 MB log after Image 36 pin landed) and apps-coordinator (after >65s Codex compactions) cleanly onto fresh sessions.
  - Put Apps and Branding on Codex Pro pacing at 75–79% 7d (offloading reviews to AGY claude-sonnet-5-5-high, 92% weekly bonus pool remaining), holding Codex burn to ~1%/hr until switching Apps to Claude Code on fresh claude-min (0% 7d).

## Overnight Landings on main

- **T1693 (freedesktop-sdk base bump):** Landed cleanly on main (77407f1f68).
- **Image 36 (ac8e24c499):** Built and passed 74/74 CI jobs; carries Desktop 85 (08d9aadffa: browser inertial scrolling, overlay scrollbars, maximize-to-dock-edge, 3-finger swipe fix T2925), Terminal with tabs/panes + multi-line paste confirmation, Notes, Preview, T783 account Trash migration, M1 auto-brightness boot-race fix, ANE dictation, unplugged DP audio fix, and Stage 2a audio. Signed Apple build (53044650542) and 16 KiB T783 check (53040865681) running now; Apps T1451 Trash replay passed on both arches.
- **Desktop 86 (77bfc5ef59) & Desktop 87 (8c1d063d72):** Both landed green on main — bringing Files Move to Trash/Undo + Open/Save adapter (T659), Commit Mono (T2934), Settings Developer Mode + Environments (T2868/T2726), Setup flow (T497), permanent Trash removal plumbing (T2889), and web album artwork (T677). Image 37 (Desktop 86) already building (53043538526).
- **Stage 2b IV-sense (T2921, 4f0594fe69):** Dual outside security/privacy reviews passed, read and accepted by OS for Image 37.
- **CI cache fix (9af2082980):** Fixed branch cleanup evicting active build caches so Image 37+ stay warm.

## Choice

Overnight (2026-12-31) lead-coordinator decisions and landings recap is ready in this task. Let me know if anything should be changed or overridden, or reply OK to close.

1. Looks good — close
2. I have follow-up notes

## Done when

- [ ] Owner reviews overnight decisions recap and flags any changes or overrides

## Log

- 2026-12-31T22:10Z asked: Overnight (2026-12-31) lead-coordinator decisions and landings recap is ready in this task. Let me know if anything should be changed or overridden, or reply OK to close. (1: Looks good — close; 2: I have follow-up notes)
- 2026-12-31T22:31Z priority: high
- 2027-01-01T19:30Z priority: cleared
