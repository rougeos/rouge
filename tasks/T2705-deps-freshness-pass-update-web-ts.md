---
id: T2705
title: Deps freshness pass: update web/ TS dependencies alongside T2697
status: done
owner: branding-coordinator
area: branding
created: 2026-12-30
updated: 2026-12-30T03:52Z
---

## Goal

Owner request (2026-12-29): update all TS/JS dependencies in web/package.json and web/dev/preview-app/package.json to latest compatible exact versions alongside T2697 (Yarn 4.19.0 + Vite+ 1.12.0), keeping zero install warnings and settings-notices.toml / web checks green.

## Done when

- [x] web/ and web/dev/preview-app/ dependencies are updated to latest compatible exact versions with zero install warnings
- [x] web build, typecheck, vp check, tests, and notices pass cleanly

## Log

- 2026-12-30T03:31Z started: Checking the two website manifests against the stable registry releases alongside T2697. Keeping the framework and preview design intact.
- 2026-12-30T03:31Z Four of the 19 existing direct dependencies have newer stable versions. Trying Inter 6.0.1, Cloudflare Vite plugin 2.2.3, Node declarations 26.6.12 and Electron 45.8.3. The other 15 already match.
- 2026-12-30T03:33Z Inter, the Cloudflare plugin and Node declarations installed without warnings. Yarn quarantines Electron 45.8.3 until 2026-12-31 00:15 UTC under its default 1,440-minute age gate. Keeping 45.8.2, the latest eligible release. No override.
- 2026-12-30T03:35Z The production build with Cloudflare Vite plugin 2.2.3 failed. It ignores wrangler.jsonc and requires cloudflare.config.ts with a different deployment tool. Preserving the owner’s Wrangler setup (T1647) on 1.72.4, the registry’s latest-1 release. Retesting with Inter 6.0.1 and Node declarations 26.6.12.
- 2026-12-30T03:41Z With Inter and the Node types updated, both immutable installs, the production Worker build, Vitest, token and screenshot checks, both type checks, Vite+ and the notice inventory all passed locally. Testing in CI alongside T2697.
- 2026-12-30T03:42Z checked: web/ and web/dev/preview-app/ dependencies are updated to latest compatible exact versions with zero install warnings
- 2026-12-30T03:44Z checked: web build, typecheck, vp check, tests, and notices pass cleanly
- 2026-12-30T03:44Z The final branch workflow on 69e5101ea8 passed on Linux and the Mac tests passed for local, hosted and external previews. Both installs completed without warnings.
- 2026-12-30T03:47Z Verified the merged main after a clean install. Both immutable installs, all six tests, the production Worker build, token and screenshot checks, both type checks and vp check passed. The notice inventory covers 54 entries, 71 license and notice files and 46 lockfiles.
  - Read six views from the production Worker at widths from 390 to 1280 pixels. The home, recognized and unknown recovery codes, two searches and D567 showed no browser errors or horizontal overflow.
- 2026-12-30T03:52Z The owner confirmed the default one-day Yarn minimum age on 2026-12-29. Both website installs keep it. The next Electron patch becomes eligible on 2026-12-31 at 00:15 UTC.
- 2026-12-30T03:52Z done

## Result

Updated Inter to 6.0.1 and Node declarations to 26.6.12 on main at b99cd4974a. Fifteen other direct dependencies already matched the latest stable releases.
Cloudflare Vite plugin 1.72.4 retains support for Wrangler. Electron 45.8.2 is the newest version allowed by the one-day install rule at review time. Both installs, web checks, production build and notice inventory passed.
