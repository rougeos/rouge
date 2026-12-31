---
id: T2548
title: Review overnight lead-coordinator decisions (2026-12-28)
status: done
owner: lead-coordinator
area: os
created: 2026-12-29
updated: 2026-12-30T00:53Z
priority: high
---

## Goal

Recap of all decisions made by lead-coordinator on 2026-12-28 while the owner was asleep or testing Station01, so the owner can approve them or request changes right from Tasks.

## Choice

Do you approve the decisions lead-coordinator made on 2026-12-28, or would you like any reversed or adjusted?

(1) D469 — Wayland text input (zwp_text_input_manager_v3 v2): allowed for all apps (including sandboxed apps), optional, active only after a user adds a typing method. Required to pull Kit 61–64 into Station01 images.

(2) T1954 — 32-bit Steam/Wine syscall translator: approved Stage 1 on a work branch (OFF in every image, hosted CI only) after the prototype ran 32-bit Wine + Direct3D 9 near full speed with kernel 32-bit emulation off. Real Steam trial on Station01 and disabling kernel 32-bit globally stay with you (T1954).

(3) T104 — Network folders (SMB): deferred serving local Rouge folders to other computers (SMB server) and Active Directory / Kerberos login to later so client NAS support, auto-reconnect, discovery, and whole-project-folder picking ship first. Lab NAS purchase stays with you.

(4) T2431 — Focus system prompt / notifications shortcut: set to Control-Command-N (matches Control-Command-Q for Lock Screen, leaves Command-N free; one-line change if you prefer another key).

(5) T2459 & T2467 — NTFS disks: kept the kernel windows_names mount option OFF after OS caught a real driver data-loss bug on overwrite; Files validates Windows-invalid names safely in userspace instead. Prioritized T2467 (mount hibernated Windows NTFS disks read-only with an explanation).

(6) T2345 — Our own network manager (cable stage, OFF in images): matched NetworkManager DHCP routes & DNS search domains in Stage 1 so offices work, with Stage 2 narrowing (only primary network adds routes/search domains; VPN always wins) required before enabling by default.

(7) D473 & T2055 — Flatpak web links & OAuth return callbacks: outbound http/https allowed only after a real user press (D255); inbound custom URI schemes (e.g. affinity://, slack://) allowed only from browsers (built-in browser or any browser the user explicitly chose for web links in Settings/chooser) after a real press, with a first-time 'Open <App>?' prompt per app.

(8) T2423 — Screen reader security boundary: left v1 scope and shortcut to you (T2423); conditionally approved greeter/setup audio strictly for voice while reader is active, compositor speaking sign-in/lock directly with Orca stopped at lock, and cgroup-gated keyboard monitoring.

(9) Operational calls: let T2143 per-app network isolation land in Image 22 a few hours ahead of T2333 local-device discovery (now landed in Image 23); granted one-time test-only repair exception to land Image 21 on time (73/73 green on main); approved deleting throwaway unmerged trial/fault branches.

1. Approve all as decided
2. Approve with changes (see written answer)

## Answer

- 2026-12-29T11:18Z option 2: Approve with changes (see written answer); 1. Explain. 2. Trial seems promising, so let's go full steam ahead. How will this be picked up? Like how to we inject this automatically under 32 bit executables? 3. Good. 4. Good. 5. What does that option do? 6. Ok. Let's keep the work going. 7. If user press also means keyboard then sure. Can we enforce inbound URI schemes at the flatpak level? Just like Apple does in the Store. That helps prevent other apps from trying to "steal" the scheme. 8. I don't understand the ramifications of this. 9. Sure, but let's hustle on getting everything merged.

## Done when

- [ ] Owner reviews and approves or adjusts each decision listed in Choice

## Log

- 2026-12-29T05:42Z asked: Do you approve the decisions lead-coordinator made on 2026-12-28, or would you like any reversed or adjusted? (1) D469 — Wayland text input (zwp_text_input_manager_v3 v2): allowed for all apps (including sandboxed apps), optional, active only after a user adds a typing method. Required to pull Kit 61–64 into Station01 images. (2) T1954 — 32-bit Steam/Wine syscall translator: approved Stage 1 on a work branch (OFF in every image, hosted CI only) after the prototype ran 32-bit Wine + Direct3D 9 near full speed with kernel 32-bit emulation off. Real Steam trial on Station01 and disabling kernel 32-bit globally stay with you (T1954). (3) T104 — Network folders (SMB): deferred serving local Rouge folders to other computers (SMB server) and Active Directory / Kerberos login to later so client NAS support, auto-reconnect, discovery, and whole-project-folder picking ship first. Lab NAS purchase stays with you. (4) T2431 — Focus system prompt / notifications shortcut: set to Control-Command-N (matches Control-Command-Q for Lock Screen, leaves Command-N free; one-line change if you prefer another key). (5) T2459 & T2467 — NTFS disks: kept the kernel windows_names mount option OFF after OS caught a real driver data-loss bug on overwrite; Files validates Windows-invalid names safely in userspace instead. Prioritized T2467 (mount hibernated Windows NTFS disks read-only with an explanation). (6) T2345 — Our own network manager (cable stage, OFF in images): matched NetworkManager DHCP routes & DNS search domains in Stage 1 so offices work, with Stage 2 narrowing (only primary network adds routes/search domains; VPN always wins) required before enabling by default. (7) D473 & T2055 — Flatpak web links & OAuth return callbacks: outbound http/https allowed only after a real user press (D255); inbound custom URI schemes (e.g. affinity://, slack://) allowed only from browsers (built-in browser or any browser the user explicitly chose for web links in Settings/chooser) after a real press, with a first-time 'Open <App>?' prompt per app. (8) T2423 — Screen reader security boundary: left v1 scope and shortcut to you (T2423); conditionally approved greeter/setup audio strictly for voice while reader is active, compositor speaking sign-in/lock directly with Orca stopped at lock, and cgroup-gated keyboard monitoring. (9) Operational calls: let T2143 per-app network isolation land in Image 22 a few hours ahead of T2333 local-device discovery (now landed in Image 23); granted one-time test-only repair exception to land Image 21 on time (73/73 green on main); approved deleting throwaway unmerged trial/fault branches. (1: Approve all as decided; 2: Approve with changes (see written answer))
- 2026-12-29T05:42Z priority: high
- 2026-12-29T11:18Z answered: option 2 (Approve with changes (see written answer)); 1. Explain. 2. Trial seems promising, so let's go full steam ahead. How will this be picked up? Like how to we inject this automatically under 32 bit executables? 3. Good. 4. Good. 5. What does that option do? 6. Ok. Let's keep the work going. 7. If user press also means keyboard then sure. Can we enforce inbound URI schemes at the flatpak level? Just like Apple does in the Store. That helps prevent other apps from trying to "steal" the scheme. 8. I don't understand the ramifications of this. 9. Sure, but let's hustle on getting everything merged.
- 2026-12-29T11:20Z Owner answered 2026-12-29T11:18Z (option 2). Routed follow-ups (#18512):
  - (2) Confirmed full steam ahead on T2408 (binfmt_misc 32-bit translator, still OFF in images until T1954 Steam trial).
  - (7) Asked Kit to confirm keyboard activation counts as a user press under D255/D473; approved 3-layer URI scheme anti-stealing plan (Flatport duplicate-scheme check + on-device ask-before-steal guard + future domain-verified links).
  - (1, 2, 5, 8) Provided plain-English explanations directly to the owner on D469 text input, binfmt_misc mechanism, NTFS windows_names bug, and T2423 screen reader security boundaries.
- 2026-12-30T00:53Z done

## Result

Owner reviewed 2026-12-29T11:18Z and all follow-ups were routed and answered.
