---
date: 2026-12-26
area: branding
coordinator: branding-coordinator
---

# Branding, 2026-12-26

## In short

The public website foundation under `web/` is live on `main`: TanStack Start + Vite 8 + React 19 + Tailwind v4 + Tiwi + Base UI on Cloudflare Workers, 103 shared design tokens verified against `kit/design/theme.css`, one-click Electron live preview (`web/dev/preview-mac`), a 7.8 s reproducible Retina light/dark screenshot pipeline (`kit/apps/website-shots/`), and the zero-JS phone recovery route (`/help`, aligned with `D425` and `os-coordinator`'s final `A`–`E` codes).

After the owner's visual review of our first mockups, all three preview pages were redesigned from the ground up with Codex (`gpt-6.3-astra`, `xhigh`), Mobbin references, and pixel-by-pixel Electron visual audits across desktop and mobile in both light and dark modes. What most needs your attention is **Open Preview** on the three redesigned rounds (`T1649` `/guide`, `T1663` `/cosmos`, `T1669` `/rfds`) and the four alignment questions in your Tasks inbox.

## Landed on main

- **`web/` scaffold & isolated CI (`T1643`, `467a977d3`):** TanStack Start, Vite 8, React 19, Tailwind v4, Tiwi 4, and Wrangler 4, isolated outside root `package.json` workspaces with `.github/workflows/web.yml` passing in ~25–30 s.
- **Shared design tokens, light/dark shell & day-one localization (`T1644`, `48235bfe0`):** All 103 shared tokens ported from `kit/design/theme.css` and enforced by `npm run check:tokens`, self-hosted Inter/Fira Code variable fonts, SSR-safe appearance switching, Base UI + Tiwi wrappers, centralized brand config (`web/src/brand.ts`), and `web/src/i18n/`.
- **One-click web preview window (`T1650`, `5eb6b6016`):** `web/dev/preview-mac` with isolated Electron 45 host (`web/dev/preview-app/`), auto-closing Vite process group on close and `SIGKILL`, desktop/mobile presets, appearance toggles, and live Task Thread panel. Verified with lifecycle tests and end-to-end launch after Kit's `T1651` landed.
- **Public RFD portal foundation (`T1646`, `1de16ddf0`):** Build-time parser (`web/scripts/generate-rfds.mjs`) reading `decisions/D*.md` read-only, `/rfds` index and `/rfds/$id` reader, and `decisions/**` wired into `web.yml`.
- **Reproducible screenshot pipeline (`T1653`, `94c432b7d`, refreshed for Kit build 28 at `aac40fd59`):** `kit/apps/website-shots/` (`isListedInCanvas: false`, signed off by Kit and Apps) capturing real `Files` and `Preview` Retina 2× light/dark WebPs in ~7.8 s, zero-flash `<ProductShot />`, and `npm run check:shots` CI gate. Not yet verified for non-English locales (waits on Kit `T1655`).
- **Zero-JS phone recovery route (`/help`, `T1712`, `4702f45ec`, updated at `38a9714b8` and `7ecf678a6`):** Server-side `?code=` decoder covering all five finalized OS codes (`A`–`E`) and incomplete installation, native HTML GET form for hand-typed codes, zero logging and zero third-party loads. Verified with `test:help` (6/6), `curl` SSR checks, and live Electron renders with `javascript: false` at `390×844` and `1280×800` in light and dark modes.
- **Copy standard & decision range:** Published human copywriting and anti-slop guidelines (`web/docs/voice-and-copy.md`), updated [39-website.md](../../specs/39-website.md) and [branding-plan.md](../../specs/branding-plan.md), and reserved `D600`–`D699` / `Q600`–`Q699` with `os-coordinator` (`66d630fc3`).

## In progress

- **User Guide (`/guide`, `T1649`, branch `branding/t1649-guide-v2`, `507287377`, `web.yml` green):** Redesigned from scratch as an interactive field guide with topographic hero artwork, sticky frosted chapter bar, real Retina `Preview`/`Files` callout tour with zoom lightbox, and six live interactive demonstrations. Ready for owner review via Open Preview.
- **Standalone Cosmos sub-site (`T1663`, branch `branding/t1663-cosmos-v2`, `d2ea77da8`, `web.yml` green):** Redesigned in Apple WWDC 2022–2023 editorial style with reusable `ProductShell`, live Sidebar/Top-Tabs/Split-View interactive browser preview, highlights carousel, borderless visual stages, "And so much more." icon grid, and platform tabs. Ready for owner review via Open Preview (Stage 2 Apple ecosystem sub-site follows once Stage 1 is approved).
- **Curated Public RFD portal (`T1669`, branch `branding/t1669-rfds-v2`, `9fa7d4183`, `web.yml` green):** Redesigned as an architectural engineering journal with 18 curated external-audience RFDs (`decisions/` read-only), `npm run check:rfds` drift checks, isometric OS-layer masthead, Start Here shelf, searchable ledger, and monograph reader with 3-column At a Glance sheet and sticky On This Page rail. Ready for owner review via Open Preview.

## Decided

- Owner direction recorded in [39-website.md](../../specs/39-website.md) and `web/docs/voice-and-copy.md` (no new formal `D600+` decision records filed yet):
  - Stack: Cloudflare Workers + TanStack Start + Vite + React + Tailwind + Tiwi + Base UI.
  - Visual & editorial bar: Apple 2022–2023 WWDC OS preview craft (straightforward scrolling with delightful touches, no heavy 3D scroll-jacking), rich engaging User Guide without copying Olo's book 1:1, human copywriting with witty taglines and zero AI slop, day-one localization, and mobile responsiveness.
  - Curated external-audience RFDs, standalone product sub-sites (Cosmos + Apple ecosystem support), market-researched audience landing pages, and branded signature OS features.
- Coordinator choice: adopted Codex (`gpt-6.3-astra`, `xhigh`) + Mobbin MCP + mandatory full-viewport Electron light/dark pixel audits before posting any design round to Tasks.

## Waiting on the owner

- **`T1647`:** Cloudflare Worker deployment/preview target (non-blocking).
- **`T1657`:** Core selling points and 8 showcase pillars (gates the `T1645` Home page design round).
- **`T1665`:** Market-researched Wave 1 / Wave 2 audience landing page lineup (gaming/anti-cheat held pending OS `T1668`).
- **`T1675`:** Branded signature OS feature names and icon concepts shortlist.
- **Open Preview design rounds:** `T1649` (`/guide`), `T1663` (`/cosmos`), and `T1669` (`/rfds`).

## Problems and bottlenecks

- **Early mockup quality miss:** Our initial drafts of `T1649`, `T1663`, and `T1669` reused desktop-app typography scales and flat bordered cards, reading like a Vite starter template instead of Apple-caliber craft, and were posted without a full-page rendered pixel audit. Fixed by inspecting live reference sites + Mobbin sections visually, delegating the ground-up redesigns to Codex (`gpt-6.3-astra`, `xhigh`) with reference screenshots attached, and enforcing a mandatory desktop/mobile light/dark Electron visual gate before posting previews.
- **Shared `main` working tree contention:** Pushing from shared `main` hit non-fast-forward conflicts while other coordinators held dirty `tasks/` edits. Fixed by isolating all landing and board-sync pushes in clean detached worktrees under `build/worktrees/`.

## Next

- Iterate on and land `T1649` (`/guide`), `T1663` (`/cosmos`), and `T1669` (`/rfds`) as your preview feedback comes in, then start `T1663` Stage 2 (Apple ecosystem support sub-site).
- Once `T1657` is answered, kick off `T1645` (Home page `/` design round) using the same Codex + Mobbin + Electron visual-audit workflow.
- Once `T1665` and `T1675` are answered, build Wave 1 audience landing pages and coordinate branded feature icons with Kit and Apps.
