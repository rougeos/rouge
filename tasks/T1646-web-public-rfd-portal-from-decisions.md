---
id: T1646
title: Web: public RFD portal from decisions/
status: done
owner: web rfd agent
area: branding
created: 2026-12-26
updated: 2026-12-26T13:29Z
---

## Goal

Build /rfds and /rfds/:id reading the monorepo decisions/D*.md files directly at build time, with zero manual duplication.

Include search, filtering by status and area, clean Markdown typography and cross-links to related decision records and specs.

## Done when

- [x] All valid decisions/D*.md records render cleanly at /rfds and /rfds/:id
- [x] Search and status filtering work without breaking SSR or Worker bundle size
- [x] Checked by the branding coordinator and landed on main

## Log

- 2026-12-26T13:15Z started
- 2026-12-26T13:15Z Started work on branch branding/t1646-rfd-portal in build/worktrees/branding-t1646-rfd-portal from main (96bbe8e0c).
- 2026-12-26T13:18Z Audited all 317 decision records in decisions/ (9 categories in README.md; statuses: decided, refined, superseded; inline & multi-line YAML arrays; tables, fenced code, nested lists, and relative repo/decision links). Starting build-time RFD generator and routes.
- 2026-12-26T13:26Z Implemented build-time RFD generator, /rfds archive, and /rfds/$id detail routes (commit 4d5e0fd39 on branding/t1646-rfd-portal).
  - Parsed all 317 decisions/D*.md records across 9 categories (277 decided, 35 refined, 5 superseded) with zero unescaped HTML or broken cross-links.
  - Verified npm run check:tokens (103 tokens), npm run typecheck, npm run build, lock-check.mjs (31 workspace packages), and live preview SSR curl checks for /rfds, /rfds?q=Flatpak&status=refined, /rfds/D18, /rfds/D501, /rfds/D009, /rfds/d18, /rfds/D108, /rfds/D233, and 404 on /rfds/D999999.
  - Bundle sizes: main client entry 419.6 kB (139.2 kB gz, zero RFD data); lazy RFD index chunk 206.7 kB (49.7 kB gz); per-RFD detail chunks 2-10 kB gz; Worker SSR index.js 769.2 kB (165.6 kB gz), total server JS 3,108.6 kB (979.7 kB gz).
  - Pushed to origin branding/t1646-rfd-portal; waiting on web.yml CI run.
- 2026-12-26T13:27Z checked: All valid decisions/D*.md records render cleanly at /rfds and /rfds/:id
- 2026-12-26T13:27Z checked: Search and status filtering work without breaking SSR or Worker bundle size
- 2026-12-26T13:27Z GitHub Actions web.yml passed (24s wall / 21s job): https://github.com/rougeos/rouge/actions/runs/51954200802. Ready for branding-coordinator review and landing.
- 2026-12-26T13:29Z checked: Checked by the branding coordinator and landed on main
- 2026-12-26T13:29Z Coordinator reviewed branding/t1646-rfd-portal (4d5e0fd39), cherry-picked to main (1de16ddf0), and independently verified from main:
  - npm run generate:rfds parsed 318 decision records across 10 categories cleanly (decisions/ untouched)
  - npm run check:tokens (103 shared tokens), npm run typecheck, npm run build (969 ms SSR Worker) and lock-check.mjs (31 workspace packages) all passed
  - Live vite preview on 127.0.0.1:43130 verified HTTP 200 on /rfds, /rfds/D18, /rfds/D501, /rfds/D009 and styled HTTP 404 on /rfds/D999999
- 2026-12-26T13:29Z done

## Result

Landed on main in 1de16ddf0: build-time RFD generator (web/scripts/generate-rfds.mjs) reading decisions/D*.md read-only, /rfds archive with search, status and category filters, /rfds/ detail view with structured metadata header, cross-linked relationships and responsive prose, zero new dependencies, and decisions/** wired into .github/workflows/web.yml.
