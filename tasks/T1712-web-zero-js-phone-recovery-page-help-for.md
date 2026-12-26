---
id: T1712
title: Web: zero-JS phone recovery page (/help) for D425 start-up screen
status: in-progress
owner: web help agent
area: branding
created: 2026-12-26
updated: 2026-12-26T15:35Z
---

## Goal

Build the public /help recovery route specified by D425 and OS task T1540 so anyone who scans the QR code on the cannot-start or incomplete-installation screen (or types the URL by hand) gets calm, plain-language recovery steps on a phone with zero JavaScript required.

Parse the ?code=<CODE> query parameter on the server (supporting codes A, B, C, D, E with optional version suffixes such as A-1.20261224.2900, plus a no-JS HTML GET form for typing a code by hand), show what happened, reassure the person that nothing was deleted, list exact step-by-step recovery actions matching the screen's menu choices, and pass web/docs/voice-and-copy.md (calm, reassuring, zero AI slop, zero jokes).

## Done when

- [ ] Route /help renders complete SSR HTML with decoded code guidance (A, B, C, D, E, unknown, and empty) with zero JavaScript required, verified via curl and Playwright with JavaScript disabled
- [ ] Mobile-first layout (390 px+) respects light and dark system appearance via CSS even with JavaScript disabled, with a native GET form to enter a code by hand
- [ ] Copy is localized via web/src/i18n/, uses centralized BRAND config, follows web/docs/voice-and-copy.md and kit/docs/component-style.md (Base UI + Tiwi, zero className in JSX, zero prop spreads)
- [ ] All web checks (check:tokens, check:shots, typecheck, build, SSR verification) pass and the route is previewed and reviewed

## Log

- 2026-12-26T15:35Z Created worktree build/worktrees/branding-t1712-help-route on branch branding/t1712-help-route from origin/main (aac40fd59); delegating implementation of zero-JS phone recovery route /help.
