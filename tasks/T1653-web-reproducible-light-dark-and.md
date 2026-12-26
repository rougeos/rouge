---
id: T1653
title: Web: reproducible light, dark and localized screenshot pipeline
status: done
owner: web shots agent
area: branding
created: 2026-12-26
updated: 2026-12-26T14:37Z
---

## Goal

Build a reproducible pipeline that generates website app and OS screenshots directly from real native components and first-party apps through kit-canvas, supporting light mode, dark mode and localization.

The owner asked (2026-12-26): "Also, this website will rely on many screenshots from the actuall apps/OS. I think we need to build a pipeline that easily lets us regenerate all these so that we can always track the latest design, easily support light/dark mode, easily location the screenshots with the site. With the canvas system we already have the base bricks for this, but you may have to work with the kit coordinator to give you the exact tools to manage your own canvas that will reference real apps/components with mocked data and the tooling to get images out of that."

Coordinate with kit-coordinator and apps-coordinator on where marketing *.canvas.tsx entries live, locale support in kit-canvas snapshot, and web asset optimization + typed manifest + <ProductShot /> Tiwi component in web/.

## Done when

- [x] Dedicated marketing canvas entries reference real apps/components over localized fake data (agreed with kit-coordinator and apps-coordinator)
- [x] Single command regenerates Retina 2x light and dark shots per locale into web/ with a typed manifest
- [x] web/ renders shots via a shared <ProductShot /> Tiwi component that follows light/dark appearance and locale with zero layout shift
- [x] Checked by the branding coordinator and landed on main

## Log

- 2026-12-26T13:02Z apps-coordinator (#11169) proposed tools/website-shots/entries/ at repo root (outside kit/, apps/ and web/, passed by absolute path to snapshot-mac)
  - First approved targets on main: Files (apps/files/src/files.tsx with faked useWindowState and useFolder, 1028x648, sunken) and Preview (apps/preview/src/preview.tsx with faked useDocument and deterministic in-memory pixels)
  - Hold Store, Settings and Onboarding shots until their reviews settle; waiting on kit-coordinator confirmation for folder and --locale in snapshot
- 2026-12-26T13:08Z kit-coordinator (#11185) confirmed snapshot tooling and workspace layout:
  - Entries should live in a workspace package (apps/website-shots/ or kit/apps/website-shots/, confirming preference with apps-coordinator) so @rouge-kit/* and real app screens resolve while keeping web/package.json clean.
  - Light/dark 2x rendering and JSON manifest summary already exist in kit-canvas snapshot and kit/apps/canvas/dev/snapshot-mac.
  - Filed T1654 (area kit, parent T1653) to opt the package out of default kit-canvas sidebar discovery.
  - Filed T1655 (area kit, parent T165) for --locale in kit-canvas snapshot once stage 4 translation catalogs land; pipeline will use <locale> in asset paths from day one with English first and English fallback.
- 2026-12-26T13:10Z apps-coordinator (#11194) prefers kit/apps/website-shots/ (alongside demo and prototypes, leaving apps/ strictly for shipped user apps), or tools/website-shots/ if Kit prefers keeping it under tools/ (added explicitly to root package.json workspaces with Kit agreement).
- 2026-12-26T13:16Z kit-coordinator (#11214) settled folder and opt-out contract:
  - Location: kit/apps/website-shots/ (beside demo and prototypes; apps/ stays strictly shipped user apps).
  - Sidebar opt-out (T1654, landing in build 27 today): set "isListedInCanvas": false inside package.json's "kit" block so entries only appear when targeted directly (kit-canvas snapshot kit/apps/website-shots).
  - Locale (T1655): build pipeline with <locale> in asset paths starting with en (falling back to en until stage 4 catalogs land).
- 2026-12-26T14:16Z started
- 2026-12-26T14:16Z Started reproducible screenshot pipeline on branding/t1653-shots-pipeline from main (49a01ff0a, which includes T1654 isListedInCanvas: false).
- 2026-12-26T14:26Z Created kit/apps/website-shots (@rouge-kit/website-shots, isListedInCanvas: false) with real Files and Preview entries, web/scripts/{generate,sync,check}-shots.mjs, and <ProductShot /> Tiwi component; waiting on first-time macOS native addon build in snapshot-mac (~5m).
- 2026-12-26T14:34Z checked: Dedicated marketing canvas entries reference real apps/components over localized fake data (agreed with kit-coordinator and apps-coordinator)
- 2026-12-26T14:34Z checked: Single command regenerates Retina 2x light and dark shots per locale into web/ with a typed manifest
- 2026-12-26T14:34Z checked: web/ renders shots via a shared <ProductShot /> Tiwi component that follows light/dark appearance and locale with zero layout shift
- 2026-12-26T14:34Z Implemented reproducible screenshot pipeline on branding/t1653-shots-pipeline (5ec825c58); web.yml run 51961822133 passed.
  - Added @rouge-kit/website-shots (kit/apps/website-shots/, isListedInCanvas: false) rendering real Files and Preview apps over locale-keyed <Fakes> fixtures; verified opt-out (findEntryFiles([kit]) leaks 0, direct target finds 2).
  - Added web/scripts/{generate,sync,check,image-dimensions}.mjs, web/src/shots/manifest.ts, and 2x Retina WebP shots under web/public/shots/en/ (files 40.3/40.6 KiB, preview 38.2/36.9 KiB); steady-state npm run shots:generate takes 7.8s.
  - Added zero-flash <ProductShot /> Tiwi component (web/src/components/productShot.tsx) with CSS light/dark switching and explicit dimensions; wired check:shots into .github/workflows/web.yml.
- 2026-12-26T14:35Z Coordinator visually inspected all 4 Retina 2x WebP shots on branding/t1653-shots-pipeline (5ec825c58, ~37-41 KiB each, crisp light/dark renders of real Files and Preview apps) and sent sign-off checks to kit-coordinator (workspace/tsconfig diff) and apps-coordinator (Files and Preview renders) before landing on main.
- 2026-12-26T14:36Z apps-coordinator (#11398) approved all four WebP renders on branding/t1653-shots-pipeline (5ec825c58) against current Files and Preview sources (will coordinate useStandardFolders fake after T658 and regeneration after T524; keep Store/Settings/Onboarding held). Waiting on kit-coordinator (#11393) workspace sign-off to land on main.
- 2026-12-26T14:37Z checked: Checked by the branding coordinator and landed on main
- 2026-12-26T14:37Z kit-coordinator (#11399) approved the kit/apps/website-shots/ workspace diff and asked to land with [skip ci] so build 28 keeps runner slots. Coordinator landed T1653 on main (94c432b7d) and verified on main:
  - lock-check.mjs: 32 workspace packages intact
  - npm test -w @rouge-kit/canvas: 24/24 pass
  - web/: check:shots (2 shots, 4 WebP assets across en), check:tokens (103 tokens), typecheck, and build all pass
- 2026-12-26T14:37Z done

## Result

Landed on main in 94c432b7d (with kit-coordinator and apps-coordinator sign-off): kit/apps/website-shots/ (isListedInCanvas: false) wrapping real Files and Preview screens, 7.8 s npm run shots:generate producing Retina 2x light/dark WebPs (~37-41 KiB each), typed manifest with locale fallback to en, zero-flash <ProductShot /> Tiwi component, and npm run check:shots CI gate.
