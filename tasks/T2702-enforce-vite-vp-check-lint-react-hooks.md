---
id: T2702
title: Enforce Vite+ (vp check) lint, React hooks rules, and formatting across root workspace (D567)
status: queued
owner: kit-coordinator
area: kit
created: 2026-12-30
updated: 2026-12-30T09:07Z
parent: T2696
---

## Goal

Add Vite+ (vp) formatting and linting in root vite.config.ts and enforce vp check in CI (D567, owner 2026-12-29):

- Formatter (oxfmt via vite.config.ts fmt): printWidth 80, bracketSpacing false, arrowParens 'avoid', trailingComma 'es5', sortImports { newlinesBetween: false }, sortTailwindcss { preserveWhitespace: true, functions: ['tiwi'] }, ignoring JSON/build/dist/.yarn/generated files.
- Linter (oxlint via vite.config.ts lint): categories { correctness: 'error' }, options { typeAware: true, typeCheck: true }, base rules: curly, eqeqeq, no-promise-executor-return, no-unused-vars (safe-fix imports, ignore ^_), typescript/no-explicit-any, typescript/no-misused-promises, typescript/switch-exhaustiveness-check.
- React override (**/*.{jsx,tsx}, **/hooks/**, **/use*.{js,jsx,ts,tsx}): plugins ['jsx-a11y', 'react'] with react/exhaustive-deps, react/globals, react/immutability, react/incompatible-library, react/no-unstable-nested-components, react/purity, react/refs, react/rules-of-hooks, react/set-state-in-effect, react/static-components (all 'error').
- Vitest override for test files: plugin ['vitest'], vitest/valid-expect 'error'.
- Fix existing violations across kit/, desktop/, apps/, and tools/ (coordinating with Apps where needed) and enforce vp check in CI.

## Done when

- [ ] Root vite.config.ts defines fmt and lint rules (including React rules-of-hooks/purity/immutability/refs/exhaustive-deps and tiwi class sorting)
- [ ] vp check passes with zero errors across the root workspace (kit/, desktop/, apps/, tools/)
- [ ] CI enforces vp check on every run

## Log

- 2026-12-30T03:27Z blocked: Waiting for T2696 (Yarn 4.19.0 + Vite+ base wiring)
- 2026-12-30T09:07Z unblocked: Yarn is on main (c0284a389b).
