---
id: T2703
title: Migrate TypeScript unit tests to Vitest via Vite+ (D567)
status: queued
owner: kit-coordinator
area: kit
created: 2026-12-30
updated: 2026-12-30T09:07Z
parent: T2696
---

## Goal

Migrate TypeScript unit tests across the root workspace (kit/, desktop/, apps/, tools/) from node --test to Vitest via Vite+ (vp test / vite-plus) where possible per D567 (owner, 2026-12-29). Keep plain Node scripts/checks that must run standalone inside offline BuildStream OS sandboxes (such as os/files/kit-launcher/node-modules.mjs and lock/image-resolver checks) on plain Node.

## Done when

- [ ] Workspace TypeScript unit tests run via Vitest (vp test) wherever compatible
- [ ] Offline BuildStream / plain-Node checks remain zero-dependency and green
- [ ] CI runs Vitest suites cleanly on both Linux architectures and macOS

## Log

- 2026-12-30T03:27Z blocked: Waiting for T2696 (Yarn 4.19.0 + Vite+ base wiring)
- 2026-12-30T09:07Z unblocked: Yarn is on main (c0284a389b).
