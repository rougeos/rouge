---
id: T1647
title: Web: Cloudflare Worker deployment target and preview workflow
status: done
owner: branding coordinator
area: branding
created: 2026-12-26
updated: 2026-12-27T03:31Z
---

## Goal

Settle how the Cloudflare Worker for web/ is deployed for staging previews and production so CI and preview rounds use the right target.

Local development and build verification do not wait on this answer.

## Choice

How should we deploy the public website Cloudflare Worker for previews and early iteration?

Local dev and CI build checks (T1643) are already starting without waiting on this.

1. Local dev + Cloudflare workers.dev preview URLs on push/manual deploy, no custom domain yet
2. Deploy straight to a staging subdomain (for example preview.rougeos.com) with GitHub Actions secrets
3. Local wrangler dev only for now; wire Cloudflare deployment later when the first home page design is approved

Lean: 1

## Answer

- 2026-12-27T03:31Z option 3: Local wrangler dev only for now; wire Cloudflare deployment later when the first home page design is approved

## Done when

- [x] Owner chooses the Cloudflare Worker deployment target and preview flow
- [x] wrangler config and optional CI deploy hook match the chosen setup

## Log

- 2026-12-26T12:45Z asked: How should we deploy the public website Cloudflare Worker for previews and early iteration? Local dev and CI build checks (T1643) are already starting without waiting on this. (1: Local dev + Cloudflare workers.dev preview URLs on push/manual deploy, no custom domain yet; 2: Deploy straight to a staging subdomain (for example preview.rougeos.com) with GitHub Actions secrets; 3: Local wrangler dev only for now; wire Cloudflare deployment later when the first home page design is approved)
- 2026-12-27T03:31Z answered: option 3 (Local wrangler dev only for now; wire Cloudflare deployment later when the first home page design is approved)
- 2026-12-27T03:31Z checked: Owner chooses the Cloudflare Worker deployment target and preview flow
- 2026-12-27T03:31Z checked: wrangler config and optional CI deploy hook match the chosen setup
- 2026-12-27T03:31Z done

## Result

Owner chose option 3 (2026-12-27): local wrangler/Vite dev and Electron preview only for now; wire remote Cloudflare deployment after the first home page design (T1645) is approved. Current web/wrangler.jsonc and .github/workflows/web.yml already match (build-only CI, no remote deploy); recorded in specs/39-website.md and specs/branding-plan.md.
