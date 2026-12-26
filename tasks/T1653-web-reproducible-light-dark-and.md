---
id: T1653
title: Web: reproducible light, dark and localized screenshot pipeline
status: queued
owner: unassigned
area: branding
created: 2026-12-26
updated: 2026-12-26T13:16Z
---

## Goal

Build a reproducible pipeline that generates website app and OS screenshots directly from real native components and first-party apps through kit-canvas, supporting light mode, dark mode and localization.

The owner asked (2026-12-26): "Also, this website will rely on many screenshots from the actuall apps/OS. I think we need to build a pipeline that easily lets us regenerate all these so that we can always track the latest design, easily support light/dark mode, easily location the screenshots with the site. With the canvas system we already have the base bricks for this, but you may have to work with the kit coordinator to give you the exact tools to manage your own canvas that will reference real apps/components with mocked data and the tooling to get images out of that."

Coordinate with kit-coordinator and apps-coordinator on where marketing *.canvas.tsx entries live, locale support in kit-canvas snapshot, and web asset optimization + typed manifest + <ProductShot /> Tiwi component in web/.

## Done when

- [ ] Dedicated marketing canvas entries reference real apps/components over localized fake data (agreed with kit-coordinator and apps-coordinator)
- [ ] Single command regenerates Retina 2x light and dark shots per locale into web/ with a typed manifest
- [ ] web/ renders shots via a shared <ProductShot /> Tiwi component that follows light/dark appearance and locale with zero layout shift
- [ ] Checked by the branding coordinator and landed on main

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
