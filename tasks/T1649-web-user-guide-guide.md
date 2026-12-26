---
id: T1649
title: Web: user guide (/guide)
status: in-progress
owner: web guide agent
area: branding
created: 2026-12-26
updated: 2026-12-26T14:16Z
waiting: the owner
preview: web branding/t1649-user-guide: /guide
---

## Goal

Build a clear, structured public User Guide at /guide, taking inspiration from olo-desktop.com for guide organization and readability while keeping Rouge visual language (Apple WWDC preview aesthetic and kit/design tokens).

Cover the core user mental model (three-folder home, immutable updates and rollback, encrypted per-user folders, permissions, snapshots and backup, containers, and agents) with clean sidebar navigation and phone-friendly reading.

## Thread

- 2026-12-26T14:16Z agent, iteration 1: User Guide (/guide) ready for design and copy review:
  - 8 chapters modeled on olo-desktop.com's layout in our visual tokens (sticky sidebar, Base UI mobile chapter menu at 390px, on-page TOC rail, pure HTML/Tiwi mental-model diagrams, and live /rfds cross-links).
  - Copy has been through a human-copywriting pass (plain, direct prose, zero AI filler).
  - Click Open Preview to inspect Desktop (1280), Mobile (390), Light and Dark, and reply right here with any tweaks.

## Done when

- [x] Structured multi-section user guide renders cleanly at /guide with sidebar navigation and deep links
- [x] Content accurately reflects decided specs and avoids unverified or pre-release-restricted claims
- [ ] Owner approves guide layout and structure in a preview design round
- [ ] Checked by the branding coordinator and landed on main

## Log

- 2026-12-26T13:29Z started
- 2026-12-26T13:29Z Started User Guide build on branch branding/t1649-user-guide in build/worktrees/branding-t1649-user-guide from main for live preview design round.
- 2026-12-26T13:41Z checked: Structured multi-section user guide renders cleanly at /guide with sidebar navigation and deep links
- 2026-12-26T13:41Z checked: Content accurately reflects decided specs and avoids unverified or pre-release-restricted claims
- 2026-12-26T13:41Z Built 8-chapter User Guide at /guide and /guide/$slug on branch branding/t1649-user-guide (commit d5480a0b8).
  - Chapters: overview (/guide), three-folders, accounts, apps, updates, backup, containers, agents; /guide/overview redirects cleanly to /guide; unknown slugs return HTTP 404.
  - Verified locally: npm run check:tokens (103 tokens match), npm run typecheck, npm run build (client main 470.65 kB / 158.99 kB gzip, guideLayout 27.90 kB / 5.73 kB gzip, CSS 61.10 kB / 14.36 kB gzip; SSR Worker 787.64 kB / 170.20 kB gzip, guideLayout 48.02 kB / 7.79 kB gzip), lock-check.mjs (31 workspace packages), and live vite preview HTTP checks (200 on all 8 chapters, 307 on /guide/overview, 404 on /guide/does-not-exist).
  - GitHub Actions web.yml passed in 90s: https://github.com/rougeos/rouge/actions/runs/51955629367. Ready for owner preview design round.
- 2026-12-26T13:42Z Coordinator reviewed branding/t1649-user-guide (d5480a0b8, CI green): clean 8-chapter olo-desktop-inspired guide with Base UI mobile drawer, pure Tiwi diagrams, honest built-vs-planned badges, and /rfds cross-links. Ready to open live preview design round with the owner as soon as kit T1651 (preview: web <branch>: <route>) lands on main.
- 2026-12-26T13:49Z Completed human copywriting pass across web/src/content/guide/en.ts and guide strings in web/src/i18n/messages/en.ts against web/docs/voice-and-copy.md (commit 43b8f7e9a).
  - Removed formulaic openers, contrast crutches, adjective triplets, buzzwords, and em-dash chains across all 8 chapters and diagrams; tightened prose and kept all factual accuracy, honest status notes, {brand} interpolation, and RFD links intact.
  - Re-verified npm run check:tokens, npm run typecheck, and npm run build locally; GitHub Actions web.yml green in 29s: https://github.com/rougeos/rouge/actions/runs/51956590440.
- 2026-12-26T13:49Z Coordinator read rewritten copy on branding/t1649-user-guide (43b8f7e9a, CI green in 29s): crisp, direct human prose passing web/docs/voice-and-copy.md. Queued for live preview design round as soon as kit T1651 lands on main.
- 2026-12-26T14:15Z preview: web branding/t1649-user-guide: /guide
