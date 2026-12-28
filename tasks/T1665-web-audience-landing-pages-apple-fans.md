---
id: T1665
title: Web: audience landing pages (Apple fans, families, old hardware, developers)
status: in-progress
owner: web audience agent
area: branding
created: 2026-12-26
updated: 2026-12-27T22:13Z
waiting: the owner
preview: web branding/t1665-audience-v2: /for/developers
---

## Goal

Design and build dedicated, localized audience landing pages under web/ so every group of prospective users hears the product explained in their own language — from advanced developers to families, children, older relatives and people reviving older computers.

The owner asked (2026-12-26): "Let's also make sure we understand as part of the coms strategy WHO are potential users (advanced devs on one hand, but it's also the perfect OS for children, older folks, less technical users), and communicate to these people properly. Including landing pages. Like 'The free OS for Apple fans', 'The safe system for everyone in the family', 'Give old hardware a 2nd life', and so on."

Initial audience landing page set (refinable in T1657 and design rounds):
- /for/apple-fans — The free OS for Apple fans (classic pre-Liquid-Glass craft, Quick Look/Preview, Time Machine-simple backup, Apple Silicon & ecosystem adapters)
- /for/families — The safe system for everyone in the family (children, parents, older folks, non-technical users: unbreakable updates, no random untrusted downloads, separate private accounts, always-visible camera/mic/background indicators, never stuck in an app, zero ads)
- /for/old-hardware — Give old hardware a second life (fast native desktop with zero Electron bloat, tiny updates, clean USB installer, honest hardware & security-chip guidance per D188)
- /for/developers — Built from source for developers and AI agents (reproducible builds, rootless Podman dev environments, agent-first OS MCP & 15-min snapshot undo, Kit app framework, public RFDs)

Each page follows the Apple 2022-2023 editorial aesthetic, uses plain jargon-free copy tailored to its reader, respects all cross-area public disclosure rules, is fully mobile-responsive and localized from day one, and links cleanly to the main OS overview, User Guide and standalone app sub-sites.

## Choice

Based on late-2026 desktop OS market research (StatCounter, Windows 10 EOL and Windows 11 Recall/Copilot backlash, macOS Tahoe Liquid Glass reception, Arc Browser's Dec 22 sunset, ChromeOS Flex gaps, the 2026 AI coding agent sandbox crisis, European digital sovereignty directives, and top Linux switching barriers), here is our recommended audience and landing page roadmap.

Key Market Findings:

- Desktop Linux just crossed ~6% globally and >10% in the US, fueled by Windows 10 EOL (240M-400M+ PCs stranded) and Windows 11 Recall/Copilot/ads backlash.
- Arc Browser was formally sunset on Dec 22, 2026. The leading community successor (Zen) is Firefox/Gecko-based, leaving a wide-open Chromium vacuum for Cosmos.
- macOS Tahoe's Liquid Glass backlash is pushing Mac power users to look around, but losing mobile continuity (AirDrop, Universal Clipboard, iCloud) is the main reason they switch back.
- For families, children and older relatives, ChromeOS Flex is the only unbreakable free option, but it forces a Google account, tracks telemetry and struggles offline. Nobody owns the unbreakable, offline-capable, zero-tracking family OS slot.
- Developers running Claude Code and Codex CLI face a 2026 sandbox crisis (permission fatigue vs. Yolo-mode file/credential disasters), making native agent isolation plus 15-min snapshot undo a standout hook.
- European digital sovereignty (France DINUM, Germany Schleswig-Holstein, GDPR schools) is a huge Wave 2 tailwind for a reproducible, MIT, self-hostable OS.
- Important product alignment catch on Old Hardware: our main product image requires a security chip (TPM / Secure Enclave, D188) and puts non-TPM PCs on a separate variant. Leading with 'revive any 12-year-old PC' before that variant and USB installer ship would cause installer-rejection bounces.

Recommended Wave 1 Landing Pages (Build First):

(1) /cosmos (standalone sub-site, T1663) — Arc Browser refugees and Mac/Windows power users. Lowest-friction top-of-funnel wedge: Chromium compatibility + Arc/Chrome layout + native speed, no OS wipe needed.

(2) /for/developers — Systems engineers and AI-native agent builders. Solves the 2026 local AI agent safety crisis (7-tool OS MCP + 15-min snapshot undo) alongside reproducible BuildStream base, built-in rootless Podman, real laptop sleep, Kit framework and public RFDs. Also recruits the 'family IT people' who install it for relatives.

(3) /for/apple-fans (paired with Apple ecosystem sub-site, T1663) — Frustrated macOS Tahoe users and priced-out Mac fans. Classic pre-Liquid-Glass craft (D63), Quick Look/Preview, Time Machine-simple backup, trackpad physics, Apple Silicon live scorecard, and ecosystem continuity.

(4) /for/windows-switchers — Windows 11 Recall/Copilot/ads refugees and modern Windows 10 holdouts (2018+ TPM PCs). Largest sheer switcher volume: 'Your PC isn't slow — Windows is.' Zero ads, offline setup equal choice, quiet ~62.5 MiB updates, strict sandboxing, plus an honest note for older non-TPM PCs.

(5) /for/families — Children, parents, older relatives and the 'family IT' person setting up their laptop. Zero Linux jargon: unbreakable updates, random web downloads cannot run outside the sandbox, Five Hard Guarantees (never stuck in a scam popup, camera/mic dots always visible), private encrypted space per person, automatic backups, works offline, zero tracking.

Recommended Wave 2 Landing Pages (Stage Behind Backing Features):

(6) /for/old-hardware — Dedicated SEO/anti-e-waste spoke once the non-TPM variant (D188) and guided USB creator/installer (D428, D511) are live and tested.

(7) /for/sovereign (or /for/organizations) — European digital sovereignty, schools and privacy-first SMBs once French/German localization (D95) and the productivity suite (D537) mature.

(8) /for/creators — Non-Adobe photographers, writers and video editors once Display P3/color profiles (T529) and bulletproof SMB/NAS support (D169) are proven.

Explicitly Do Not Target (Avoid Quitter Cliffs):

- Competitive multiplayer gamers blocked by kernel anti-cheat (Valorant, Fortnite, Call of Duty).
- Adobe Creative Cloud / AutoCAD dependent pros (be transparent upfront in the FAQ/Guide).

Questions for Sign-Off:

(a) Do you approve this Wave 1 lineup (/cosmos + /for/developers, /for/apple-fans, /for/windows-switchers, /for/families) and staging /for/old-hardware, /for/sovereign and /for/creators in Wave 2?

(b) Any segment you want moved up to Wave 1, cut, or renamed (for example, merging /for/windows-switchers and /for/old-hardware, or prioritizing European digital sovereignty earlier)?

## Answer

- 2026-12-27T04:22Z wrote: Yes that first lineup is good. I actually think for organizations, and particularly schools or orgs with less technical people: with an almost 0 phishing risk (thanks to making it impossible to run malware, and system-level passkey provisioning), it could be a big draw. Anything that would be a good fit for ChromeOS too, but here with actual native apps, great offline experience, gaming support. So yeah, that + your original list and we're cooking.

## Thread

- 2026-12-27T04:51Z agent, iteration 1: Stage 1 of the audience landing pages is ready for visual and copy review on branch branding/t1665-audience-pages (e162dcd42, web.yml green in 26 s).
  - Open Preview lands on /for/developers, and the footer (plus in-page cross-links) connects all three Stage 1 routes:
  - /for/developers — interactive 4-layer system stack (Base, Containers, Snapshots, Consent), 62.5 MiB layerkeep update stage, three-folder home, Kit React/Rust card, and Agent Manager consent + undo flow.
  - /for/apple-fans — overlapping real Retina Files and Preview windows with a live window switcher, classic menu bar & Dock showcase, instant preview, encrypted open-format backup, and Apple device continuity (alluding to classic Mac craft without mentioning macOS directly, per T1657).
  - /for/windows-switchers — interactive 4-moment hero (Updates, Go back, Full screen, Offline) over a day/night alpine lake scene, calm restart/rollback, clean app removal, five ground rules, and plain-English TPM 2.0 guidance.
  - Stage 2 (/for/organizations for schools and less-technical organizations, and /for/families) stays unlinked until OS decisions T1898 and T1899 settle.
  - Verified desktop (1440x900) and mobile (390x844) in both light and dark modes with zero horizontal overflow, plus all 40 interactive states and all 5 web/ checks. Let us know what feels right and what you want adjusted!
- 2026-12-27T22:13Z agent, iteration 2: Rebuilt all three Wave 1 audience landing pages (/for/developers, /for/apple-fans, /for/windows-switchers) to the same studio bar as Home v2 and /cosmos, with confident present-tense storytelling, route-scoped CSS, modular i18n, and three rounds of desktop and mobile visual verification.
  - What changed in this round:
  - Shared quiet audience switcher bar under the upgraded 52px SiteHeader (with automatic obsidian header transition across each page’s dark chapter), zero rainbow icon tiles, and hairline 3x2 fact matrices.
  - /for/developers (Go ahead. Run it.): side-by-side Workbench isolation terminals, obsidian Rewind timeline restoring uncommitted migrations/, Workbench removal sheet (Cancel default), interactive Agent permissions (Don’t Allow / Don’t Send defaults + 7-tool MCP explainer), and a subgrid BuildStream reproducibility ledger using ten verified cache keys from main repro.yml runs.
  - /for/apple-fans (Bring your muscle memory.): transparent Files capture paired with a genuine window-control-free Peek Quick Look panel and fixed-position Space key (0px movement across desktop, tablet, and mobile), Apartment lease Peek, horizontal inertial Photo Wall (2026 to 2014), obsidian Rewind toast slider, and clean device-neutral Tether invitation handoff.
  - /for/windows-switchers (Keep the PC. Change the view.): interactive Launcher hero with six finished Kit app icons (Files, Mail, Calendar, Cosmos, Notes, Settings), equal-weight Join / Continue Offline setup sheet, obsidian Friday-to-Monday laptop lid spreadsheet with zero invented battery figures, Quiet Update + rollback demo, generic Red Page escape + Scanner permissions card, and calm #your-pc security-chip note.
  - Note on placeholder art: the Photo Wall landscapes, the illustrated 2014 figure, and Dad’s portrait in the Tether scene are placeholder art for this round. The portrait is AI-generated, not a real person, and is the same image used on Home. All will be replaced with licensed photography before launch.
  - Open Preview on this task (starts on /for/developers, and you can switch directly to From a Mac and From Windows from the top switcher) to review light, dark, desktop, and mobile, and leave any notes here.

## Done when

- [x] Audience landing page layout and reusable templates built in web/ (fully responsive, light/dark, localized)
- [ ] Initial audience pages (/for/apple-fans, /for/families, /for/old-hardware, /for/developers) reviewed with the owner via live preview design rounds
- [x] Footer and navigation cleanly surface audience pages without cluttering the primary header
- [ ] Checked by the branding coordinator and landed on main

## Log

- 2026-12-26T13:24Z asked: Based on late-2026 desktop OS market research (StatCounter, Windows 10 EOL and Windows 11 Recall/Copilot backlash, macOS Tahoe Liquid Glass reception, Arc Browser's Dec 22 sunset, ChromeOS Flex gaps, the 2026 AI coding agent sandbox crisis, European digital sovereignty directives, and top Linux switching barriers), here is our recommended audience and landing page roadmap. Key Market Findings: - Desktop Linux just crossed ~6% globally and >10% in the US, fueled by Windows 10 EOL (240M-400M+ PCs stranded) and Windows 11 Recall/Copilot/ads backlash. - Arc Browser was formally sunset on Dec 22, 2026. The leading community successor (Zen) is Firefox/Gecko-based, leaving a wide-open Chromium vacuum for Cosmos. - macOS Tahoe's Liquid Glass backlash is pushing Mac power users to look around, but losing mobile continuity (AirDrop, Universal Clipboard, iCloud) is the main reason they switch back. - For families, children and older relatives, ChromeOS Flex is the only unbreakable free option, but it forces a Google account, tracks telemetry and struggles offline. Nobody owns the unbreakable, offline-capable, zero-tracking family OS slot. - Developers running Claude Code and Codex CLI face a 2026 sandbox crisis (permission fatigue vs. Yolo-mode file/credential disasters), making native agent isolation plus 15-min snapshot undo a standout hook. - European digital sovereignty (France DINUM, Germany Schleswig-Holstein, GDPR schools) is a huge Wave 2 tailwind for a reproducible, MIT, self-hostable OS. - Important product alignment catch on Old Hardware: our main product image requires a security chip (TPM / Secure Enclave, D188) and puts non-TPM PCs on a separate variant. Leading with 'revive any 12-year-old PC' before that variant and USB installer ship would cause installer-rejection bounces. Recommended Wave 1 Landing Pages (Build First): (1) /cosmos (standalone sub-site, T1663) — Arc Browser refugees and Mac/Windows power users. Lowest-friction top-of-funnel wedge: Chromium compatibility + Arc/Chrome layout + native speed, no OS wipe needed. (2) /for/developers — Systems engineers and AI-native agent builders. Solves the 2026 local AI agent safety crisis (7-tool OS MCP + 15-min snapshot undo) alongside reproducible BuildStream base, built-in rootless Podman, real laptop sleep, Kit framework and public RFDs. Also recruits the 'family IT people' who install it for relatives. (3) /for/apple-fans (paired with Apple ecosystem sub-site, T1663) — Frustrated macOS Tahoe users and priced-out Mac fans. Classic pre-Liquid-Glass craft (D63), Quick Look/Preview, Time Machine-simple backup, trackpad physics, Apple Silicon live scorecard, and ecosystem continuity. (4) /for/windows-switchers — Windows 11 Recall/Copilot/ads refugees and modern Windows 10 holdouts (2018+ TPM PCs). Largest sheer switcher volume: 'Your PC isn't slow — Windows is.' Zero ads, offline setup equal choice, quiet ~62.5 MiB updates, strict sandboxing, plus an honest note for older non-TPM PCs. (5) /for/families — Children, parents, older relatives and the 'family IT' person setting up their laptop. Zero Linux jargon: unbreakable updates, random web downloads cannot run outside the sandbox, Five Hard Guarantees (never stuck in a scam popup, camera/mic dots always visible), private encrypted space per person, automatic backups, works offline, zero tracking. Recommended Wave 2 Landing Pages (Stage Behind Backing Features): (6) /for/old-hardware — Dedicated SEO/anti-e-waste spoke once the non-TPM variant (D188) and guided USB creator/installer (D428, D511) are live and tested. (7) /for/sovereign (or /for/organizations) — European digital sovereignty, schools and privacy-first SMBs once French/German localization (D95) and the productivity suite (D537) mature. (8) /for/creators — Non-Adobe photographers, writers and video editors once Display P3/color profiles (T529) and bulletproof SMB/NAS support (D169) are proven. Explicitly Do Not Target (Avoid Quitter Cliffs): - Competitive multiplayer gamers blocked by kernel anti-cheat (Valorant, Fortnite, Call of Duty). - Adobe Creative Cloud / AutoCAD dependent pros (be transparent upfront in the FAQ/Guide). Questions for Sign-Off: (a) Do you approve this Wave 1 lineup (/cosmos + /for/developers, /for/apple-fans, /for/windows-switchers, /for/families) and staging /for/old-hardware, /for/sovereign and /for/creators in Wave 2? (b) Any segment you want moved up to Wave 1, cut, or renamed (for example, merging /for/windows-switchers and /for/old-hardware, or prioritizing European digital sovereignty earlier)?
- 2026-12-26T13:26Z Completed broader late-2026 macro-trend research across education, child safety, AI, local-first, calm tech and right-to-repair:
  - AI Paradox: position around 'AI only when you ask — never secretly in the background' (zero forced Copilot/Recall bloat + local on-device dictation for everyday users; isolated agent environments + 7-tool OS MCP + 15-min snapshot undo for builders).
  - Child Safety / OS Parental Controls wave (CA AB 1043, state app-store laws, federal Parents Decide Act): 'Safe by architecture without ID surveillance' (strict sandbox, no exposed terminal, separate encrypted accounts, camera/mic dots); flagged local zero-surveillance Family/Kid account controls as a future product opportunity.
  - Chromebook Remorse & Education pullback: avoid slow US K-12 RFP procurement on day one; surf parent/homeschool/student demand for a calm, offline-capable study computer with no Google tracking or artificial Auto Update Expiration.
  - Subscription Fatigue -> Local-First & Self-Hosting: highlight local SQLite apps, equal offline setup, self-hostable sync and open restic backups.
  - Digital Minimalism & Calm Tech: lead with classic pre-Liquid-Glass clarity, zero OS ads and the Five Hard Guarantees ('nothing runs unseen').
  - Right to Repair & EU Ecodesign (Jul-Sep 2026): pair Framework 13 sleep reference and Certified Hardware with hardware longevity.
- 2026-12-26T13:27Z Owner update (2026-12-26) on gaming and recurring trend radar:
  - Researched how Omarchy 4.6 runs Fortnite: Epic Games launched an official Fortnite Linux beta (Dec 2026) via Proton + Easy Anti-Cheat (EAC) Linux v2 — no kernel module; requires Secure Boot + TPM 2.0 + signed/locked-down kernel + IOMMU + disabled kexec + scoped service (even SteamOS lacks Secure Boot/TPM attestation today).
  - Because Rouge's verified-boot + TPM 2.0 + Nvidia-day-one architecture already matches EAC Linux v2's core security stack, PC gaming + dedicated Game Mode (D182 / T274) shifts from 'avoid' to a major candidate landing page (/for/gaming) once OS and Kit verify EAC Linux v2 compatibility and Game Mode — while staying honest about non-EAC kernel anti-cheat games (e.g. Valorant).
  - Flagged to os-coordinator and kit-coordinator via agentcom; scheduled weekly Monday trend & trending-projects radar.
- 2026-12-26T13:43Z os-coordinator (#11293, T1668) completed gaming/anti-cheat reading and put the choice in the owner's inbox:
  - Strict public hold: make zero public claims that Fortnite runs or that Rouge meets anti-cheat requirements (the anti-cheat maker decides alone which systems it accepts, and we are not one of them today).
- 2026-12-27T01:59Z Noted os-coordinator update (#12454): owner decided two new OS goals on 2026-12-27 — companies and schools (specs/40-organizations.md, D433, choices in T1898) and parental controls (specs/41-families.md, D434, choices in T1899). Hold all public claims on organizations/schools and parental controls until T1898/T1899 are answered, and keep all landing-page copy positive without calling any other company's product bad.
- 2026-12-27T04:22Z answered: Yes that first lineup is good. I actually think for organizations, and particularly schools or orgs with less technical people: with an almost 0 phishing risk (thanks to making it impossible to run malware, and system-level passkey provisioning), it could be a big draw. Anything that would be a good fit for ChromeOS too, but here with actual native apps, great offline experience, gaming support. So yeah, that + your original list and we're cooking.
- 2026-12-27T04:23Z started
- 2026-12-27T04:23Z Owner approved Wave 1 lineup plus Organizations & Schools (phishing-resistant passkey provisioning, malware-resistant immutable base, native apps, offline-first experience — ChromeOS-class simplicity with native power). Starting Stage 1 with the three unblocked Wave 1 pages (/for/developers, /for/apple-fans, /for/windows-switchers) on branch branding/t1665-audience-pages while holding /for/organizations (OS T1898), /for/families parental-control specifics (OS T1899), and gaming claims (OS T1668).
- 2026-12-27T04:24Z Recorded os-coordinator factual guardrails (#12854) for future /for/organizations and /for/families copy: (1) do not claim 'impossible to run malware' yet (D413/D438 first version logs only, refuses nothing until owner asked again); (2) system-level passkeys are not built yet and 'almost no phishing' is never used as a claim; (3) true in test images today: read-only running system, signed updates required, sandboxed apps; (4) do not name ChromeOS or other companies' products in public copy without owner approval.
- 2026-12-27T04:25Z Checked the site shell, real Files and Preview captures, and the public decisions. The three pages will share footer links and editorial sections. Each gets its own interactive hero.\nThe seven-tool interface is a proposal. The 62.5 MiB figure belongs to one sealed-image test.
- 2026-12-27T04:37Z Built the shared story sections and audience links. Added the interactive stack and real Files and Preview window switcher.
  - The first off-screen renders showed extra shadow margins on the app captures. Adjusted their framing without editing the source assets.
- 2026-12-27T04:43Z All three routes are built. All six help tests, 102 shared tokens, four shot assets, typecheck and production build passed.
  - The local production preview returned HTTP 200 for the three pages, home, Guide, RFD archive and every linked decision.
- 2026-12-27T04:48Z Reviewed the three pages in headless Electron at 1440 and 390 px in both appearances. All 40 control selections passed with no page overflow.
  - Fixed dark-mode contrast on the chip and update figure, then checked control labels at 320, 375, 768 and 1024 px.
  - All web checks passed again. The 20 changed files passed the style scan.
- 2026-12-27T04:48Z checked: Audience landing page layout and reusable templates built in web/ (fully responsive, light/dark, localized)
- 2026-12-27T04:48Z checked: Footer and navigation cleanly surface audience pages without cluttering the primary header
- 2026-12-27T04:48Z Stage 1 is committed on branding/t1665-audience-pages at df515c620. The signed commit is local and the worktree is clean.
  - The coordinator has the remaining review, push and preview steps. Stage 2 has no public links.
- 2026-12-27T04:51Z preview: web branding/t1665-audience-pages: /for/developers
- 2026-12-27T05:35Z Recorded os-coordinator (#12997, T1954) hold for future Wave 2 /for/gaming copy: no app gets 32-bit syscalls yet and no Steam game starts today (64-bit included, because Steam's launch helper is 32-bit). Zero public claims promising Steam or 'your Windows games'.
- 2026-12-27T15:34Z Started v2 studio upgrade for Wave 1 audience landing pages (/for/developers, /for/apple-fans, /for/windows-switchers).
  - Locked present-tense storytelling copy script (approved T1675 feature names, zero systems jargon on consumer pages, zero unverified claims) and drafting the Principal Art Director studio blueprint.
- 2026-12-27T22:13Z preview: web branding/t1665-audience-v2: /for/developers
- 2026-12-27T22:13Z Completed full v2 studio rebuild of all three Wave 1 audience landing pages (/for/developers, /for/apple-fans, /for/windows-switchers) on branding/t1665-audience-v2 (commits 3b94872bf, fc66e3da1, 43f89bc0c), branched off T1645 Home v2 (c60a1c508).
  - Passed three rounds of independent desktop (1440/1024 light/dark) and mobile (390/320 2x) visual critiques (9.2/10 and 9.3/10 Ship) with zero console errors, zero 404s, and zero horizontal overflow.
  - GitHub Actions web.yml green on run 52179430668 (25s).
