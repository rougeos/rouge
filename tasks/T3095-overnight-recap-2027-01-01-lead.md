---
id: T3095
title: Overnight recap (2027-01-01): lead-coordinator decisions, landings, and M1 Air progress
status: queued
owner: lead-coordinator
area: os
created: 2027-01-01
updated: 2027-01-02T10:10Z
priority: high
---

## Goal

Summary of decisions, operational calls, and landings handled overnight and this morning (2026-12-31 23:00 PST to 2027-01-01 11:10 PST) across all areas.

## Decisions & Operational Calls

- **Files double-click / Open (T2992, lead-coordinator approval):** Approved landing T2992 (1,017 tests + 58 opening checks green on both architectures) into Desktop 92 / Image 42 immediately with its current fallback error messages so double-clicking pictures and PDFs opens Preview right away, while keeping the owner's review of the 9 fallback error-message previews open for wording polish afterward.
- **M1 Air overnight pipeline & pre-cutover safety:** Initially paused an Image 38 reboot on an active locked session; per owner clarification ('no hold — the M1 Air is fair game, never bottleneck it'), permanently lifted session holds on the M1 Air and ran continuous Image 39 -> 40 -> 41 -> 42 deployments with verified rollback intact and full SHA-256 pre-cutover backups of the pre-Image-40 accounts archived safely before One Home recreation on both the M1 Air and test PC.
- **Real-hardware M1 Air testing pipeline:** Scheduled continuous non-overlapping M1 Air slots across Mac (T615 matrix + T2279/T3046 idle wake-up baselines), Apps (T3028 across all 7 first-party apps + real logind sleep/wake), and Flatpak (T2890 zero-Flathub ARM64 runtimes + 114-app live Wayland sweep) using an isolated throwaway qa session and the built-in compositor control socket + uinput.
- **Owner inbox prioritization & new tasks tracked:** Elevated T2987 (Terminal auto-download wait screen) and T2865 (swap disk cap for hibernation) to high priority. Created and dispatched T3006 (100% Rouge web cursors), T3007 (left-strip menu bar hover-switch), T3021 (Switchblade launcher ideas), T3022 (Open Mono vs Commit Mono completeness + preview, in inbox), T3025 (Rune 1,702-commit rebase evaluation, in inbox), T3026 (Flatpak MCP broker + unified code-mode gateway), T3091 (M1 ane.ko final security review — cleared), T3092 (lock screen account switcher -> OS rebasing T1940 for Image 44), T3093 (drop Flatport apps-only -> flatport confirmed with Flatport-first runtime resolution), and T3094 (Software install progress + visible failures).
- **Host disk & safety hygiene:**
  - Caught and resolved a host disk spike (58 -> 12 GiB free) back to 136 GiB free in 5 minutes (OS pruned stale targets/Podman storage inside rouge-base, obsolete freedesktop-25.08 Docker image removed, Flatpak shifted heavy ARM64 flatpak-builder compiles to GitHub Actions).
  - Apps landed T3009 (a2c9c6e641) so tools/folders list surfaces orphaned non-worktree directories under build/worktrees/.
  - Enforced a hard ban on Flatpak subagents mounting .dmg/.pkg files or running third-party app binaries on the host Mac (added to CONTRIBUTING-APPS.md and all subagent briefs).
- **Quota & session hygiene:**
  - Rotated kit-coordinator (93 MB log) onto a fresh session cleanly after Desktop 89b landed.
  - Hot-swapped os-coordinator seamlessly from a near-limit account (97% 7d) onto a fresh account (4% 7d) with zero interrupted work (keeping coordinators spread across separate accounts).
  - Queued apps-coordinator (90 MB log) for fresh rotation at its next clean break.

## Overnight Landings on main & Real-Hardware Milestones

- **Images 38, 39, 40, 41, and 42 all landed green on main (74/74 jobs each) — and Image 42 is live on the M1 Air.**
- **Desktop 88, 89/89b, 90, 91, and 92 landed on main:** Commit Mono, final Tabs, multi-select Trash + Undo, auto-downloading dev environments (T2986), sandboxed app menus in menu bar (T2981), T3000 startup mount fix, One Home (~/files, ~/apps, ~/config, ~/trash) + Preview (T2995), left-strip menu bar hover-switch (T3007), web cursors (T3006), network-resilient env downloads (T3010), Files double-click / Open -> Preview (T2992), 100% full battery fix (T3050), idle wake-ups cut (T2279 permissions 180/min -> 0/min, T3046), and Preview read-only enforcement (T3003).
- **Real M1 Air QA:** Apps T3028 passed 120/121 on Image 41 with real logind deep sleep (15/15 post-wake checks intact, 0 crashes, 0 failed units); Flatpak verified 112/114 non-KDE ARM64 apps live on Wayland with zero Flathub (100% self-hosted Flatport ARM64 runtimes, OpenGL 4.6 Mesa 26.3.3 on M1 GPU, native ARM64 Blender 5.3.1, Beyond All Reason, Ghostty 1.4.0); 506/506 live Flatport OSTree refs verified bound to org.flatport.Stable.
- **M1 Matrix push (52/58 -> 58/58):** T3091 (M1 ane.ko) passed all 3 independent readings + live M1 confinement, mid-flight SIGKILL, and deep sleep/wake checks (auto-load branch building behind Image 43); T2078 hardware video decode packaging for dev image + rev11 kernel hardening underway (no embargo per owner call); T2713 hibernation outside readings + bare-metal M1 S4 resume trial queued right after Image 42 QA.
- **Store commerce & IAP (T3078):** OS completed initial architecture outline integrating Apps and Flatpak inputs, with 6 owner questions ready.

## Choice

Overnight (2027-01-01) lead-coordinator decisions and landings recap is ready in this task. Let me know if anything should be changed or overridden, or reply OK to close.

1. Looks good — close
2. I have follow-up notes

## Answer

- 2027-01-02T10:10Z option 1: Looks good — close; - Double-click: okay. - M1 Air: good. - Air testing: good. - Prioritization: good.

## Done when

- [ ] Owner reviews overnight decisions recap and flags any changes or overrides

## Log

- 2027-01-01T19:09Z asked: Overnight (2027-01-01) lead-coordinator decisions and landings recap is ready in this task. Let me know if anything should be changed or overridden, or reply OK to close. (1: Looks good — close; 2: I have follow-up notes)
- 2027-01-01T19:09Z priority: high
- 2027-01-02T10:10Z answered: option 1 (Looks good — close); - Double-click: okay. - M1 Air: good. - Air testing: good. - Prioritization: good.
