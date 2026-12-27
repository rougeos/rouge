---
id: T1657
title: Web: agree on core selling points and showcase pillars
status: done
owner: branding-coordinator
area: branding
created: 2026-12-26
updated: 2026-12-27T04:29Z
parent: T1645
---

## Goal

Align with the owner on the core product aspects, selling points and maturity framing to showcase on the public marketing website (home page, bento feature grid, and User Guide).

The owner asked (2026-12-26): "Let's also agree on all the aspects of rouge that we should showcase. The main selling points if you will. Do some research and get feedback from me in a task."

Grounded in the repository specs, decisions and current implementation status, while respecting all cross-area public disclosure rules (no unpublished hardware power/timing numbers, no unfixed security findings, no Apple wire-protocol notes, and clear separation between built work and planned roadmap).

## Choice

Here is the researched proposal for the main selling points to showcase on the public website, drawn from the specs and decisions across OS, Kit, Apps and Mac.

Every pillar notes what is built on main today vs. in active work or planned, and stays inside our cross-area public disclosure rules.

Proposed 8 Showcase Pillars:

(1) A Calm, Predictable Desktop Built for Craft (Hero / Visual Anchor)
- Classic macOS-inspired ergonomics before recent visual gimmicks (D63): global menu bar, dock, unified launcher and app grid (D99), subtle wallpaper-tinted translucent chrome (D226, D238), vector cursors (D83), crisp fractional display scaling (D205, D208) and compositor-owned touchpad physics (D200, D222).
- Consistency over tricks: no window opens blank (D230), zero blank rows when flinging 10,000-row lists (D70, D81), apps reopen with your windows and unfinished work intact after a restart (D242, D501), and windows remember layouts per monitor with quick floating/tiling switching (D172).
- Localized from day one across text, plurals, regional formats and RTL layouts (D95, D154, D217).
- Status: Compositor, framework, Files, Preview and core desktop pieces active on main; full shell and tiling in work.

(2) Five Hard Guarantees to the User ("Predictability First")
- You can never get stuck in an app (D84): one reserved compositor action always returns you to the desktop, even if a fullscreen app freezes or grabs input.
- Nothing runs in the background unseen (D85, D173): system-drawn indicators for background apps, and start-at-login requires explicit consent defaulting to No.
- The desktop always takes priority (D86): no single app can crash, stall or take over the desktop; stuck windows show their last frame under a loader while staying movable and closable (D72, D93).
- Camera, microphone, screen recording and location never run unseen (D87, D173): system-drawn indicators even over fullscreen apps.
- "In use" messages always name the responsible app (D88): never a cryptic dead-end error.
- Status: Decided OS principles (D84-D88, D173); frames and activation tokens on main, full enforcement rolling out.

(3) Agent-First Computing With OS-Level Safety
- One OS interface for agents to pilot apps (spec 38, D4): first-party apps declare typed actions right beside keyboard shortcuts, while third-party apps work through accessibility trees — exposed through one compact 7-tool OS MCP service with per-app consent, visible in-use marks, a one-click stop, and extra confirmation before irreversible or external actions.
- Continuous snapshots and 1-click undo (D37, D38, D115): agents work on live files while btrfs snapshots capture history every 15 minutes, so you can diff and undo any task without losing your own edits.
- Isolated agent environments and invisible desktops (D5, D6, D89, D512): built for Claude Code, Codex and Antigravity, with a first-class Agent Manager and a future focused agent mode (SkyDive).
- Status: Rootless containers on main; unified app-agent protocol prototyped (spec 38); continuous snapshots and Agent Manager in design/planned.

(4) Three Folders, Clean Reset, Effortless Backup
- Your whole account is three folders (D25, D32): user/ (your files), apps/ (one clean folder per app, zero scattered dotfiles) and config/ (settings). Removing an app asks cleanly whether to keep or delete its data (D520).
- Time Machine-simple encrypted backups (D100, D116, D126): built on local snapshots in one open, encrypted, deduplicating format (restic) for USB drives and S3-compatible storage — restore a single file, one app's data, or your whole account on a new computer.
- Honest, instant Files and Preview (D90, D91, D168, D508): nothing hidden, instant folder opening, built-in Quick Look and Preview, plus rock-solid SMB/NAS support (D169).
- Status: Three-folder encrypted account model, Files and Preview on main; snapshots and backup designed and queued.

(5) Built From Source, Verified End-to-End, Unbreakable Updates
- Immutable, bit-for-bit reproducible base (D18, D102, D109): built from source with BuildStream on freedesktop-sdk, no package manager drift, Secure Boot verification, and automated reproducibility checks.
- Per-user encrypted folders and crash-proof accounts (D28, D120, D134): TPM / Secure-Enclave-bound user encryption backed by our own account service stress-tested against sudden power cuts.
- Tiny, power-cut-safe updates with instant rollback (D141, D185): layerkeep cuts typical OS updates to ~62.5 MiB instead of multi-gigabyte images; updates and rollbacks survive mid-write power cuts and automatically skip a rolled-back version.
- True sandboxing by default (D21, D184, D190, D413): Flatpak plus the full Flathub catalog, strict "block everything" permission ceiling, per-app X11 isolation (D196), sandboxed VPNs (D412), no unsandboxed random downloads, and plain-language permission reasons (D204).
- Status: Built and verified on main today across x86_64 and aarch64.

(6) Sleep, Power and Hardware That Respect Your Battery
- Laptop sleep is non-negotiable (D119, D135, D136): close the lid, lose minimal battery overnight, wake immediately with everything working — backed by a public "Certified for Rouge" hardware program with testable sleep criteria (spec 27).
- Performance without compromise (D132, D140, D182, D424): CachyOS-inspired tuning, desktop-first scheduler priority, full-resolution early boot picture, first-class Nvidia support (D13, D142), plus planned per-model speaker DSP tuning (D192) and wide-gamut Display P3 / color profiles.
- Multi-architecture from day one (D1, D187, D195): x86_64 PCs and laptops (including Nvidia), non-Mac ARM64 laptops, and a dedicated Apple Silicon variant tracked transparently on a live hardware scorecard (M1 bring-up active; M5 queued).
- Status: Nvidia image, power modes and M1 hardware scorecard active on main; laptop sleep certification, speaker DSP and P3 color in work/planned.

(7) Cohesive First-Party Apps, Open Adapters and Native App Framework
- One unified suite (D92, D500, D537): starting with Files, Preview, Settings, Store, Notes, Task Manager (working title) and Onboarding — expanding to a Chromium-based Arc-style browser (D69), Mail and Calendar, Messages, Photos, Passwords, video player and a planned productivity suite (documents, spreadsheets, presentations).
- Add accounts once, never locked in (D149, D150, D500): modular adapters for providers like Apple/iCloud, Google and IMAP/JMAP; optional hosted cloud sync paired with a self-hosted server option.
- Built for developers (D58, D400, D409, D420, D502): rootless Podman dev environments built in (keeping the host clean), plus our own cross-platform App Framework (React/TSX + Tiwi styling + live SQLite queries compiling to a native Rust renderer, with a path to pure Rust).
- Status: App framework, live SQLite, rootless Podman, Files and Preview on main; Store/Settings/Notes/Onboarding in active build; browser, comms and productivity suite planned.

(8) Built in the Open (Public Engineering Decisions)
- Public RFD archive (/rfds): 150+ public decision records (decisions/) explaining real tradeoffs, benchmarks and rejected alternatives.
- MIT open-source OS and framework (D122, D139), sustained cleanly by optional cloud services with zero lock-in.
- Status: Live in git today; /rfds web portal queued next (T1646).

Four Questions for Your Feedback:

(a) Hero priority: Which 2-3 pillars should lead above the fold? Recommended default: (1) Craft + (2) Five Guarantees, (3) Agent-First + Snapshot Safety, and (5) Verified From-Source Foundation — with the remaining pillars as scannable WWDC-style bento sections below.

(b) Apple ecosystem interoperability visibility: Should cross-device / Apple ecosystem adapters (Apple ID / iCloud accounts, nearby sharing, clipboard sharing) be a dedicated headline pillar on the early site, or folded quietly under Pillar (7) Accounts and Adapters until closer to launch? Recommended default: fold under Pillar (7) for now and promote to a flagship section when the standalone compatibility work is ready.

(c) Roadmap visibility: Should the early site showcase the full vision (with calm, honest Built Today / In Work / Planned cues), or only what runs on main today? Recommended default: show the full vision with clear, honest status cues — Apple WWDC preview energy up top, backed by real screenshots and public RFDs underneath.

(d) Cuts, additions, or emphasis changes: Anything you want elevated (such as local dictation D146, window tiling and zero-flash multi-monitor polish D171/D172, zero-30%-cut app payments D153, or our developer App Framework) — or anything you want downplayed or removed?

## Answer

- 2026-12-27T04:27Z wrote: - Let's maybe not mention macOS directly. Rather allude to it. - Let's keep things as non technical as possible. Focus on the value prop to the target user, not the technical means. - That's a good first state. And your recommendations are good. Within sections, let's make sure we do actual storytelling and focus on value prop, not feature lists.

## Done when

- [x] Owner approves or edits the proposed showcase pillars, hero hierarchy and roadmap framing
- [x] Agreed showcase pillars recorded in specs/39-website.md as the source of truth for T1645 (home page) and T1649 (User Guide)

## Log

- 2026-12-26T13:11Z asked: Here is the researched proposal for the main selling points to showcase on the public website, drawn from the specs and decisions across OS, Kit, Apps and Mac. Every pillar notes what is built on main today vs. in active work or planned, and stays inside our cross-area public disclosure rules. Proposed 8 Showcase Pillars: (1) A Calm, Predictable Desktop Built for Craft (Hero / Visual Anchor) - Classic macOS-inspired ergonomics before recent visual gimmicks (D63): global menu bar, dock, unified launcher and app grid (D99), subtle wallpaper-tinted translucent chrome (D226, D238), vector cursors (D83), crisp fractional display scaling (D205, D208) and compositor-owned touchpad physics (D200, D222). - Consistency over tricks: no window opens blank (D230), zero blank rows when flinging 10,000-row lists (D70, D81), apps reopen with your windows and unfinished work intact after a restart (D242, D501), and windows remember layouts per monitor with quick floating/tiling switching (D172). - Localized from day one across text, plurals, regional formats and RTL layouts (D95, D154, D217). - Status: Compositor, framework, Files, Preview and core desktop pieces active on main; full shell and tiling in work. (2) Five Hard Guarantees to the User ("Predictability First") - You can never get stuck in an app (D84): one reserved compositor action always returns you to the desktop, even if a fullscreen app freezes or grabs input. - Nothing runs in the background unseen (D85, D173): system-drawn indicators for background apps, and start-at-login requires explicit consent defaulting to No. - The desktop always takes priority (D86): no single app can crash, stall or take over the desktop; stuck windows show their last frame under a loader while staying movable and closable (D72, D93). - Camera, microphone, screen recording and location never run unseen (D87, D173): system-drawn indicators even over fullscreen apps. - "In use" messages always name the responsible app (D88): never a cryptic dead-end error. - Status: Decided OS principles (D84-D88, D173); frames and activation tokens on main, full enforcement rolling out. (3) Agent-First Computing With OS-Level Safety - One OS interface for agents to pilot apps (spec 38, D4): first-party apps declare typed actions right beside keyboard shortcuts, while third-party apps work through accessibility trees — exposed through one compact 7-tool OS MCP service with per-app consent, visible in-use marks, a one-click stop, and extra confirmation before irreversible or external actions. - Continuous snapshots and 1-click undo (D37, D38, D115): agents work on live files while btrfs snapshots capture history every 15 minutes, so you can diff and undo any task without losing your own edits. - Isolated agent environments and invisible desktops (D5, D6, D89, D512): built for Claude Code, Codex and Antigravity, with a first-class Agent Manager and a future focused agent mode (SkyDive). - Status: Rootless containers on main; unified app-agent protocol prototyped (spec 38); continuous snapshots and Agent Manager in design/planned. (4) Three Folders, Clean Reset, Effortless Backup - Your whole account is three folders (D25, D32): user/ (your files), apps/ (one clean folder per app, zero scattered dotfiles) and config/ (settings). Removing an app asks cleanly whether to keep or delete its data (D520). - Time Machine-simple encrypted backups (D100, D116, D126): built on local snapshots in one open, encrypted, deduplicating format (restic) for USB drives and S3-compatible storage — restore a single file, one app's data, or your whole account on a new computer. - Honest, instant Files and Preview (D90, D91, D168, D508): nothing hidden, instant folder opening, built-in Quick Look and Preview, plus rock-solid SMB/NAS support (D169). - Status: Three-folder encrypted account model, Files and Preview on main; snapshots and backup designed and queued. (5) Built From Source, Verified End-to-End, Unbreakable Updates - Immutable, bit-for-bit reproducible base (D18, D102, D109): built from source with BuildStream on freedesktop-sdk, no package manager drift, Secure Boot verification, and automated reproducibility checks. - Per-user encrypted folders and crash-proof accounts (D28, D120, D134): TPM / Secure-Enclave-bound user encryption backed by our own account service stress-tested against sudden power cuts. - Tiny, power-cut-safe updates with instant rollback (D141, D185): layerkeep cuts typical OS updates to ~62.5 MiB instead of multi-gigabyte images; updates and rollbacks survive mid-write power cuts and automatically skip a rolled-back version. - True sandboxing by default (D21, D184, D190, D413): Flatpak plus the full Flathub catalog, strict "block everything" permission ceiling, per-app X11 isolation (D196), sandboxed VPNs (D412), no unsandboxed random downloads, and plain-language permission reasons (D204). - Status: Built and verified on main today across x86_64 and aarch64. (6) Sleep, Power and Hardware That Respect Your Battery - Laptop sleep is non-negotiable (D119, D135, D136): close the lid, lose minimal battery overnight, wake immediately with everything working — backed by a public "Certified for Rouge" hardware program with testable sleep criteria (spec 27). - Performance without compromise (D132, D140, D182, D424): CachyOS-inspired tuning, desktop-first scheduler priority, full-resolution early boot picture, first-class Nvidia support (D13, D142), plus planned per-model speaker DSP tuning (D192) and wide-gamut Display P3 / color profiles. - Multi-architecture from day one (D1, D187, D195): x86_64 PCs and laptops (including Nvidia), non-Mac ARM64 laptops, and a dedicated Apple Silicon variant tracked transparently on a live hardware scorecard (M1 bring-up active; M5 queued). - Status: Nvidia image, power modes and M1 hardware scorecard active on main; laptop sleep certification, speaker DSP and P3 color in work/planned. (7) Cohesive First-Party Apps, Open Adapters and Native App Framework - One unified suite (D92, D500, D537): starting with Files, Preview, Settings, Store, Notes, Task Manager (working title) and Onboarding — expanding to a Chromium-based Arc-style browser (D69), Mail and Calendar, Messages, Photos, Passwords, video player and a planned productivity suite (documents, spreadsheets, presentations). - Add accounts once, never locked in (D149, D150, D500): modular adapters for providers like Apple/iCloud, Google and IMAP/JMAP; optional hosted cloud sync paired with a self-hosted server option. - Built for developers (D58, D400, D409, D420, D502): rootless Podman dev environments built in (keeping the host clean), plus our own cross-platform App Framework (React/TSX + Tiwi styling + live SQLite queries compiling to a native Rust renderer, with a path to pure Rust). - Status: App framework, live SQLite, rootless Podman, Files and Preview on main; Store/Settings/Notes/Onboarding in active build; browser, comms and productivity suite planned. (8) Built in the Open (Public Engineering Decisions) - Public RFD archive (/rfds): 150+ public decision records (decisions/) explaining real tradeoffs, benchmarks and rejected alternatives. - MIT open-source OS and framework (D122, D139), sustained cleanly by optional cloud services with zero lock-in. - Status: Live in git today; /rfds web portal queued next (T1646). Four Questions for Your Feedback: (a) Hero priority: Which 2-3 pillars should lead above the fold? Recommended default: (1) Craft + (2) Five Guarantees, (3) Agent-First + Snapshot Safety, and (5) Verified From-Source Foundation — with the remaining pillars as scannable WWDC-style bento sections below. (b) Apple ecosystem interoperability visibility: Should cross-device / Apple ecosystem adapters (Apple ID / iCloud accounts, nearby sharing, clipboard sharing) be a dedicated headline pillar on the early site, or folded quietly under Pillar (7) Accounts and Adapters until closer to launch? Recommended default: fold under Pillar (7) for now and promote to a flagship section when the standalone compatibility work is ready. (c) Roadmap visibility: Should the early site showcase the full vision (with calm, honest Built Today / In Work / Planned cues), or only what runs on main today? Recommended default: show the full vision with clear, honest status cues — Apple WWDC preview energy up top, backed by real screenshots and public RFDs underneath. (d) Cuts, additions, or emphasis changes: Anything you want elevated (such as local dictation D146, window tiling and zero-flash multi-monitor polish D171/D172, zero-30%-cut app payments D153, or our developer App Framework) — or anything you want downplayed or removed?
- 2026-12-26T13:17Z Owner update (2026-12-26): we will also publish standalone apps with dedicated sub-websites sharing the Rouge family identity (easy link back to main OS page) while having their own color identity and working as standalone download landing pages — starting with Cosmos (the browser) and Apple ecosystem support. Tracked in its own task and recorded in specs/39-website.md.
- 2026-12-26T13:19Z Owner update (2026-12-26): showcase and comms strategy must explicitly span the full audience spectrum — not just advanced developers, but also children, older folks, families, Apple fans, and people giving older hardware a second life — with dedicated audience landing pages (tracked in a new branding task and recorded in specs/39-website.md).
- 2026-12-27T04:27Z answered: - Let's maybe not mention macOS directly. Rather allude to it. - Let's keep things as non technical as possible. Focus on the value prop to the target user, not the technical means. - That's a good first state. And your recommendations are good. Within sections, let's make sure we do actual storytelling and focus on value prop, not feature lists.
- 2026-12-27T04:29Z checked: Owner approves or edits the proposed showcase pillars, hero hierarchy and roadmap framing
- 2026-12-27T04:29Z checked: Agreed showcase pillars recorded in specs/39-website.md as the source of truth for T1645 (home page) and T1649 (User Guide)
- 2026-12-27T04:29Z done

## Result

Owner approved the showcase pillar hierarchy and framing (2026-12-27) with three guiding copy rules: allude to macOS rather than naming it directly, keep marketing copy as non-technical as possible focusing on user value prop rather than technical means, and do real storytelling inside sections instead of feature lists. Codified in specs/39-website.md, web/docs/voice-and-copy.md, and specs/branding-plan.md; unblocks T1645 (Home page design round).
