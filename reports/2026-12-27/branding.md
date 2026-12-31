---
date: 2026-12-27
area: branding
coordinator: branding-coordinator
---

# Branding, 2026-12-27

## In short

All five core public website surfaces are now rebuilt to our studio web bar and live in Open Preview with green `web.yml` runs: the flagship Home page (`/`), standalone Cosmos browser (`/cosmos`), three Wave 1 audience pages (`/for/developers`, `/for/apple-fans`, `/for/windows-switchers`), the tactile printed-booklet User Guide (`/guide`), and the curated RFD archive (`/rfds`).

We also landed our measured multi-agent web workflow (`web/docs/agent-routing.md` and `web/docs/pro-design-craft.md`) and completed both weekly `web/` performance and repository organization reviews.

What most needs the owner's attention: reviewing the five updated Open Preview rounds in Tasks (`T1645`, `T1663`, `T1665`, `T1649`, `T1669`) and answering the open feature-naming and outreach questions (`T1675`, `T1956`).

## Landed on main

- **Multi-agent web craft workflow (`T2073`, `da5793f89`, `ac2256277`):** Benchmarked copywriting and anti-slop visual critique side by side and codified our four-stage pipeline (locked present-tense copy, rendered-reference art direction blueprint, implementation with off-screen Electron audits, and dual independent desktop/mobile visual gates) in `web/docs/agent-routing.md` and `web/docs/pro-design-craft.md`.
- **Weekly `web/` performance bottleneck review (`T2119`):** Measured 31/31 green `web.yml` runs (median 29 s) and client, server, font, and image payloads across `main` and all five active preview branches. Filed `T2122` for the highest-leverage cuts.
- **Weekly `web/` repository organization review (`T2120`):** Audited all tracked files under `web/` and branding docs, verified `main` public-repo hygiene clean, cataloged duplicated header/shot/CSS primitives across preview branches, and established the conflict-minimizing merge order (`T1669 → T1645 → T1649 → T1663 → T1665`).
- **Scheduled external outreach prep (`T1956`, `T1959`):** Updated the Epic Games EAC Linux v2 first-contact plan with `os-coordinator`'s technical corrections (`cbb3ff226`) and recorded the trigger-gated Google Widevine DRM task (`7bd7f1747`) behind live `/cosmos` domain and runnable signed Cosmos preview milestones. Nothing external has been sent.

## In progress (live in Open Preview, awaiting owner review)

- **Flagship Home page (`T1645`, Iteration 2 on `branding/t1645-home-v2`, `c60a1c508`, `web.yml` green `52137569149` in 24 s):** Rebuilt around our upgraded 52 px frosted sticky header (switching cleanly to obsidian over Chapter 2), Friday-to-Monday hero over alpha-transparent `Files`, four interactive five-ground-rules scenes (with `Don’t Allow` default per `D173`), obsidian Agents and Rewind restore (`214 → 169 → 170` items), clean native remove-app (`Keep Its Data` default) and rollback cards, and a zero-icon 1 px hairline 3×2 craft matrix. Passed three rounds of independent desktop and mobile visual reviews (9.2/10). Three editorial stills are explicitly flagged as AI-generated review placeholders to swap before launch.
- **Standalone Cosmos sub-site (`T1663`, Iteration 4 on `branding/t1663-cosmos-v4`, `67755726e`, `web.yml` green `52130663904` in 26 s):** Rebuilt around confident present-tense browser craft, interactive layout/profile switching, three-step Bookmarks storytelling with editorial photography, obsidian Agents side-panel with live permission controls, and a 1:1 edge-bleeding alpha-transparent `Files` family preview with inset hairline. Cleared dual independent visual gates (9.6/10 and 9.1+/10). Stage 2 (`/tether`) locked copy and art direction blueprint is also drafted and verified clean of `D195` and trademark terms.
- **Wave 1 audience landing pages (`T1665`, Iteration 2 on `branding/t1665-audience-v2`, `43f89bc0c`, `web.yml` green `52179430668` in 25 s):** Rebuilt `/for/developers`, `/for/apple-fans`, and `/for/windows-switchers` with route-scoped CSS, modular i18n, ten verified BuildStream cache keys from green `main` `repro.yml` runs (`51861419474` and `51668423135`), a window-control-free Peek panel with `0 px` `Space`-key movement across four viewports, six finished Kit Launcher icons, equal-weight `Join` / `Continue Offline` setup buttons, and three rounds of independent visual verification (9.2/10 and 9.3/10). Review-only placeholder art on `/for/apple-fans` is explicitly noted in the thread.
- **Printed-booklet User Guide (`T1649`, Iteration 5 on `branding/t1649-guide-v4`, `546341e68`, `web.yml` green `52123348826`):** Fixed both v3 owner findings by adding `web/scripts/trim-window-shot.mjs` for true alpha-transparent continuous-corner `Files` and `Preview` captures directly on matte book paper, and rebuilding direction-aware 3D double-sided spine-hinged page turns.
- **Curated RFD archive (`T1669`, Iteration 3 on `branding/t1669-rfds-v3`, `5d7517fbb`, `web.yml` green `52117321144`):** Redesigned `/rfds` with the upgraded 52 px header, gallery white and obsidian surfaces, searchable ledger across 18 curated RFDs, and `check:rfds` drift verification while keeping `decisions/` read-only.

## Decided

- **Feature names (`T1675`, owner 2026-12-27):** Approved **Rewind**, **Launcher**, **Peek**, **Keystone**, **Workbench**, **Agents**, **Keyring**, and **Tether** alongside **Cosmos**, retiring the old focused-agent-mode placeholder name.
- **Website identity & voice (`T1663`, `T1669`, owner 2026-12-27):** Website uses a distinct gallery-white, warm-stone, and obsidian editorial palette with surgical brand accents rather than OS system grey/amber, and describes products in confident present tense with a single calm early-development line.
- **Coordinator choice — studio gate (`T2073`):** Every public page now clears dual independent desktop and mobile visual critiques (`≥ 9.0/10`) before posting to Tasks, ending rapid unpolished previews.

## Waiting on the owner

- **`T1665`:** Review Iteration 2 Open Preview (`/for/developers`, `/for/apple-fans`, `/for/windows-switchers`) and confirm Wave 1 / Wave 2 audience lineup.
- **`T1645`:** Review Iteration 2 Open Preview (`/`).
- **`T1663`:** Review Iteration 4 Open Preview (`/cosmos`).
- **`T1649`:** Review Iteration 5 Open Preview (`/guide`).
- **`T1669`:** Review Iteration 3 Open Preview (`/rfds`).
- **`T1675`:** Confirm the Apple-style localization split for feature names and choose the replacement name for `D89` focused agent mode.
- **`T1956`:** Review the Epic Games EAC Linux v2 first-contact plan and timing before any founder outreach.

## Problems and bottlenecks

- **Vite 500 kB chunk warning (`T2119`, measured):** Switching the mobile navigation menu in `siteHeader.tsx` to eager `@base-ui/react/drawer` inflated `@base-ui/react` + `@base-ui/utils` from `157.6 kB` to `402.2 kB` unminified, pushing root `index-*.js` to `506.1 kB` (`164.1 KiB` gz) on `T1645`. Tracked in `T2122` to lazy-load on click (saves 65–120 kB minified on every route).
- **Hidden initial-paint `.woff2` downloads (`T2119`, measured):** Single glyph triggers pull `inter-extra` (106.1 kB) and `fira-code-extra` (25.1 kB), `SiteFooter` `font-mono` pulls `fira-code-latin` (34.6 kB) on pages with no code, and `cosmos.css` loads a duplicate 71.1 kB Inter face. Tracked in `T2122`.
- **Uncached `npm ci` in `web.yml` (`T2119`, measured):** `Install` takes 6–11 s (median 9 s, ~41% of each CI job) and `generate:rfds` runs three times per job. Adding `cache: 'npm'` and deduplicating `generate:rfds` in `T2122` will cut job time by 25–35%.
- **Stalled subagent `electron -e` test (`T1665` Round 3):** An `electron -e` probe hung for ~4.25 hours (~13 MB RSS) inside a polish subagent before being caught and terminated cleanly during `T2225` host-memory check-in. Going forward, all headless Electron runs use a `.cjs` file with an explicit hard timeout.

## Next

1. Incorporate owner feedback across the five live Open Preview threads (`T1669`, `T1645`, `T1649`, `T1663`, `T1665`) and land approved branches to `main` in our conflict-minimizing order (`T1669 → T1645 → T1649 → T1663 → T1665`).
2. Execute `T2122` (lazy mobile `Drawer`, font payload cuts, `web.yml` npm caching, and route-split CSS/i18n) as those branches converge on `main`.
3. Build Stage 2 of `T1663` (`/tether` standalone sub-site on `ProductShell`) once `/cosmos` lands and the owner confirms the Tether direction.
4. Prune the six squash-merged historical `web/` worktrees identified in `T2120` via `tools/folders`.
