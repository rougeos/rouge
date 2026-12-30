---
id: D567
title: TypeScript workspaces use Yarn 4 in node_modules mode with exact versions and zero warnings
status: decided
date: 2026-12-29
decided_by: owner
supersedes: []
superseded_by: []
refined_by: []
refines: []
specs:
  - specs/13-app-framework.md
---

# D567: TypeScript workspaces use Yarn 4 in node_modules mode with exact versions and zero warnings

All TypeScript and JavaScript workspaces in this repository (the root workspace covering `kit/`, `desktop/`, `apps/`, and `tools/`, plus the isolated `web/` workspace) use vendored Yarn 4 in `node_modules` mode (`nodeLinker: node-modules`), with exact fixed package versions, install scripts disabled by default, and a strict zero-warning install rule.

**Status:** decided on 2026-12-29 by the owner.

## Context

The repository used `npm` workspaces with `package-lock.json` at the root (for `kit/`, `desktop/`, `apps/`, and `tools/`) and a separate isolated `npm` project under `web/`. Over time, loose semver ranges (`^`/`~`), silent warnings during install, and incomplete consistency checks on installs allow lockfile and dependency drift across packages and CI environments.

## Options considered

1. **Stay on `npm` workspaces** with `npm ci` and `package-lock.json`.
2. **Switch to `pnpm` or `bun`.** Faster installs, but still does not re-verify full workspace/lockfile consistency on every run in the same way.
3. **Switch to Yarn 4 (`nodeLinker: node-modules`) with fixed package versions and a zero-warning rule.**

## Why

Owner (2026-12-29):

> Ok. I want to use yarn in node_modules mode, like the reference app does. With fixed package versions, and a 0 warning rule.
>
> (Reason is that yarn is the only one that actually re-ensure full consistency at every run).

Specifically, each workspace uses:

- **Vendored Yarn 4** (`yarnPath` under `.yarn/releases/` and `packageManager` in `package.json`) so every developer and CI runner executes the exact pinned package manager binary.
- **`nodeLinker: node-modules`** for full compatibility with Node, Rust native addons, BuildStream offline bundling, and tooling without Plug'n'Play shims.
- **Exact fixed versions** (`defaultSemverRangePrefix: ""` in `.yarnrc.yml`, no `^` or `~` in any `package.json`).
- **Install scripts off by default** (`enableScripts: false`), with explicit per-package opt-in via `dependenciesMeta` (`built: true`) only where a package genuinely requires a build/postinstall step.
- **Zero-warning install rule (CI-enforced):** `yarn install --immutable` must complete with zero warnings. Root causes are fixed via `packageExtensions`, proper `peerDependencies`, or version pins — never silenced with `logFilters`.

## What it costs

- One-time migration across the root workspace (`T2696`), the isolated `web/` workspace (`T2697`), and OS lockfile references (`T2698`), updating CI workflows, `notices.py`, `border.py`, `image-resolver.sh`, `lock-check.mjs`, dev scripts, and docs.
- Every dependency addition or upgrade must fix any peer-dependency or resolution warnings cleanly before CI passes.
- Each workspace carries its pinned `.yarn/releases/yarn-*.cjs` release file in the repository.

## Supersedes and superseded by

None.

## Where the detail lives

- [The app framework](../specs/13-app-framework.md)
- Tasks T2696 (root workspace), T2697 (`web/`), and T2698 (OS offline lockfile alignment)
