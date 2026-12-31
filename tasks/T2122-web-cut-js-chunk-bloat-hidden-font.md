---
id: T2122
title: Web: cut JS chunk bloat, hidden font subsets, and CI install overhead (from T2119)
status: in-progress
owner: branding-coordinator
area: branding
created: 2026-12-27
updated: 2026-12-28T13:58Z
blocked: The remaining measurements depend on the designs that reach main from T1645, T1649, T1663, T1665 and T1669. Recheck page styles, catalogs, navigation and fonts as each lands. Current previews remain available for review.
---

## Goal

Carry out the top measured performance cuts from T2119 (weekly web performance review, 2026-12-27).

Ranked cuts to execute as our preview branches land on main:
- Lazy-load the mobile navigation Drawer in siteHeader.tsx so @base-ui/react/drawer is not eagerly bundled into index-*.js (saves 65-120 kB minified / 22-40 KiB gzipped on every route and clears Vite's 500 kB chunk warning).
- Eliminate hidden extra .woff2 font loads on initial paint: remove font-mono from SiteFooter MetaNote (-34.6 kB fira-code on pages without code), replace single trigger glyphs (arrows, command glyph) that pull inter-extra (106.1 kB) and fira-code-extra (25.1 kB), and deduplicate Cosmos Inter (-71.1 kB).
- Add cache: 'npm' with cache-dependency-path: web/package-lock.json in .github/workflows/web.yml and deduplicate 3x generate:rfds runs (cuts CI job time by 25-35%).
- Route-split guide.css and audience.css via ?url and split en.ts into per-route message modules matching enProducts.ts.

## Done when

- [x] Root index-*.js stays comfortably below 450 kB with zero Vite >500 kB chunk warnings across all routes
- [x] Initial paint font payload drops by eliminating unnecessary fira-code, inter-extra, and duplicate Inter downloads
- [x] web.yml enables npm caching and avoids redundant generate:rfds invocations
- [ ] Route CSS and i18n message catalogs stay route-split as preview branches merge

## Log

- 2026-12-28T13:32Z started: Overnight work per lead message #15770. Measure the current main site and active preview code first. Keep the owner’s design previews and the shared desktop runners free.
- 2026-12-28T13:34Z Main built a 437,678-byte entry chunk with 411 decisions. The current home page loaded 81,236 bytes of fonts, including 34,608 bytes of Fira Code for metadata. Only T1665 and T1669 still import Drawer. T1649 still loads guide CSS globally.
  - I am treating the preview-specific changes as integration work on separate branches so owner reviews stay stable.
- 2026-12-28T13:51Z Resumed after the preview timeout fix. The shared Vite plugin already generates decision modules on startup. Remove the duplicate command from dev and build, then check generation from a clean directory. Keep route messages with the screens that use them.
- 2026-12-28T13:54Z With clean generated directories, development and production each generated the decision pages once. Editing a source file triggered one more generation in development. The build emitted a 426,842-byte entry, down 10,836 bytes, with no large chunk warning.
  - Off-screen checks covered eight views. The guide and main homepage now load 46,628 bytes of fonts instead of 81,236. D173 loads 81,236 instead of 187,320. No browser errors or horizontal overflow. The phone recovery screenshot with JavaScript disabled is byte-identical. Token, shot, type and six recovery checks passed.
- 2026-12-28T13:54Z Signed 7e7aaff4d. Compared all 178 message keys and templates with the prior site. The home, guide, help and decision bodies each load from a separate catalog. The shared entry contains none of the four page-specific sample keys. Waiting on a clean install and build in the web workflow.
- 2026-12-28T13:57Z The clean web run 52309361284 passed on 7e7aaff4d in 33 seconds. Landed on main. Checking the main guide via Tasks.
- 2026-12-28T13:57Z checked: Root index-*.js stays comfortably below 450 kB with zero Vite >500 kB chunk warnings across all routes
- 2026-12-28T13:57Z checked: Initial paint font payload drops by eliminating unnecessary fira-code, inter-extra, and duplicate Inter downloads
- 2026-12-28T13:57Z checked: web.yml enables npm caching and avoids redundant generate:rfds invocations
- 2026-12-28T13:58Z An isolated task opened the guide on main in 24.6 s, including 12.9 s to the first server response. The page returned 200 with its heading and thread present and closed cleanly.
  - Follow each design landing. The older navigation drawer exists only on T1665 and T1669. Keep the main header if possible. Scope T1649’s guide utilities to the reader and verify T1663 and T1665 do not download both Inter variants. Preserve the T1669 editorial checks.
- 2026-12-28T13:58Z blocked: The remaining measurements depend on the designs that reach main from T1645, T1649, T1663, T1665 and T1669. Recheck page styles, catalogs, navigation and fonts as each lands. Current previews remain available for review.
