---
id: T2697
title: Migrate isolated web/ workspace from npm to Yarn 4 (D567)
status: in-progress
owner: branding-coordinator
area: branding
created: 2026-12-30
updated: 2026-12-30T03:21Z
---

## Goal

Migrate the isolated web/ TypeScript workspace from npm to Yarn 4 in node_modules mode per D567 (owner, 2026-12-29), keeping web/ strictly separate from the root workspace:

- Vendor Yarn 4 (4.18.1) under web/.yarn/releases/ with web/.yarnrc.yml setting yarnPath, nodeLinker: node-modules, defaultSemverRangePrefix: "", and enableScripts: false (explicit dependenciesMeta built: true only where needed, e.g. workerd/esbuild).
- Pin exact package versions (no ^ or ~) in web/package.json, add packageManager, replace web/package-lock.json with web/yarn.lock.
- Enforce a strict zero-warning yarn install --immutable check in .github/workflows/web.yml (fix root causes via packageExtensions/peerDependencies/pins; never silence with logFilters).
- Update web/dev/preview-mac and web/README.md to use yarn.

## Done when

- [ ] web/ runs on its own isolated vendored Yarn 4 in nodeLinker: node-modules mode with exact fixed package versions and enableScripts: false
- [ ] yarn install --immutable in web/ completes with zero warnings in CI (no logFilters suppression)
- [ ] .github/workflows/web.yml, web/dev/preview-mac, and web/README.md use yarn and pass all web checks with web/package-lock.json removed

## Log

- 2026-12-30T03:21Z started: Migrating both isolated website projects, including the Tasks preview runtime. Checking the locked versions, notice inventory, install output and preview launcher against D567.
