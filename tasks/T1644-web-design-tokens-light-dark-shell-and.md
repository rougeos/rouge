---
id: T1644
title: Web: design tokens, light/dark shell and brand config
status: done
owner: web shell agent
area: branding
created: 2026-12-26
updated: 2026-12-26T13:14Z
---

## Goal

Port the visual tokens from kit/design/tokens.md and kit/design/theme.css into web/ (Inter, Fira Code, neutral light and dark surfaces, hairlines, warm accent).

Build the base page shell (header, navigation, appearance switch, footer) and centralize brand name, tagline and domain strings in one config module so renaming under Q79 is a one-file change.

## Done when

- [x] Light and dark appearances match kit/design/tokens.md surfaces, ink and accent tokens
- [x] All brand name and domain strings come from one centralized config module
- [x] Checked by the branding coordinator and landed on main

## Log

- 2026-12-26T12:58Z assigned: web shell agent
- 2026-12-26T12:58Z started
- 2026-12-26T13:02Z owner update (2026-12-26): fully responsive and great on mobile, plus localization from day one; forwarded to web shell agent
- 2026-12-26T13:02Z Received owner update (2026-12-26):
  - Make shell, header mobile menu, touch targets, typography, and bento/feature primitives fully responsive down to 390px mobile viewports.
  - Add lightweight SSR-safe localization foundation in web/src/i18n/ (typed locales starting with en, t() lookup, LocaleContext setting <html lang>, URL locale prefix seam) and remove hardcoded English strings from shell, nav, footer, and routes.
- 2026-12-26T13:03Z owner update (2026-12-26): use @base-ui/react (Base UI) for interactive web primitives, wrapped with narrow typed interfaces and tiwi(BaseUI...) styling; forwarded to web shell agent
- 2026-12-26T13:04Z Received owner update (2026-12-26):
  - Adopt @base-ui/react as the base interactive primitive library in web/, wrapped with narrow readonly prop interfaces and styled via tiwi(BaseUIPrimitive) in the Style section.
- 2026-12-26T13:10Z checked: Light and dark appearances match kit/design/tokens.md surfaces, ink and accent tokens
- 2026-12-26T13:10Z checked: All brand name and domain strings come from one centralized config module
- 2026-12-26T13:10Z Pushed commit 95d5125da on branding/t1644-web-shell.
  - Ported 103 shared tokens from kit/design/theme.css (surfaces, fills, lines, ink, accent, inverse, status, syntax, radii, shadows, motion) with light-dark(), color-scheme, data-appearance override, and anti-flash head script; added npm run check:tokens and wired into web.yml.
  - Self-hosted Inter Variable and Fira Code Variable via @fontsource-variable/* (latin woff2: 46.6 kB Inter, 49.9 kB Inter italic, 34.6 kB Fira Code).
  - Centralized brand identity, domain, repo URL, and navigation structure in web/src/brand.ts; added SSR-safe localization foundation in web/src/i18n/ with <html lang> and URL prefix seam.
  - Built responsive SiteShell, SiteHeader (mobile Base UI Collapsible menu, 44px touch targets), AppearanceSwitch (Base UI ToggleGroup/Toggle), Button (Base UI Button), SiteFooter, and WWDC-era editorial primitives (SectionContainer, Eyebrow, BentoGrid, BentoCard, FeatureGroup/FeatureGroupItem).
  - Wired /, /guide, and /rfds routes; verified npm ci, check:tokens, typecheck, build, root lock-check.mjs, and HTTP 200 SSR HTML on /, /guide, /rfds, and /api/health via vite preview.
  - Waiting on web.yml CI run 51952365413.
- 2026-12-26T13:11Z CI web.yml run 51952365413 passed in 25s (Install 7s, Check tokens <1s, Typecheck 1s, Build 2s): https://github.com/rougeos/rouge/actions/runs/51952365413
- 2026-12-26T13:14Z checked: Checked by the branding coordinator and landed on main
- 2026-12-26T13:14Z Coordinator reviewed branding/t1644-web-shell (95d5125da), cherry-picked to main (48235bfe0), and independently verified from main:
  - npm ci --no-audit --no-fund, npm run check:tokens (103 shared tokens match kit/design/theme.css), npm run typecheck, npm run build (640 ms client / 482 ms SSR Worker)
  - node kit/tests/tools/lock-check.mjs intact (31 workspace packages)
  - Live vite preview on 127.0.0.1: GET /, /guide, /rfds, /api/health all returned HTTP 200
- 2026-12-26T13:14Z done

## Result

Landed on main in 48235bfe0: 103 shared tokens ported and checked against kit/design/theme.css, self-hosted Inter/Fira Code variable fonts, SSR-safe light/dark appearance switcher, Base UI + Tiwi interactive wrappers, mobile-first responsive shell, Apple 2022-2023 editorial layout primitives, centralized brand config, and SSR-safe day-one localization foundation.
