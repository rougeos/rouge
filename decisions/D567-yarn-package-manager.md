---
id: D567
title: TypeScript workspaces use Vite+ (vp) over Yarn 4 in node_modules mode with exact versions, zero warnings, lint/format, and Vitest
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

# D567: TypeScript workspaces use Vite+ (vp) over Yarn 4 in node_modules mode with exact versions, zero warnings, lint/format, and Vitest

All TypeScript and JavaScript workspaces in this repository (the root workspace covering `kit/`, `desktop/`, `apps/`, and `tools/`, plus the isolated `web/` workspace) use **Vite+ (`vp`)** over **vendored Yarn 4 (`4.19.0`)** in `node_modules` mode (`nodeLinker: node-modules`), with exact fixed package versions, install scripts disabled by default, a strict zero-warning install rule, `.node-version`-managed Node on dev machines and CI, CI-enforced lint and formatting (`vp check`, including React hooks rules and `tiwi` class sorting), and Vitest (`vp test`) for TypeScript unit tests where possible.

**Status:** decided on 2026-12-29 by the owner.

## Context

The repository used `npm` workspaces with `package-lock.json` at the root (for `kit/`, `desktop/`, `apps/`, and `tools/`) and a separate isolated `npm` project under `web/`, with `tsc` and `node --test` but no unified JS/TS linter or formatter. Loose semver ranges (`^`/`~`), silent install warnings, and incomplete consistency checks allow lockfile and dependency drift across packages and CI environments.

## Options considered

1. **Stay on `npm` workspaces** with `npm ci`, `package-lock.json`, and `node --test`.
2. **Switch to plain Yarn 4** without Vite+ (`vp`), keeping `node --test` and no JS/TS linter/formatter.
3. **Switch to Vite+ (`vp`) over vendored Yarn 4 (`nodeLinker: node-modules`)** with fixed package versions, zero install warnings, `.node-version`, CI-enforced lint/format (`vp check`), and Vitest (`vp test`).

## Why

Owner (2026-12-29):

> Ok. I want to use yarn in node_modules mode, like the reference app does. With fixed package versions, and a 0 warning rule.
>
> (Reason is that yarn is the only one that actually re-ensure full consistency at every run).
>
> Actually yeah, I forgot about lint + format. Yeah let's go with vp. Pull [the reference app's] lint rules (particularly for react rule of hooks and such are important), and enforce lint+formatting checks in CI. Let's also manage node version through that on dev machines.
>
> And let's move TS tests to vitest where possible.

Specifically, each workspace uses:

- **Vendored Yarn 4 (`4.19.0`)** (`yarnPath` under `.yarn/releases/` and `packageManager` in `package.json`) with **`nodeLinker: node-modules`**.
- **Exact fixed versions** (`defaultSemverRangePrefix: ""` in `.yarnrc.yml`, no `^` or `~` in any `package.json`).
- **Install scripts off by default** (`enableScripts: false`), with explicit per-package opt-in via `dependenciesMeta` (`built: true`) only where a package genuinely requires a build/postinstall step.
- **Zero-warning install rule (CI-enforced):** `vp install --frozen-lockfile` / `yarn install --immutable` must complete with zero warnings. Root causes are fixed via `packageExtensions`, proper `peerDependencies`, or version pins — never silenced with `logFilters`.
- **Vite+ (`vp`, `vite-plus`) toolchain:** manages the pinned Node version via `.node-version` on dev machines and CI (`voidzero-dev/setup-vp`), runs cached per-package checks (`vp check`) enforcing Oxfmt (including `tiwi` Tailwind class sorting) and type-aware Oxlint (including React rules-of-hooks, purity, immutability, refs, exhaustive-deps, and `jsx-a11y`), and runs TypeScript unit tests on Vitest (`vp test`) where possible.
- **Offline OS image builds unchanged:** BuildStream offline image builds continue to use Rouge's from-source Node and zero-network scripts (such as `os/files/kit-launcher/node-modules.mjs`).

## What it costs

- Phased migration across the root workspace (`T2696`, `T2702`, `T2703`), the isolated `web/` workspace (`T2697`), and OS lockfile references (`T2698`), updating CI workflows, `notices.py`, `border.py`, `image-resolver.sh`, `lock-check.mjs`, dev scripts, and docs.
- One-time cleanup of existing lint and formatting violations before `vp check` gates CI.
- Every dependency addition or upgrade must fix any peer-dependency or resolution warnings cleanly before CI passes.
- Each workspace carries its pinned `.yarn/releases/yarn-*.cjs` release file, and dev machines/CI use `vp`.

## Supersedes and superseded by

None.

## Where the detail lives

- [The app framework](../specs/13-app-framework.md)
- Tasks T2696 (root Yarn 4 + Vite+ base), T2702 (root `vp check` lint/format), T2703 (root Vitest migration), T2697 (`web/`), and T2698 (OS offline lockfile alignment)
