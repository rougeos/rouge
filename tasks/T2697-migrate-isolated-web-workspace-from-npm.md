---
id: T2697
title: Migrate isolated web/ workspace from npm to Yarn 4 (D567)
status: done
owner: branding-coordinator
area: branding
created: 2026-12-30
updated: 2026-12-30T03:55Z
---

## Goal

Migrate the isolated web/ TypeScript workspace from npm to Yarn 4 in node_modules mode per D567 (owner, 2026-12-29), keeping web/ strictly separate from the root workspace:

- Vendor Yarn 4 (4.19.0) under web/.yarn/releases/ with web/.yarnrc.yml setting yarnPath, nodeLinker: node-modules, defaultSemverRangePrefix: "", and enableScripts: false (explicit dependenciesMeta built: true only where needed, e.g. workerd/esbuild).
- Pin exact package versions (no ^ or ~) in web/package.json, add packageManager, replace web/package-lock.json with web/yarn.lock.
- Enforce a strict zero-warning yarn install --immutable check in .github/workflows/web.yml (fix root causes via packageExtensions/peerDependencies/pins; never silence with logFilters).
- Update web/dev/preview-mac and web/README.md to use yarn.

## Done when

- [x] web/ runs on its own isolated vendored Yarn 4 in nodeLinker: node-modules mode with exact fixed package versions and enableScripts: false
- [x] yarn install --immutable in web/ completes with zero warnings in CI (no logFilters suppression)
- [x] .github/workflows/web.yml, web/dev/preview-mac, and web/README.md use yarn and pass all web checks with web/package-lock.json removed

## Log

- 2026-12-30T03:21Z started: Migrating both isolated website projects, including the Tasks preview runtime. Checking the locked versions, notice inventory, install output and preview launcher against D567.
- 2026-12-30T03:23Z Owner (2026-12-29): use Yarn 4.19.0 (latest 4.19 release) instead of 4.18.1.
- 2026-12-30T03:24Z reworded the goal; it was:
  - Migrate the isolated web/ TypeScript workspace from npm to Yarn 4 in node_modules mode per D567 (owner, 2026-12-29), keeping web/ strictly separate from the root workspace:
  - Vendor Yarn 4 (4.18.1) under web/.yarn/releases/ with web/.yarnrc.yml setting yarnPath, nodeLinker: node-modules, defaultSemverRangePrefix: "", and enableScripts: false (explicit dependenciesMeta built: true only where needed, e.g. workerd/esbuild).
  - Pin exact package versions (no ^ or ~) in web/package.json, add packageManager, replace web/package-lock.json with web/yarn.lock.
  - Enforce a strict zero-warning yarn install --immutable check in .github/workflows/web.yml (fix root causes via packageExtensions/peerDependencies/pins; never silence with logFilters).
  - Update web/dev/preview-mac and web/README.md to use yarn.
- 2026-12-30T03:24Z The 4.19.0 release from Yarn matches the registry tarball byte for byte after verifying its integrity. Both manifests pin the original direct dependencies. The first site install warned about the build steps for esbuild and workerd. Only those two packages now opt into install scripts. The preview runtime needs no install scripts.
- 2026-12-30T03:27Z Owner (2026-12-29): also adopt Vite+ (vp, vite-plus) in isolated web/ — add web/.node-version, use vp with Yarn 4.19.0, port the same fmt + lint (including React hooks rules and tiwi sorting) into web/vite.config.ts, enforce vp check in .github/workflows/web.yml, and move web/ TS tests to Vitest where possible.
- 2026-12-30T03:27Z Yarn 4.19.0 installs both projects with zero warnings. Compared every registry package with the old lockfiles. All 329 site versions and all 13 preview versions remain. Yarn adds node-gyp and nine dependencies through its fsevents compatibility patch. Running the full checks from an empty node_modules now.
- 2026-12-30T03:31Z Both clean installs and the existing build, type, help, token and screenshot checks passed. Adding Node 26.15.1, Vite+ 1.12.0, the rules from T2702 and Vitest before running CI.
- 2026-12-30T03:34Z All six recovery-code cases now run in Vitest. The first static check found 49 errors in 66 JS and TS files. Fixing those, including menu reset on navigation, search state and preview event handlers.
- 2026-12-30T03:38Z Clean immutable installs passed and a synthetic Yarn warning failed the check as expected. Formatting changed the generated screenshot manifest’s embedded JSON. Restored that file from its generator output and excluded it with the other generated sources. All four screenshot assets, tokens, 6 tests, the production build, standalone and generated types and Vite+ check now pass on the Mac (65 hand-written files).
- 2026-12-30T03:38Z checked: web/ runs on its own isolated vendored Yarn 4 in nodeLinker: node-modules mode with exact fixed package versions and enableScripts: false
- 2026-12-30T03:39Z Branch 161cfee2e2 is on CI. The cold preview installed Electron in 2.2 seconds and fetched site dependencies in 15.9 seconds. Vite responded in 24.8 seconds. A timer change in the hidden test crossed the page boundary and failed. Corrected that test and rerunning the full launcher checks.
- 2026-12-30T03:41Z The headless Tasks lifecycle test now passes. It exercises real Vite and Electron, navigation, close, forced exit and process cleanup. The separate hosted-page test copied only dev/, so its fixture lacked the checked-in Yarn. Updated it to copy the same three tooling paths a checkout has.
- 2026-12-30T03:41Z checked: yarn install --immutable in web/ completes with zero warnings in CI (no logFilters suppression)
- 2026-12-30T03:42Z Web CI run 52672612198 passed every step including setup-vp, both immutable zero-warning installs, tests, lint, format, both type checks and the production build. Generated decision modules are byte-identical across the formatter pass. Sending the fixes for Mac preview tests through the same workflow.
- 2026-12-30T03:44Z Web CI run 52673068569 passed at 69e5101ea8 in 34 seconds, including both installs. On macOS the page, link and lifecycle tests passed. The isolated home smoke opened its reviewed route. Vite connected in 29.2 seconds and served the first request in 36.9 seconds, under the 120-second limit.
- 2026-12-30T03:44Z checked: .github/workflows/web.yml, web/dev/preview-mac, and web/README.md use yarn and pass all web checks with web/package-lock.json removed
- 2026-12-30T03:47Z Landed b99cd4974a on main. All five local review branches retain the original dependencies and design sources. From the new launcher on an isolated board, Vite served the home in 36.9 s, guide in 35.4 s, Cosmos in 30.9 s, developer page in 39.3 s and archive in 37.1 s. All five opened and closed.
  - Local heads only, T1645 d8348a48cd, T1649 87128fa194, T1663 54595d12c4, T1665 e0c3c10b9e, T1669 d627f783b9.
- 2026-12-30T03:49Z From a clean main checkout, site installation took 24.6 seconds and the isolated preview package took 1.6 seconds. The Tasks launchers's first Vite connection took 54.9 seconds and the first response took 63.7 seconds. The preview opened under T2388’s two-minute limit.
- 2026-12-30T03:50Z The main checkout passed the first launch, theme and navigation checks and close, but its second test launch hit a separate 60-second test timeout before the 120-second Vite limit. Mac load average was 59.4. Giving both test launches the same 180 seconds as the window plus 60 for setup. Production timeouts stay unchanged.
- 2026-12-30T03:52Z The test-only deadline change passed Vite+ locally and web CI 52674261444 at 4417c52b5e. Landed as 8f0095ad40 and started the full Mac lifecycle check from main.
- 2026-12-30T03:55Z Reran from main after 8f0095ad40. Both launches passed. Their first responses took 34.0 and 50.6 seconds. Normal close and forced exit removed the process groups and listeners. Task thread, guest isolation, navigation, appearance and Mac cache checks passed.
- 2026-12-30T03:55Z done

## Result

The site and Tasks preview runtime use their own Yarn lockfiles on main at b99cd4974a. CI checks both installs for warnings, runs Vitest and enforces Vite+ formatting, lint and type checks. All five design routes opened in off-screen previews.

The launcher test now allows time for setup and the full startup window. The final workflow passed on 4417c52b5e and the real two-launch test on main passed after 8f0095ad40.
