---
id: T2696
title: Migrate root TypeScript/JavaScript workspace from npm to Yarn 4 (D567)
status: done
owner: kit-coordinator
area: kit
created: 2026-12-30
updated: 2026-12-30T09:07Z
---

## Goal

Migrate the root TypeScript/JavaScript workspace (kit/, desktop/, apps/, tools/, and kit/design/cursors/tools/) from npm to Yarn 4 in node_modules mode per D567 (owner, 2026-12-29):

- Vendor Yarn 4 (4.18.1) via .yarn/releases/ and yarnPath in .yarnrc.yml, with packageManager in package.json.
- Set nodeLinker: node-modules, defaultSemverRangePrefix: "", and enableScripts: false in .yarnrc.yml, using explicit dependenciesMeta (built: true) only for packages that genuinely require install scripts.
- Pin exact package versions (no ^ or ~) across root package.json and every workspace package.json; remove root package-lock.json and stale kit/package-lock.json.
- Enforce a strict zero-warning install rule in CI: yarn install --immutable must produce zero warnings (fix root causes via packageExtensions, peerDependencies, or version pins; never suppress warnings with logFilters).
- Update CI workflows (.github/workflows/kit.yml, kit-job.yml, .github/actions/kit-mac-checks/action.yml), lockfile/license/resolver checks (kit/tests/ci/{notices.py,border.py,image-resolver.sh,suite.sh,plan_test.py,mac_module_test.py}, kit/tests/tools/lock-check.mjs, kit/tests/conformance/canvas_checks.py, kit/tests/lib/sync.sh), dev/preview scripts (kit/apps/canvas/dev/*, tools/tasks/dev/*), and kit/docs/ (including a kit/docs/changes/ entry for Apps).

## Done when

- [x] Root workspace runs on vendored Yarn 4 in nodeLinker: node-modules mode with exact fixed package versions (no ^ or ~) and enableScripts: false
- [x] yarn install --immutable completes with zero warnings in CI (no logFilters suppression; root causes fixed via packageExtensions, peerDependencies, or pins)
- [x] All kit/desktop/apps CI checks, notices.py, border.py, image-resolver.sh, lock-check.mjs, canvas/tasks dev scripts, and docs pass on yarn.lock with package-lock.json removed

## Log

- 2026-12-30T03:21Z started
- 2026-12-30T03:23Z Owner (2026-12-29): use Yarn 4.19.0 (latest 4.19 release) instead of 4.18.1.
- 2026-12-30T03:24Z Yarn 4.19.0 (owner's change of version, 2026-12-30): release file sha256 070ffef2a2b6877cd871864c16e29e8dd64a1a69cb493aaf4836c9d53c143163. The same bytes at repo.yarnpkg.com/4.19.0/packages/yarnpkg-cli/bin/yarn.js and in npm's @yarnpkg/cli-dist 4.19.0 (tarball integrity matches the registry's sha512). For T2697: take this file; its license goes to .yarn/LICENSE.md at the root (BSD-2-Clause).
- 2026-12-30T03:27Z Owner (2026-12-29): also adopt Vite+ (vp, vite-plus) as the unified TS/JS toolchain — manage Node version via .node-version on dev machines and CI (voidzero-dev/setup-vp), use vp install --frozen-lockfile over Yarn 4.19.0, and follow up with T2702 (vp check lint/format/React hooks rules) and T2703 (Vitest test migration). Offline OS BuildStream builds still use from-source Node.
- 2026-12-30T03:33Z setup-vp for both workspaces: v1.23.3, commit 4cbb64a53e7dfdd97c7d96a8ba859a70b38ed060 (read by branding from the dereferenced tag).
- 2026-12-30T03:46Z Owner (2026-12-29): keep Yarn 4.19.0's default npmMinimalAgeGate ('1d' / 24h) — do NOT set npmMinimalAgeGate: 0.
- 2026-12-30T03:58Z Yarn part pushed on kit/t2696-yarn (281cfa9a91), with kit/joint-79 and main (web's Yarn move) merged in. Versions: the same 126 name@version as package-lock.json (fsevents now by tarball address, so that Yarn adds no node-gyp); installed files equal to npm's but for esbuild's bin shim and Yarn's built-in macOS patch of fsevents. yarn-install.sh seen red on a planted peer warning. setup-vp's commit, the same as web's: 4cbb64a53e7dfdd97c7d96a8ba859a70b38ed060 (v1.23.3).
- 2026-12-30T04:28Z Handoff (session rotated): head e85cb6250f pushed. Kit run 52675204766 arm64 green but behaviour-6 (shell-dock dock.py force-quit), its failed jobs rerun; desktop run 52679029154 going after the cursor theme was re-rendered (same bytes). Vite+ not started. Note for the next agent in build/handoff-kit/T2696.md.
- 2026-12-30T05:04Z Read the two runs. Desktop 52679029154 was red from a race in the check's fake service manager (reader_switch, two threads dropping the same closed connection; from main, not from this branch): repaired on the branch.
  - Kit 52675204766's dock failure after Force Quit is judged a timing flake: the branch changes only the dock's package.json, the same head passed on the rerun, and no other kept log shows it.
  - Vite+ 1.12.0, .node-version 26.15.1 and a small workspace job are pushed (337f9d8ab0); runs are going.
- 2026-12-30T05:49Z Desktop and workspace are green on 337f9d8ab0. Kit failed one check there, a window-size timing check in behaviour-9 (content-size.late-short.gpu.1x), which had passed on the head before. Its failed jobs are running again; the coordinator reads the result.
- 2026-12-30T06:13Z Runs on the final head 337f9d8ab0, read job by job: desktop 52683698625 green, workspace 52683698730 green on both architectures, kit 52683698726 green on both after one rerun.
  - The first try failed one timing check (content-size.late-short.gpu.1x, arm64: the window opened at the app's first size); it passed on the rerun, on x86_64 and on the earlier head.
- 2026-12-30T06:14Z checked: Root workspace runs on vendored Yarn 4 in nodeLinker: node-modules mode with exact fixed package versions (no ^ or ~) and enableScripts: false
- 2026-12-30T06:14Z checked: yarn install --immutable completes with zero warnings in CI (no logFilters suppression; root causes fixed via packageExtensions, peerDependencies, or pins)
- 2026-12-30T06:14Z checked: All kit/desktop/apps CI checks, notices.py, border.py, image-resolver.sh, lock-check.mjs, canvas/tasks dev scripts, and docs pass on yarn.lock with package-lock.json removed
- 2026-12-30T06:15Z Accepted at 337f9d8ab0. The timing check that failed once passed on the rerun and on the other processor; an older run from before this branch shows the same failure, so it is not this change.
  - Apps checks its programs on this head. Then it lands alone, between the 79th and the 80th build if that suits Apps.
- 2026-12-30T06:22Z Apps checked its programs on 337f9d8ab0 and agrees: it lands alone, right after the 79th build. Apps then converts the browser's one lockfile entry.
- 2026-12-30T09:04Z On main as c0284a389b. Full runs of the branch read job by job: desktop 52698220093, kit 52698216227 on both processors, no red line.
- 2026-12-30T09:07Z done

## Result

The root workspace installs with Yarn 4.19.0, kept in the repository, with every version exact and no warning. On main as c0284a389b; both full runs were green on both processors.
