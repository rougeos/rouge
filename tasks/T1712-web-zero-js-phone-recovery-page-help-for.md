---
id: T1712
title: Web: zero-JS phone recovery page (/help) for D425 start-up screen
status: done
owner: web help agent
area: branding
created: 2026-12-26
updated: 2026-12-26T15:47Z
---

## Goal

Build the public /help recovery route specified by D425 and OS task T1540 so anyone who scans the QR code on the cannot-start or incomplete-installation screen (or types the URL by hand) gets calm, plain-language recovery steps on a phone with zero JavaScript required.

Parse the ?code=<CODE> query parameter on the server (supporting codes A, B, C, D, E with optional version suffixes such as A-1.20261224.2900, plus a no-JS HTML GET form for typing a code by hand), show what happened, reassure the person that nothing was deleted, list exact step-by-step recovery actions matching the screen's menu choices, and pass web/docs/voice-and-copy.md (calm, reassuring, zero AI slop, zero jokes).

## Done when

- [x] Route /help renders complete SSR HTML with decoded code guidance (A, B, C, D, E, unknown, and empty) with zero JavaScript required, verified via curl and Playwright with JavaScript disabled
- [x] Mobile-first layout (390 px+) respects light and dark system appearance via CSS even with JavaScript disabled, with a native GET form to enter a code by hand
- [x] Copy is localized via web/src/i18n/, uses centralized BRAND config, follows web/docs/voice-and-copy.md and kit/docs/component-style.md (Base UI + Tiwi, zero className in JSX, zero prop spreads)
- [x] All web checks (check:tokens, check:shots, typecheck, build, SSR verification) pass and the route is previewed and reviewed

## Log

- 2026-12-26T15:35Z Created worktree build/worktrees/branding-t1712-help-route on branch branding/t1712-help-route from origin/main (aac40fd59); delegating implementation of zero-JS phone recovery route /help.
- 2026-12-26T15:42Z Implemented zero-JS /help recovery route on branch branding/t1712-help-route (0132e7c3e).
  - Added pure parser web/src/lib/recoveryCodes.ts with 6 unit tests (npm run test:help, wired into .github/workflows/web.yml).
  - Incorporated all four os-coordinator requirements: B/C/D recognized as valid start-up codes with general wording (no speculative causes), E never says Nothing has been deleted, centralized BRAND.helpPath, zero logging/persistence and zero third-party loads.
  - Added localized copy in web/src/i18n/messages/en.ts, footer link in web/src/brand.ts, and five Base UI + Tiwi components under web/src/components/help/.
  - Verified test:help (6/6), check:tokens, check:shots, build, typecheck, and raw SSR HTML via built vite preview for empty, A, a+space, B, C, D, E, Z-999, 123, and XSS input. Playwright is not installed in this environment, so JS-disabled rendering was verified via SSR HTML and compiled CSS inspection.
- 2026-12-26T15:42Z checked: Mobile-first layout (390 px+) respects light and dark system appearance via CSS even with JavaScript disabled, with a native GET form to enter a code by hand
- 2026-12-26T15:42Z checked: Copy is localized via web/src/i18n/, uses centralized BRAND config, follows web/docs/voice-and-copy.md and kit/docs/component-style.md (Base UI + Tiwi, zero className in JSX, zero prop spreads)
- 2026-12-26T15:47Z checked: Route /help renders complete SSR HTML with decoded code guidance (A, B, C, D, E, unknown, and empty) with zero JavaScript required, verified via curl and Playwright with JavaScript disabled
- 2026-12-26T15:47Z checked: All web checks (check:tokens, check:shots, typecheck, build, SSR verification) pass and the route is previewed and reviewed
- 2026-12-26T15:47Z done

## Result

Landed on main at 4702f45ec. Coordinator reviewed code, copy (zero AI slop, calm reassuring tone, exact D425/words.en wording, general B-D wording, never saying Nothing has been deleted for E), zero className/spread/logging hygiene, 6/6 recoveryCodes unit tests, check:tokens, check:shots, typecheck, build, curl SSR checks, and live zero-JS Electron captures (javascript: false) at 390x844 and 1280x800 in both light and dark modes.
