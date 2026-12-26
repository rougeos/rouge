---
id: T1663
title: Web: standalone product sub-site architecture (Cosmos and Apple ecosystem support)
status: in-progress
owner: web subsites agent
area: branding
created: 2026-12-26
updated: 2026-12-26T14:16Z
waiting: the owner
preview: web branding/t1663-standalone-subsites: /cosmos
---

## Goal

Design and build reusable standalone sub-website support inside web/ for apps we publish independently — starting with Cosmos (our standalone browser, D69) and our Apple ecosystem support app — and scaling to future standalone apps (D92).

The owner asked (2026-12-26): "Also: we'll publish some apps standalone. One will be the browser, Cosmos, another will be the Apple ecosystem support. So we'll need dedicated sub-websites for these (in a way that still belongs to the same identity, and makes it easy to find the main page, but still have their own color identify and work as standalone landing pages to download these other apps)."

Each sub-site shares the Rouge visual family (surfaces, hairlines, Inter/Fira Code typography, Base UI + Tiwi components, mobile-first layout, light/dark modes, day-one localization) with a clear path back to the main OS site, while carrying its own product accent palette (data-product token overrides) and working as a standalone download landing page (supporting both path routes and future custom subdomain/domain routing on the same Cloudflare Worker).

## Thread

- 2026-12-26T14:16Z agent, iteration 1: Cosmos standalone browser sub-site (/cosmos) ready for design and copy review:
  - Built on our reusable ProductShell with Cosmos's own cobalt accent identity (data-product="cosmos"), quiet Rouge family breadcrumb back to /, interactive Sidebar vs. Top-tabs layout switcher, platform selector card, and witty Apple-style section taglines.
  - Click Open Preview to check Desktop (1280), Mobile (390), Light and Dark, and leave feedback right here.

## Done when

- [x] Reusable ProductShell / data-product accent-theme mechanism in web/ with shared Rouge family navigation back to the main OS site
- [ ] Cosmos browser sub-site design round and standalone download landing page reviewed with the owner via live preview
- [ ] Apple ecosystem support sub-site design round and standalone download landing page reviewed with the owner via live preview (with trademark/clean-room copy review)
- [ ] Checked by the branding coordinator and landed on main

## Log

- 2026-12-26T13:42Z started
- 2026-12-26T13:42Z Started reusable ProductShell, data-product accent theme system, and initial Cosmos standalone sub-site draft on branding/t1663-standalone-subsites.
- 2026-12-26T13:52Z checked: Reusable ProductShell / data-product accent-theme mechanism in web/ with shared Rouge family navigation back to the main OS site
- 2026-12-26T13:52Z Completed stage 1 of standalone product sub-site architecture and initial Cosmos landing page on branding/t1663-standalone-subsites (commit 7f1ed12df):
  - Added web/src/products.ts registry with resolveProductFromPath and subdomain helper, plus scoped [data-product="cosmos"] cobalt-blue light-dark accent overrides in web/src/styles/app.css (all 103 shared @theme tokens untouched).
  - Added reusable ProductShell, ProductHeader (family breadcrumb back to /, accent mark, Base UI Collapsible mobile menu), ProductFooter (cross-links to / and /rfds/D69), ProductDownloadCard (Base UI Tabs platform status selector), and CosmosLayoutPreview (interactive sidebar vs top-tabs switcher) rendered on /cosmos.
  - Verified check:tokens (103/103), typecheck, production build, lock-check (31 packages), live vite preview SSR across /, /cosmos, /guide, /rfds, and GitHub Actions web.yml run 51957017868 (success). Ready for coordinator review and live preview design round.
- 2026-12-26T13:54Z Coordinator reviewed branding/t1663-standalone-subsites (7f1ed12df, CI green in 29s): clean reusable ProductShell/ProductHeader/ProductFooter/ProductDownloadCard, scoped data-product="cosmos" cobalt accent overrides (all 103 shared tokens intact), interactive sidebar-vs-top-tabs preview, and witty human copy passing web/docs/voice-and-copy.md. Queued for live preview design round on /cosmos once kit T1651 lands on main.
- 2026-12-26T14:15Z preview: web branding/t1663-standalone-subsites: /cosmos
