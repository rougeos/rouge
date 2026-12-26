---
id: T1643
title: Web: TanStack Start scaffold and Cloudflare Worker setup
status: in-progress
owner: web scaffold agent
area: branding
created: 2026-12-26
updated: 2026-12-26T12:49Z
---

## Goal

Set up the public website under web/ using TanStack Start, Vite, React, Tailwind v4 and Cloudflare Workers (wrangler).

Keep web/ isolated with its own package.json and lockfile so it does not touch the root npm workspace, kit lock-check, or OS/Kit CI runs.

Add a lightweight .github/workflows/web.yml workflow that checks typecheck and production Worker build on web/** changes only.

## Done when

- [ ] web/ builds a Cloudflare Worker bundle cleanly with TanStack Start, Vite and React
- [ ] Local dev server starts and serves a working root route with hot reload
- [ ] Root npm test and lock-check remain unaffected and .github/workflows/web.yml passes
- [ ] Checked by the branding coordinator and landed on main

## Log

- 2026-12-26T12:46Z started
- 2026-12-26T12:49Z owner stack update: cloudflare/tanstack start/vite/react/tailwind/tiwi; forwarded to web scaffold agent
