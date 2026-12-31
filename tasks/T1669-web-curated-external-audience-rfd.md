---
id: T1669
title: Review the public archive of design decisions
status: in-progress
owner: web rfd curation agent
area: branding
created: 2026-12-26
updated: 2026-12-31T06:57Z
waiting: the owner
parent: T1646
preview: web branding/t1669-rfds-v3: /rfds
---

## Goal

Upgrade the public RFD portal (/rfds) from raw internal decision records to a curated, external-audience-ready publication while keeping decisions/D*.md strictly read-only.

The owner directed (2026-12-26): "For the public RFD portal: we'll make sure to cleanup each and present them in a way that's easily digestible by an external audience. Not just the internal text as-is."

Architecture:
- Keep decisions/D*.md untouched (so tools/decisions and area coordinators remain the sole editors of raw records).
- Add a public editorial overlay under web/src/content/rfds/ (or web/content/rfds/) with per-RFD visibility (featured | public | internal) so internal operational records (GitHub billing plans, agent delegation, work branches, raw task-board rules) stay out of the public portal by default.
- Present each published RFD with a digestible external-reader structure: plain-English title, TL;DR / At a Glance summary card (what was decided, why it matters, key tradeoff), cleaned-up Markdown prose stripped of internal task IDs (T###), orchestrator jargon and 'reference app' phrasing, plus a transparent link to the raw source record in git.
- Add source-hash drift detection and an editorial hygiene check (npm run check:rfds) that flags when a source decision in decisions/ changes (refined/superseded) or when internal-only wording slips into a public RFD.
- Curate an initial flagship batch of core product & architecture RFDs (e.g. D18, D25, D37/D38, D58, D63, D84-D88, D100/D116, D119/D136, D134, D139, D141, D184/D190, D501) for owner review in a live preview design round.

## Thread

- 2026-12-26T14:16Z agent, iteration 1: Curated external-audience RFD portal (/rfds) ready for design and copy review:
  - 18 flagship decisions cleaned up for external readers (8 featured in a Start Here grid + 10 public) with At a Glance cards (The decision / Why it matters / Key tradeoff), raw GitHub source links, and internal operational records kept off the public portal.
  - Click Open Preview to check /rfds and individual records like /rfds/D18 and /rfds/D84 across Desktop, Mobile, Light and Dark.
- 2026-12-26T17:12Z agent, iteration 2: Ground-up editorial redesign of /rfds and /rfds/$id (commit 9fa7d4183 on branding/t1669-rfds-v2):
  - Elevated the curated public RFD portal with Codex (gpt-6.3-astra xhigh) to an Oxide / Stripe-Press architectural journal cohesive with the redesigned /guide, visually audited across 1440px and 390px in both light and dark modes (zero horizontal overflow; decisions/ strictly untouched).
  - Architectural masthead with custom isometric OS-layer schematic illustration, tight-tracked display headline, and tabular ledger strip (18 Published, 08 Start here, 09 Areas).
  - Start here foundational reading shelf: crisp D018 / D025 / D063 display numerals paired with custom drafted engineering icons and concise human summaries.
  - Oxide-style searchable ledger (ID, Decision, Status, Area, Date) with Base UI search, status pills, and area filter.
  - Magazine-grade article reader (/rfds/D18, etc.): dark/light architectural header, sculpted 3-column At a Glance brief (The decision, Why it matters, Key trade-off, related RFDs and specs), comfortable reading measure, and sticky right-hand On This Page + metadata rail.
  - All 6 checks pass (check:rfds, check:tokens, check:shots, test:help, typecheck, build) and internal records (/rfds/D8) return HTTP 404.
- 2026-12-27T13:23Z owner: - Better than v1.
  - Doesn't need to match the system colors, we can come up with a different visual identity for the website. The OS colors will be A. Changeable to a different accent color B. Will look more transparent than grey.
  - Second row of "hero" RFDs doesn't really make sense.
  - General style is still too slop-y.
  - Topbar is completely not adequate, but other agents might already be working on that.
- 2026-12-27T13:23Z agent, state: Heard — stripping out the slop markers and redundant hero RFD row, upgrading the site topbar, and refining /rfds into a razor-sharp Oxide/Stripe-Press publication with a fresh, non-grey web visual identity (branding/t1669-rfds-v3).
- 2026-12-27T13:44Z agent, iteration 3: Rebuilt /rfds, /rfds/$id, and the shared SiteHeader on branch branding/t1669-rfds-v3 (5d7517fbb, web.yml green).
  - What changed based on your feedback:
  - Fresh editorial web identity (no muddy OS grey): pure gallery white (#FFFFFF) in light mode and deep ink obsidian (#09090B) in dark mode, paired with a restrained editorial crimson accent for the geometric brand mark, active states, and RFD IDs.
  - Upgraded shared SiteHeader: single compact 52 px frosted sticky bar with the crisp geometric R mark + wordmark, centered navigation with active crimson underline, quiet GitHub link, and a compact icon-only appearance toggle (plus clean mobile drawer).
  - Eliminated the redundant second row of 'hero' RFD cards and decorative isometric artwork — /rfds now opens directly from a tight typographic masthead and clean search/filter bar into an Oxide/Stripe-Press publication ledger.
  - Monograph reader (/rfds/$id): hairline-ruled metadata bar, crimson left-ruled At a Glance summary, and sticky On this page outline. All 18 curated editions pass check:rfds, decisions/ is untouched, and internal records stay HTTP 404.
  - Open Preview to check the new topbar, fresh palette, and /rfds ledger in both light and dark modes!
- 2026-12-31T06:57Z agent: Should we keep this layout for the public list of design decisions and the individual articles, or what would you change?
  - Visitors can now search one list of decisions. Each article starts with what we chose, why it matters and what we gave up.
  - In Open Preview, find “A way out of any app” and open it. Can you tell what happens if a game freezes and why the desktop needs its own shortcut?
  - Is the top bar easy to read and navigate in both light and dark mode? Reply here with approval or what got in your way. I’ll check the approved layout before it goes on the site.

## Done when

- [x] Editorial overlay and visibility filter (featured/public/internal) integrated into web/scripts/generate-rfds.mjs while keeping decisions/ read-only
- [x] Source-hash drift check and external-readability hygiene check (npm run check:rfds) wired into web.yml
- [ ] Digestible RFD detail layout (At a Glance TL;DR card + cleaned prose + GitHub raw-source link) and initial flagship batch of curated public RFDs reviewed with the owner in a live preview round
- [ ] Checked by the branding coordinator and landed on main

## Log

- 2026-12-26T13:42Z started
- 2026-12-26T13:42Z Started editorial curation layer and flagship public RFD cleanup on branding/t1669-rfd-curation.
- 2026-12-26T13:45Z Read specs, web RFD code, voice-and-copy rubric, and all 18 flagship decision records. Designing editorial overlay (web/src/content/rfds/), generator & drift/hygiene linter (check:rfds), and digestible UI (Featured bento + At a Glance cards).
- 2026-12-26T13:56Z checked: Editorial overlay and visibility filter (featured/public/internal) integrated into web/scripts/generate-rfds.mjs while keeping decisions/ read-only
- 2026-12-26T13:56Z checked: Source-hash drift check and external-readability hygiene check (npm run check:rfds) wired into web.yml
- 2026-12-26T13:56Z Landed curated external-audience RFD editorial layer on branding/t1669-rfd-curation (commit 456b70d10).
  - Added 18 curated flagship public RFDs (8 featured, 10 public) under web/src/content/rfds/ with human-copywriter editorial pass and zero changes to decisions/.
  - Wired source-hash drift check and external-readability hygiene lint (npm run check:rfds) into web.yml; CI run 51957433262 green in 26s.
  - Added Featured Start Here bento grid on /rfds, At a Glance TL;DR card on /rfds/$id, and clean HTTP 404 filtering for uncurated internal records.
- 2026-12-26T13:57Z Coordinator reviewed branding/t1669-rfd-curation (456b70d10, CI green in 26s): 18 curated flagship public RFDs (8 featured, 10 public) passing web/docs/voice-and-copy.md, At a Glance TL;DR cards, Start Here featured grid, HTTP 404 on internal operational records, source-hash drift and hygiene check (npm run check:rfds) wired into web.yml, and SSR Worker JS reduced from 979.7 kB to 383.8 kB gzip. Ready for live preview round on /rfds once kit T1651 lands on main.
- 2026-12-26T14:15Z preview: web branding/t1669-rfd-curation: /rfds
- 2026-12-26T16:04Z Owner review (2026-12-26): Holding Iteration 1 for a full visual rethink alongside the new editorial marketing design language (sharp Oxide/Stripe-Press typographic craft instead of generic card grids).
- 2026-12-26T16:51Z started: Redesigning the public decision journal and reader on branding/t1669-rfds-v2. The coordinator will post the next preview.
- 2026-12-26T16:52Z Clean install and baseline check passed for 8 featured and 10 public records. Compared decision changes since 456b70d10 and against local main. D239 and D247 are outside this set.
- 2026-12-26T16:58Z Added the illustrated masthead, reading shelf and responsive ledger. The generator now emits the same heading anchors as the essay and tracks links between published editions for related reading.
- 2026-12-26T17:03Z The built preview returned 200 for the index and D18, and 404 for D8 and D401. First offscreen review found the desktop ledger using the phone column template and the drawing crowding the phone masthead. Correcting both.
- 2026-12-26T17:09Z Corrected the ledger and masthead, and stacked table rows with column labels on small screens. Checked both themes at 1440 and 390 pixels in Electron.
  - Verified all 18 articles at phone width, live contents links, search, combined filters, reset and previous/next navigation.
- 2026-12-26T17:11Z Final checks passed after a clean install. All 18 articles have matching source hashes and unchanged bodies. All 103 shared tokens match.
  - The help tests, shot checks, typecheck, production build and staged diff checks passed. Verified both themes in the built preview and found no overflow from 320 to 1440 pixels.
- 2026-12-26T17:11Z Signed commit 9fa7d4183 on branding/t1669-rfds-v2 is ready for the coordinator’s review. The worktree is clean. The coordinator will post the next preview.
- 2026-12-26T17:12Z preview: web branding/t1669-rfds-v2: /rfds
- 2026-12-27T13:23Z Owner reviewed branding/t1669-rfds-v2 (2026-12-27): better than v1, and unlocked a major site-wide direction: the website does not need to match OS grey/system colors (the OS accent is user-changeable and more transparent than grey), so web/ can establish its own distinct visual identity.
  - Specific fixes for T1669 v3: (1) upgrade the shared site topbar (not adequate yet), (2) remove the redundant second row of 'hero' RFD cards, (3) eliminate remaining AI slop markers for a clean, typographic Oxide/Stripe-Press publication style.
- 2026-12-27T13:25Z started: Preparing the third round on branding/t1669-rfds-v3. The coordinator handles the preview and thread.
- 2026-12-27T13:26Z Restored the v2 editions, visibility checks, generator and workflow step. D184 adds one reference to D439 about camera permissions. The public text still covers the same decision.
  - Refreshed only its source hash. All 18 editions pass the drift, hygiene and link checks.
- 2026-12-27T13:30Z Replaced the featured shelf and illustrated masthead with one list. All published includes 18 records and Core decisions selects the eight featured ones.
  - Added short index summaries without changing the v2 reader text. The shared header now has a compact appearance control and a mobile drawer.
- 2026-12-27T13:35Z The built preview serves the index, all 18 padded IDs and D18 with HTTP 200. Eight unlisted or invalid paths return 404, including D077 and D439.
  - Compared all 18 v2 editions byte for byte after accounting for the added ledger lines and D184 hash. First offscreen review measured a 52 px sticky header and no page overflow at 1440 and 390 px.
- 2026-12-27T13:38Z All six local checks pass on the assigned checkout. The public index now loads with the RFD routes, reducing the shared client bundle from 518 to 495 kB.
  - While reviewing, main gained D442 in the refinement list of D184. The checked-out source stays read-only. Its newer hash is 56f89d20aa20 on main.
- 2026-12-27T13:41Z Signed commit 5d7517fbb on branding/t1669-rfds-v3. The signature matches the parent key. The worktree is clean and decisions/ is unchanged. No push or thread post.
  - Inspected 22 offscreen PNGs. The 52 px header and all 18 records fit at 1440, 1024 and 390 px. Verified filters, search, outline, adjacent links, appearance and drawer.
  - The newer D184 hash for D442 passes check:rfds against main in a separate check. The local one-line patch for landing changes only the web edition.
- 2026-12-27T13:44Z preview: web branding/t1669-rfds-v3: /rfds
- 2026-12-31T06:57Z reworded the title; it was: Web: curated external-audience RFD editorial layer and cleanup
