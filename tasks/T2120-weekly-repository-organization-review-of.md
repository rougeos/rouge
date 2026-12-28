---
id: T2120
title: Weekly repository organization review of web/ and branding docs, week of 2026-12-27
status: done
owner: branding-weekly-org
area: branding
created: 2026-12-27
updated: 2026-12-27T16:02Z
---

## Goal

Scheduled weekly repository organization review for area branding (AGENTS.md coordinator responsibility).

Audit web/, web/docs/, specs/branding-plan.md, and specs/39-website.md (plus cross-branch integration surfaces across our active preview branches) for misplaced files, duplicated logic or CSS, oversized files, inconsistent naming or interfaces, and doc drift.

End in a ranked list of cleanup stages, landing safe behaviour-preserving stages only when branches in flight are not broken.

## Done when

- [x] Audit all tracked files under web/ and branding specs/docs and list ranked organization findings
- [x] Map a clean merge/integration order across active preview branches (T1645, T1649, T1663, T1665, T1669) so shared components and styles converge cleanly

## Log

- 2026-12-27T15:55Z started
- 2026-12-27T16:01Z Weekly organization audit (2026-12-27): audited all tracked files under web/ on main, branding specs/docs, and diffs across 5 active preview worktrees (plus 6 completed worktrees).
  - Ranked organization findings:
  - 1. [HIGH] Cross-branch duplication & divergence of shared primitives:
  - Transparent shot pipeline duplicated byte-for-byte across T1645, T1649, T1663: web/scripts/trim-window-shot.mjs (265L), web/src/components/productShot.tsx (105L), web/src/shots/manifest.ts (97L), 4 shots/en/*.webp, and @utility shot-window-shadow. Minor divergence in sync-shots.mjs: T1649/T1663 (300L) use os.tmpdir(); T1645 (301L) uses build/website-shots/trim- (prefer T1645 for cache hygiene).
  - Shared header/footer/chrome diverged across T1669, T1645, T1665: appearanceSwitch.tsx (60L) & siteArrow.tsx (57L) match on T1645/T1669, but siteHeader.tsx diverged (T1669 330L vs T1645 360L with obsidian scroll observer), siteFooter.tsx diverged 3 ways (T1669 195L, T1645 196L, T1665 198L 4-column grid), and app.css diverged 5 ways (conflicting site-frame 72rem vs 1120px, site-focus offset 3px vs -2px, .site-chrome scoping, plus T1665 carries stale --color-material from pre-de5dc6aef that will fail check:tokens on main).
  - brand.ts touched by T1663 (+cosmos) and T1665 (+AUDIENCES & footer For column); en.ts touched by all 5 branches (only T1663 extracted enProducts.ts); routeTree.gen.ts touched by T1663 & T1665 (regenerate cleanly on merge).
  - 2. [MEDIUM] Oversized files (>400 lines) & inconsistent folder/CSS organization:
  - Main: web/scripts/generate-rfds.mjs (905L -> 1,016L on T1669; split parser, markdown renderer, curation validator, codegen), web/dev/preview-app/main.mjs (697L), web/dev/test-preview-lifecycle.mjs (547L), web/dev/preview-app/shell.css (546L), web/src/styles/app.css (436L), web/src/routes/rfds/index.tsx (412L -> <400L on T1669).
  - Branches: cosmos.css (1,054L, T1663), home.css (893L, T1645), app.css (723L, T1665), booklet.tsx (655L, T1649), guidePage.tsx (561L, T1649), en.ts (404–458L), guide.css (437L, T1649).
  - Folder layout: 8 rfd*.tsx components live flat in web/src/components/ while every other feature uses a subfolder (help/, home/, guide/, product/cosmos/, audience/); move to components/rfds/.
  - CSS strategy: T1645/T1663 route-split CSS via ?url, whereas T1649 imports guide.css in app.css and T1665 appends 287L into app.css; standardize on route-scoped CSS.
  - Upcoming dead code: once T1645 & T1649 land, bentoCard.tsx (113L), bentoGrid.tsx (56L), and featureGroup.tsx (142L) = 311L have 0 callers.
  - 3. [MEDIUM] Documentation drift & stale worktrees:
  - web/README.md omits check:shots, test:help, shots:generate, check:rfds, preview-mac, web/docs/*, and /help zero-JS route.
  - specs/branding-plan.md lists superseded preview branches (t1645-home, t1669-rfds-v2, t1649-guide-v2, t1663-cosmos-v2 vs current v2/v3/v4), says 103 tokens (actual: 102) and 'Over 150 decision records' (actual: 370).
  - specs/39-website.md omits web/docs/pro-design-craft.md & agent-routing.md; unmanifested public/cosmos/ and public/home/ images lack a check:shots-style size/dimension gate.
  - 6 already-merged worktrees remain under build/worktrees/ (t1643, t1644, t1646, t1650, t1653, t1712; all clean, squash-merged).
  - 4. [CLEAN] Public-repo hygiene on main: 0 secrets, 0 local paths, 0 SkyDive, 0 localhost in web/src/, 0 banned claims. Branch checks: T1663 'macOS' is factual download selector (allowed); T1669 curated RFDs mention macOS/Liquid Glass in technical rationale (verify intent before merge); T1645 public/home/ untracked in active session; T1665 stale --color-material must be rebased.
  - Recommended conflict-minimizing merge order (as owner approves previews):
  - 1. T1669 (branding/t1669-rfds-v3) FIRST — lands redesigned SiteHeader/AppearanceSwitch/SiteArrow + check:rfds (wire into web.yml) + 68% JS reduction with zero brand.ts/routeTree/shots conflicts. (Ideally lazy-load mobile Drawer here or right after.)
  - 2. T1645 (branding/t1645-home-v2) SECOND — reconciles SiteHeader (obsidian tone), SiteFooter, and app.css (site-frame/site-focus/.site-chrome) once, AND lands the canonical transparent shot pipeline (trim-window-shot.mjs + T1645 sync-shots.mjs + productShot.tsx + 4 WebPs) for T1649/T1663.
  - 3. T1649 (branding/t1649-guide-v4) THIRD — rebase drops duplicate shot pipeline; extract guide.css out of app.css into route-scoped ?url; merge additive en.ts keys; remove dead bentoCard/bentoGrid/featureGroup (311L).
  - 4. T1663 (branding/t1663-cosmos-v4) FOURTH — rebase drops duplicate shot pipeline; already has modular enProducts.ts and route-scoped cosmos.css; lands brand.ts (cosmos), ProductShell, and regenerates routeTree.gen.ts.
  - 5. T1665 (branding/t1665-audience-pages) FIFTH — rebase fixes stale --color-material, extracts 287L audience CSS from app.css into route-scoped audience.css, merges 4-column footer + AUDIENCES in brand.ts, and regenerates routeTree.gen.ts.
- 2026-12-27T16:01Z checked: Audit all tracked files under web/ and branding specs/docs and list ranked organization findings
- 2026-12-27T16:01Z checked: Map a clean merge/integration order across active preview branches (T1645, T1649, T1663, T1665, T1669) so shared components and styles converge cleanly
- 2026-12-27T16:02Z done

## Result

Audited all tracked files under web/, branding docs, and all 5 active preview branches. Verified main public-repo hygiene (0 secrets, local paths, SkyDive, or banned claims), cataloged duplicated shot/header/CSS primitives and oversized files (>400 L), identified 311 lines of upcoming dead code (bentoCard, bentoGrid, featureGroup) and 6 squash-merged worktrees safe to prune, and recorded the conflict-minimizing merge order: T1669 -> T1645 -> T1649 -> T1663 -> T1665.
