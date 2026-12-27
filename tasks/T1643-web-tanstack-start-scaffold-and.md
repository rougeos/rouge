---
id: T1643
title: Web: TanStack Start scaffold and Cloudflare Worker setup
status: done
owner: web scaffold agent
area: branding
created: 2026-12-26
updated: 2026-12-26T12:58Z
---

## Goal

Set up the public website under web/ using TanStack Start, Vite, React, Tailwind v4 and Cloudflare Workers (wrangler).

Keep web/ isolated with its own package.json and lockfile so it does not touch the root npm workspace, kit lock-check, or OS/Kit CI runs.

Add a lightweight .github/workflows/web.yml workflow that checks typecheck and production Worker build on web/** changes only.

## Done when

- [x] web/ builds a Cloudflare Worker bundle cleanly with TanStack Start, Vite and React
- [x] Local dev server starts and serves a working root route with hot reload
- [x] Root npm test and lock-check remain unaffected and .github/workflows/web.yml passes
- [x] Checked by the branding coordinator and landed on main

## Log

- 2026-12-26T12:46Z started
- 2026-12-26T12:49Z owner stack update: cloudflare/tanstack start/vite/react/tailwind/tiwi; forwarded to web scaffold agent
- 2026-12-26T12:50Z Updated web stack per owner direction: added tiwi from npm alongside TanStack Start, Vite, React, Tailwind v4, and Cloudflare Workers.
- 2026-12-26T12:54Z Scaffolded web/ with TanStack Start, Vite 8, React 19, Tailwind v4, Tiwi 4, and Cloudflare Workers (@cloudflare/vite-plugin 1.x + wrangler 4).
  - Verified clean npm ci, npm run typecheck, npm run build (5.42s wall; 1022.1 KiB Worker JS excl. sourcemaps, 392K client), dev + preview SSR on / and JSON on /api/health, and root lock-check.mjs (31 workspace packages).
  - Pushed branch branding/t1643-web-scaffold with .github/workflows/web.yml.
- 2026-12-26T12:54Z checked: web/ builds a Cloudflare Worker bundle cleanly with TanStack Start, Vite and React
- 2026-12-26T12:54Z checked: Local dev server starts and serves a working root route with hot reload
- 2026-12-26T12:55Z CI workflow .github/workflows/web.yml passed on branding/t1643-web-scaffold (run 51950583339, commit 953e5053e, 25s on ubuntu-24.04 / Node 24).
- 2026-12-26T12:55Z checked: Root npm test and lock-check remain unaffected and .github/workflows/web.yml passes
- 2026-12-26T12:58Z checked: Checked by the branding coordinator and landed on main
- 2026-12-26T12:58Z done

## Result

Landed on main in 467a977d3.

Built standalone web/ app with TanStack Start, Vite 8, React 19, Tailwind v4, Tiwi 4 and Cloudflare Workers (wrangler), plus isolated .github/workflows/web.yml (green in 25 s on run 51950583339).

Verified on main after landing: npm ci, tsc --noEmit, vite build (990 ms client, 842 ms SSR Worker) and root lock-check.mjs (31 workspace packages) all pass. Live wrangler deploy waits on T1647.
