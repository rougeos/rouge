---
id: T2122
title: Web: cut JS chunk bloat, hidden font subsets, and CI install overhead (from T2119)
status: in-progress
owner: branding-coordinator
area: branding
created: 2026-12-27
updated: 2026-12-28T13:34Z
---

## Goal

Carry out the top measured performance cuts from T2119 (weekly web performance review, 2026-12-27).

Ranked cuts to execute as our preview branches land on main:
- Lazy-load the mobile navigation Drawer in siteHeader.tsx so @base-ui/react/drawer is not eagerly bundled into index-*.js (saves 65-120 kB minified / 22-40 KiB gzipped on every route and clears Vite's 500 kB chunk warning).
- Eliminate hidden extra .woff2 font loads on initial paint: remove font-mono from SiteFooter MetaNote (-34.6 kB fira-code on pages without code), replace single trigger glyphs (arrows, command glyph) that pull inter-extra (106.1 kB) and fira-code-extra (25.1 kB), and deduplicate Cosmos Inter (-71.1 kB).
- Add cache: 'npm' with cache-dependency-path: web/package-lock.json in .github/workflows/web.yml and deduplicate 3x generate:rfds runs (cuts CI job time by 25-35%).
- Route-split guide.css and audience.css via ?url and split en.ts into per-route message modules matching enProducts.ts.

## Done when

- [ ] Root index-*.js stays comfortably below 450 kB with zero Vite >500 kB chunk warnings across all routes
- [ ] Initial paint font payload drops by eliminating unnecessary fira-code, inter-extra, and duplicate Inter downloads
- [ ] web.yml enables npm caching and avoids redundant generate:rfds invocations
- [ ] Route CSS and i18n message catalogs stay route-split as preview branches merge

## Log

- 2026-12-28T13:32Z started: Overnight work per lead message #15770. Measure the current main site and active preview code first. Keep the owner’s design previews and the shared desktop runners free.
- 2026-12-28T13:34Z Main built a 437,678-byte entry chunk with 411 decisions. The current home page loaded 81,236 bytes of fonts, including 34,608 bytes of Fira Code for metadata. Only T1665 and T1669 still import Drawer. T1649 still loads guide CSS globally.
  - I am treating the preview-specific changes as integration work on separate branches so owner reviews stay stable.
