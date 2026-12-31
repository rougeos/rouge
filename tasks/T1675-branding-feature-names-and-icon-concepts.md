---
id: T1675
title: Branding: feature names and icon concepts for signature OS capabilities
status: done
owner: branding-coordinator
area: branding
created: 2026-12-26
updated: 2026-12-31T00:22Z
---

## Goal

Name key signature capabilities of the OS — alongside Cosmos (browser) and SkyDive (focused agent mode) — and pair each with a matching icon concept so the system has memorable personality across the desktop, Settings, User Guide and marketing website.

The owner directed (2026-12-26): "Also: we can brand more parts of the system. Just like Apple does with TimeMachine/Spotlight/Airdrop/etc. That gives them more personality, and matching icons."

Once names are chosen, coordinate with kit-coordinator (icon set under kit/design/) and apps-coordinator (Settings, Files, Onboarding and first-party app references) before rolling them out.

## Choice

Recorded your 8 picks (Rewind, Launcher, Peek, Keystone, Workbench, Agents, Keyring, Tether) alongside Cosmos, and removed SkyDive as a Rouge brand name. Two quick follow-ups to close out T1675:

(1) For (b) — what does Apple do across languages?
Apple splits names into two buckets:
- Coined or signature brand names stay in English everywhere: AirDrop, Time Machine, Spotlight, Continuity, Handoff, AirPlay, FaceTime, iCloud.
- Plain everyday words and system app names are translated into each locale: Keychain (Trousseau d'acces / Schlusselbund), Quick Look (Coup d'oeil / Ubersicht), Preview (Apercu), Files (Fichiers), Passwords (Mots de passe).

Applying Apple's exact split to our list:
- Stay in English everywhere (signature brands): Cosmos, Rewind, Keystone, Tether, and the new name for focused agent mode.
- Translate naturally per locale (plain system apps and common nouns): Launcher, Agents, Files, Preview, Keyring (like Keychain), Peek (like Quick Look), and Workbench (or keep Workbench/Peek in English if you want them as signature brands).

(2) Replacement name for focused agent mode (D89 — where the whole desktop drops down like Time Machine and an agent takes a clean full-screen space with a window and live overlays):
- Stage — your desktop steps back and the agent brings a window onto a clean, dedicated stage (icon: raised framed plane)
- Deck — tactile, 4 letters, pairs naturally with Workbench, Peek, and Tether (icon: angled sliding plane)
- Backstage — captures the desktop sliding away to reveal the agent's workspace behind it (icon: layered plane)
- Vantage — calm, elevated view watching the agent work with live overlays (icon: minimal split horizon)

Which localization rule and focused-agent-mode name do you want?

1. Follow Apple's split (keep Cosmos, Rewind, Keystone, Tether + agent mode in English; translate Launcher, Agents, Keyring, Peek, Workbench)
2. Keep all branded feature names in English everywhere (Cosmos, Rewind, Peek, Keystone, Workbench, Keyring, Tether + agent mode; translate only plain apps like Launcher and Agents)
3. Translate every common-word name (keep only Cosmos and the OS name untranslated)
4. I will specify the split and pick or write the agent-mode name

Lean: 1

## Answer

- 2026-12-31T00:17Z option 1: Follow Apple's split (keep Cosmos, Rewind, Keystone, Tether + agent mode in English; translate Launcher, Agents, Keyring, Peek, Workbench)

## Done when

- [x] Owner picks or refines the shortlist of branded feature names
- [x] Approved feature names and icon briefs documented in specs/39-website.md and shared with kit-coordinator and apps-coordinator

## Log

- 2026-12-26T13:47Z asked: We already have two owner-named pieces with strong character: Cosmos (standalone browser) and SkyDive (focused agent mode). Here is a curated shortlist of 1-word names and icon directions for eight other signature OS capabilities — aiming for tactile, memorable, non-cliche names (and avoiding existing trademarks or poisoned names like Recall). Pick favorites, mix and match, or toss your own in: (1) Snapshots & Encrypted Backup (15-min local history + 1-click undo + Time Machine-simple backup, D38/D100/D116) - Rewind — instant, self-explanatory for both families and developers (icon: crisp counter-clockwise dial arc) - Amber — evocative and ties straight into our warm amber accent color (icon: faceted drop / capsule) - Waypoint — clean, works well for both timelines and restore points (icon: minimal timeline marker) (2) Quick Launcher & Instant Search (unified app grid + fast file/app search + conversions, D99/D174) - Beacon — warm, clear, pairs nicely with Cosmos and SkyDive (icon: crisp light beam / 4-point star) - Compass — classic, familiar, zero jargon (icon: geometric compass needle) - Lens — understated and visual (icon: clean optical ring) (3) Instant File Preview (spacebar preview in Files without opening an app, D168/D508) - Peek — playful, 4 letters, immediately obvious (icon: page with lifted corner) - Glance — calm and crisp (icon: focused view frame) - Loupe — classic craft/photography nod (icon: inspection glass) (4) Verified Boot, Encryption & Sandboxing (cryptographically sealed OS + TPM vault + strict app ceiling, D102/D120/D184) - Seal — literally describes our sealed boot chain, short and strong (icon: geometric tamper seal) - Keystone — architectural, holds the whole chain of trust together (icon: keystone arch) - Lockbox — warm and plain-English for family pages (icon: minimal locked case) (5) Built-In Container Dev Environments (rootless Podman sandboxes keeping the host clean, D400/D409/D420) - Hangar — fits naturally alongside Cosmos and SkyDive (icon: clean open-bay frame) - Workbench — practical, immediately understood by developers (icon: modular block grid) - Capsule — emphasizes clean isolation (icon: pill/container outline) (6) Agent Manager (manages Claude Code, Codex, Antigravity + 7-tool OS bridge beside SkyDive mode, D6/D512/spec 38) - Dispatch — crisp, operational, pairs cleanly with SkyDive (icon: routing/signal glyph) - Switchboard — tactile, emphasizes permission control and panic stop (icon: minimal patch-dot grid) - Keep plain 'Agents' for the app and let SkyDive carry the branded name (7) Synchronized Passwords & Autofill (encrypted sync + 2FA code fill + third-party API, D148/D196) - Keyring — plain, classic, zero ego (icon: minimal twin-ring key) - Latch — short, tactile, modern (icon: mechanical latch mark) - Cipher — clean and technical (icon: notched key glyph) (8) Cross-Device / Apple Ecosystem Bridge (standalone interoperability app: nearby sharing, clipboard, continuity, T1663) - Relay — crisp, suggests fast handoff between your devices (icon: two-node arc) - Bridge — plain, friendly, zero ambiguity (icon: clean span arc) - Tether — tactile, short (icon: magnetic link) Questions: (a) Which names jump out (or do you want different names for any of 1-8)? (b) Should branded feature names stay identical across languages (like AirDrop / Spotlight), or be translated where a common word fits (like Rewind / Keyring)?
- 2026-12-27T04:56Z answered: Skydive is an OpenAI name. I called it that so that we know what we're trying to match, but we'll need a different name. 1. Rewind. 2. No branding for now. Just Launcher. 3. Peek. 4. Keystone. 5. Workbench. 6. Agents for now. 7. Keyring. 8. Tether. For (b): what does Apple do?
- 2026-12-27T04:57Z started
- 2026-12-27T04:57Z Recorded owner picks from 2026-12-27: Rewind (snapshots/backup), Launcher (plain), Peek (instant file preview), Keystone (verified boot/encryption/sandboxing), Workbench (dev containers), Agents (plain), Keyring (passwords/autofill), Tether (cross-device/Apple bridge), alongside Cosmos (browser).
  - Noted that SkyDive is an OpenAI name used only as a reference placeholder in D89 and must not be used as our public brand name; sending a short replacement shortlist and Apple's localization rule in follow-up.
- 2026-12-27T04:57Z asked: Recorded your 8 picks (Rewind, Launcher, Peek, Keystone, Workbench, Agents, Keyring, Tether) alongside Cosmos, and removed SkyDive as a Rouge brand name. Two quick follow-ups to close out T1675: (1) For (b) — what does Apple do across languages? Apple splits names into two buckets: - Coined or signature brand names stay in English everywhere: AirDrop, Time Machine, Spotlight, Continuity, Handoff, AirPlay, FaceTime, iCloud. - Plain everyday words and system app names are translated into each locale: Keychain (Trousseau d'acces / Schlusselbund), Quick Look (Coup d'oeil / Ubersicht), Preview (Apercu), Files (Fichiers), Passwords (Mots de passe). Applying Apple's exact split to our list: - Stay in English everywhere (signature brands): Cosmos, Rewind, Keystone, Tether, and the new name for focused agent mode. - Translate naturally per locale (plain system apps and common nouns): Launcher, Agents, Files, Preview, Keyring (like Keychain), Peek (like Quick Look), and Workbench (or keep Workbench/Peek in English if you want them as signature brands). (2) Replacement name for focused agent mode (D89 — where the whole desktop drops down like Time Machine and an agent takes a clean full-screen space with a window and live overlays): - Stage — your desktop steps back and the agent brings a window onto a clean, dedicated stage (icon: raised framed plane) - Deck — tactile, 4 letters, pairs naturally with Workbench, Peek, and Tether (icon: angled sliding plane) - Backstage — captures the desktop sliding away to reveal the agent's workspace behind it (icon: layered plane) - Vantage — calm, elevated view watching the agent work with live overlays (icon: minimal split horizon) Which localization rule and focused-agent-mode name do you want? (1: Follow Apple's split (keep Cosmos, Rewind, Keystone, Tether + agent mode in English; translate Launcher, Agents, Keyring, Peek, Workbench); 2: Keep all branded feature names in English everywhere (Cosmos, Rewind, Peek, Keystone, Workbench, Keyring, Tether + agent mode; translate only plain apps like Launcher and Agents); 3: Translate every common-word name (keep only Cosmos and the OS name untranslated); 4: I will specify the split and pick or write the agent-mode name)
- 2026-12-31T00:17Z answered: option 1 (Follow Apple's split (keep Cosmos, Rewind, Keystone, Tether + agent mode in English; translate Launcher, Agents, Keyring, Peek, Workbench))
- 2026-12-31T00:18Z The owner chose option 1 for localization. Keep Cosmos, Rewind, Keystone and Tether in English. Translate Launcher, Agents, Keyring, Peek and Workbench.
  - The eventual name of the focused agent mode will also stay in English. This answer did not select a name. T2374 still covers review of the artwork.
- 2026-12-31T00:18Z checked: Owner picks or refines the shortlist of branded feature names
- 2026-12-31T00:20Z The focused mode gets its own naming question in T2828 so a decision to wait for a prototype leaves the localization rule in force. The six icon briefs follow the current T2374 study.
- 2026-12-31T00:22Z Recorded D600 and the six proposed icon briefs in the website spec. Shared the names, translation rules and drawings to review with the Kit and Apps coordinators.
  - T2374 remains open for artwork approval. No assets, app labels or previews changed.
- 2026-12-31T00:22Z checked: Approved feature names and icon briefs documented in specs/39-website.md and shared with kit-coordinator and apps-coordinator
- 2026-12-31T00:22Z Checked all nine names in the table, the six SVG study filenames, links and both index entries. The decision checker validated 443 records. Board validation and the whitespace check passed.
- 2026-12-31T00:22Z D600, the website spec and the separate T2828 question landed on main at 41dc61e172. Apps confirmed it will use the rule for visible and accessible labels.
- 2026-12-31T00:22Z done

## Result

The owner’s name and translation choices are in D600 and the feature table in spec 39 at 41dc61e172. Kit and Apps received the table and the six icon briefs.

The focused agent mode’s name remains open in T2828. Artwork approval stays in T2374.
