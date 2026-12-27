---
id: T1669
title: Web: curated external-audience RFD editorial layer and cleanup
status: in-progress
owner: web rfd curation agent
area: branding
created: 2026-12-26
updated: 2026-12-26T14:16Z
waiting: the owner
parent: T1646
preview: web branding/t1669-rfd-curation: /rfds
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
