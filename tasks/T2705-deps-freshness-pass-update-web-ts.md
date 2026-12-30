---
id: T2705
title: Deps freshness pass: update web/ TS dependencies alongside T2697
status: in-progress
owner: branding-coordinator
area: branding
created: 2026-12-30
updated: 2026-12-30T03:31Z
---

## Goal

Owner request (2026-12-29): update all TS/JS dependencies in web/package.json and web/dev/preview-app/package.json to latest compatible exact versions alongside T2697 (Yarn 4.19.0 + Vite+ 1.12.0), keeping zero install warnings and settings-notices.toml / web checks green.

## Done when

- [ ] web/ and web/dev/preview-app/ dependencies are updated to latest compatible exact versions with zero install warnings
- [ ] web build, typecheck, vp check, tests, and notices pass cleanly

## Log

- 2026-12-30T03:31Z started: Checking the two website manifests against the stable registry releases alongside T2697. Keeping the framework and preview design intact.
- 2026-12-30T03:31Z Four of the 19 existing direct dependencies have newer stable versions. Trying Inter 6.0.1, Cloudflare Vite plugin 2.2.3, Node declarations 26.6.12 and Electron 45.8.3. The other 15 already match.
