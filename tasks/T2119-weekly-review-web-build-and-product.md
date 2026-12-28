---
id: T2119
title: Weekly review: web build and product performance bottlenecks, week of 2026-12-27
status: done
owner: branding-weekly-perf
area: branding
created: 2026-12-27
updated: 2026-12-27T16:02Z
---

## Goal

Scheduled weekly review of performance bottlenecks for area branding (AGENTS.md coordinator responsibility).

Measure where time and resources go in two places:
- Build system: web.yml step times across recent green and red runs, local check/build/preview timings, and screenshot sync latency.
- Product: client and server bundle sizes (including the 506 kB chunk warning), image and font transfer sizes, and page rendering overhead across web/.

End in a ranked list of cuts, each with a measurement and what would lift it.

## Done when

- [x] Measure web.yml CI step times and local build/check timings across recent runs
- [x] Measure web/ bundle, chunk, font, and image payload sizes and identify top bottlenecks
- [x] Record a ranked list of cuts with measurements and create follow-up tasks for any worth doing

## Log

- 2026-12-27T15:55Z started
- 2026-12-27T16:00Z Weekly performance audit (2026-12-27): build system & product payloads measured across main and 5 active preview worktrees.
  - Build system (web.yml — 31/31 green; wall-clock min 22s, median 29s, p90 31s, max 90s; job 18–26s, queue 2–3s):
  - Install (npm ci, 214 pkgs): 6.0–10.7s (median 9s, ~41% of job) — no actions/setup-node npm cache.
  - Checkout: 3.9–6.0s (median 4s, ~18%) — full monorepo checkout when web.yml only reads web/, kit/design/theme.css, decisions/.
  - Build (npm run build): 3.0–5.0s (median 3.5s, ~16%) — Vite client 0.59–1.05s, SSR 0.40–0.78s (T1669's 370->18 RFD cut lowered Vite build -27%).
  - Redundant RFD generation: Typecheck runs generate:rfds (110–170ms), Build runs generate:rfds again, and rfdsPlugin().buildStart() runs it a 3rd time (~0.5s wasted/run).
  - Local check medians (3 runs): check:tokens 295ms (CI 0.19s), check:shots 275ms (CI 0.19s), test:help 275ms (CI 0.34s), check:rfds on T1669 0.05s script.
  - Product payloads (ranked cuts, exact measurements):
  - 1. [HIGH] Root JS chunk >500 kB warning — index-*.js jumped from 429.6 kB (138.7 KiB gz) on main to 494.7 kB (159.9 KiB gz) on T1669 and 506.1 kB (164.1 KiB gz) on T1645. Root cause: siteHeader.tsx eagerly imports @base-ui/react/drawer (router.js.map shows @base-ui/react + @base-ui/utils jumping from 157.6 kB to 402.2 kB unminified, +65–76 kB minified / +21–25 KiB gz on every page including desktop & /help). Fix: lazy-load mobile Drawer on click or replace with lightweight panel -> cuts ~65–120 kB minified (~22–40 KiB gz) from every route and eliminates the 500 kB Vite warning.
  - 2. [HIGH] Hidden extra font subsets on initial paint — unicode-range check proves single glyphs (⌘ U+2318, ←/→, ‑ U+2011) on T1649 & T1663 trigger inter-extra-wght-normal.woff2 (106.1 kB) + fira-code-extra-wght-normal.woff2 (25.1 kB) = +131.2 kB on initial paint. Plus T1663 cosmos.css adds duplicate Cosmos Inter (inter-latin-standard-normal.woff2, 71.1 kB, no unicode-range) on top of inter-latin-wght-normal (46.6 kB), and SiteFooter MetaNote forces fira-code-latin-wght-normal (34.6 kB) on every marketing page just to render 'MIT'. Fix: render ⌘/arrows as inline SVG or system fallback font, remove duplicate Cosmos Inter or switch global Inter to standard-latin only, remove font-mono from SiteFooter MetaNote, and drop unused @fontsource-variable/inter/wght-italic (49.9 kB) where unneeded -> saves 35–237 kB on first paint.
  - 3. [HIGH] Land T1669 RFD curation — cuts total client JS from 330 chunks / 2,121 kB (802 KiB gz) to 29 chunks / 669 kB (231 KiB gz, -68%), /rfds index chunk from 213.6 kB to 23.2 kB (-89%), and server Worker JS from 3,121 kB to 1,660 kB (-47%).
  - 4. [MEDIUM] Route-split CSS & i18n catalogs — T1649 (@import guide.css in app.css -> 89.9 kB, +32 kB global) and T1665 (287 lines in app.css -> 85.2 kB, +27.4 kB global) would push global app.css to ~125 kB across all routes (including zero-JS /help). Fix: adopt T1645/T1663 route-head ?url CSS splitting for guide.css & audience.css (-60 kB global CSS), and split en.ts per route namespace (~75–85 kB projected once all 5 branches merge).
  - 5. [MEDIUM] CI npm caching & single-pass generate:rfds — add cache: 'npm' + cache-dependency-path: web/package-lock.json in web.yml (saves ~5–8s of 9s Install step, ~25–35% of job time) and deduplicate generate:rfds across typecheck/build/rfdsPlugin (~0.5s).
  - 6. [LOW-MED] Image payload optimization & ProductShot double-fetch — T1663 cosmos/kettle-crumb.webp (143.1 kB, 1280x720) + skerry-ferries.webp (72.0 kB) = 215.1 kB, and T1645 home/sister-call.webp (105.9 kB) + grandpa-laughing.webp (101.9 kB) = 207.8 kB; resizing/re-encoding to 2x display dimensions saves ~100–150 kB. Also <ProductShot isPriority /> renders two eager <img> tags (light + dark), double-fetching ~84 kB instead of ~42 kB on hero load.
- 2026-12-27T16:01Z checked: Measure web.yml CI step times and local build/check timings across recent runs
- 2026-12-27T16:01Z checked: Measure web/ bundle, chunk, font, and image payload sizes and identify top bottlenecks
- 2026-12-27T16:02Z checked: Record a ranked list of cuts with measurements and create follow-up tasks for any worth doing
- 2026-12-27T16:02Z done

## Result

Measured 31/31 green web.yml runs (median 29 s; npm ci takes 41% uncached, generate:rfds runs 3x) and client/server/font/image payloads across main and all 5 active preview branches. Identified eager @base-ui/react/drawer as the cause of the 506.1 kB Vite chunk warning (+65 to +76.5 kB minified on every route), hidden extra .woff2 font triggers (+35 to +237 kB), and 68% JS reduction waiting in T1669. Filed T2122 for the top ranked cuts.
