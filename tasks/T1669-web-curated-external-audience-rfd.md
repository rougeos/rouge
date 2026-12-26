---
id: T1669
title: Web: curated external-audience RFD editorial layer and cleanup
status: queued
owner: unassigned
area: branding
created: 2026-12-26
updated: 2026-12-26T13:31Z
parent: T1646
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

## Done when

- [ ] Editorial overlay and visibility filter (featured/public/internal) integrated into web/scripts/generate-rfds.mjs while keeping decisions/ read-only
- [ ] Source-hash drift check and external-readability hygiene check (npm run check:rfds) wired into web.yml
- [ ] Digestible RFD detail layout (At a Glance TL;DR card + cleaned prose + GitHub raw-source link) and initial flagship batch of curated public RFDs reviewed with the owner in a live preview round
- [ ] Checked by the branding coordinator and landed on main
