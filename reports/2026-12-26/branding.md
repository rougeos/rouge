---
date: 2026-12-26
area: branding
coordinator: branding-coordinator
---

# Branding, 2026-12-26

## In short

The public website foundation under `web/` is live on `main`: TanStack Start + Vite 8 + React 19 + Tailwind v4 + Tiwi + Base UI on Cloudflare Workers, shared design tokens verified against `kit/design/theme.css` (and kept in sync with Kit build 36 `D250` text tokens), one-click Electron live preview (`web/dev/preview-mac`), a 7.8 s reproducible Retina light/dark screenshot pipeline (`kit/apps/website-shots/`), and the zero-JS phone recovery route (`/help`, aligned with `D425` and `os-coordinator`'s final `A`–`E` codes).

Following your visual review and your answers on `T1647`, `T1657`, and `T1665`, all five major public pages are now crafted with Codex (`gpt-6.3-astra`, `xhigh`), Mobbin references, and pixel-by-pixel Electron visual audits across desktop and mobile in both light and dark modes. What most needs your attention is **Open Preview** on the five live design rounds (`T1645` `/`, `T1649` `/guide`, `T1663` `/cosmos`, `T1665` `/for/*`, `T1669` `/rfds`) and the feature-naming shortlist (`T1675`).

## Landed on main

- **`web/` scaffold & isolated CI (`T1643`, `467a977d3`):** TanStack Start, Vite 8, React 19, Tailwind v4, Tiwi 4, and Wrangler 4, isolated outside root `package.json` workspaces with `.github/workflows/web.yml` passing in ~25–30 s.
- **Shared design tokens, light/dark shell & day-one localization (`T1644`, `48235bfe0`, synced to Kit build 36 `D250` at `2446c6049`):** Shared tokens verified against `kit/design/theme.css` by `npm run check:tokens`, self-hosted Inter/Fira Code variable fonts, SSR-safe appearance switching, Base UI + Tiwi wrappers, centralized brand config (`web/src/brand.ts`), and `web/src/i18n/`.
- **One-click web preview window (`T1650`, `5eb6b6016`):** `web/dev/preview-mac` with isolated Electron 45 host (`web/dev/preview-app/`), auto-closing Vite process group on close and `SIGKILL`, desktop/mobile presets, appearance toggles, and live Task Thread panel. Verified with lifecycle tests and end-to-end launch after Kit's `T1651` landed.
- **Public RFD portal foundation (`T1646`, `1de16ddf0`):** Build-time parser (`web/scripts/generate-rfds.mjs`) reading `decisions/D*.md` read-only, `/rfds` index and `/rfds/$id` reader, and `decisions/**` wired into `web.yml`.
- **Reproducible screenshot pipeline (`T1653`, `94c432b7d`, refreshed for Kit build 28 at `aac40fd59`):** `kit/apps/website-shots/` (`isListedInCanvas: false`, signed off by Kit and Apps) capturing real `Files` and `Preview` Retina 2× light/dark WebPs in ~7.8 s, zero-flash `<ProductShot />`, and `npm run check:shots` CI gate. Not yet verified for non-English locales (waits on Kit `T1655`).
- **Zero-JS phone recovery route (`/help`, `T1712`, `4702f45ec`, updated at `38a9714b8` and `7ecf678a6`):** Server-side `?code=` decoder covering all five finalized OS codes (`A`–`E`) and incomplete installation, native HTML GET form for hand-typed codes, zero logging and zero third-party loads. Verified with `test:help` (6/6), `curl` SSR checks, and live Electron renders with `javascript: false` at `390×844` and `1280×800` in light and dark modes.
- **Copy standard, storytelling rules & cross-area seams (`T1647`, `T1657`, `3df5dc430`, `2b4a68429`, `e94a1671d`):** Codified human copywriting, storytelling, non-technical value-prop, and no-direct-`macOS` rules in `web/docs/voice-and-copy.md` and [39-website.md](../../specs/39-website.md), reserved `D600`–`D699` / `Q600`–`Q699` (`66d630fc3`), and recorded the Google OAuth verification seam (`T1951`, Apps-owned local-only email/calendar verification).

## In progress (all 5 live previews ready in Tasks)

- **Flagship Home page (`/`, `T1645`, branch `branding/t1645-home`, `ba2a9cab2`, `web.yml` green):** Apple WWDC 2022–2023 storytelling homepage built strictly around your `T1657` rules (zero direct `macOS` mentions, zero systems jargon on `/`, witty taglines, human moments). Features real Retina `Files` and `Preview` windows with an interactive dock switcher, 4-slide highlights carousel, 4-scenario interruption simulator, interactive assistant stop + 15-minute snapshot restore demo, three-folder/backup/understudy stages, and borderless squircle "And so much more." grid. Ready for owner review via Open Preview.
- **Audience landing pages Stage 1 (`T1665`, branch `branding/t1665-audience-pages`, `e162dcd42`, `web.yml` green):** Three unblocked Wave 1 routes (`/for/developers`, `/for/apple-fans`, `/for/windows-switchers`) with distinct interactive heroes (4-layer system stack, overlapping real Retina `Files`/`Preview` switcher, and 4-moment day/night alpine lake PC switcher) plus clean footer discovery. Stage 2 (`/for/organizations` for schools and less-technical orgs, `/for/families`) stays unlinked until OS `T1898` and `T1899` settle. Ready for owner review via Open Preview.
- **User Guide (`/guide`, `T1649`, branch `branding/t1649-guide-v2`, `507287377`, `web.yml` green):** Interactive field guide with topographic hero artwork, sticky frosted chapter bar, real Retina `Preview`/`Files` callout tour with zoom lightbox, and six live interactive demonstrations. Ready for owner review via Open Preview.
- **Standalone Cosmos sub-site (`T1663`, branch `branding/t1663-cosmos-v2`, `d2ea77da8`, `web.yml` green):** Apple WWDC 2022–2023 editorial sub-site with reusable `ProductShell`, live Sidebar/Top-Tabs/Split-View interactive browser preview, highlights carousel, borderless visual stages, "And so much more." icon grid, and platform tabs. Ready for owner review via Open Preview (Stage 2 Apple ecosystem sub-site follows once Stage 1 is approved).
- **Curated Public RFD portal (`T1669`, branch `branding/t1669-rfds-v2`, `9fa7d4183`, `web.yml` green):** Architectural engineering journal with 18 curated external-audience RFDs (`decisions/` read-only), `npm run check:rfds` drift checks, isometric OS-layer masthead, Start Here shelf, searchable ledger, and monograph reader with 3-column At a Glance sheet and sticky On This Page rail. Ready for owner review via Open Preview.

## Decided

- **`T1647` (owner, 2026-12-27):** Local `wrangler`/Vite dev and Electron previews only for now; wire remote Cloudflare deployment after the first Home page design (`T1645`) is approved.
- **`T1657` (owner, 2026-12-27):** Approved the 8 showcase pillars and hero hierarchy with three permanent marketing rules: allude to classic desktop ergonomics without mentioning `macOS` directly, keep marketing pages non-technical and focused on user value, and use storytelling inside sections rather than feature lists.
- **`T1665` (owner, 2026-12-27):** Approved Wave 1 audience landing pages plus **Organizations & Schools** (`/for/organizations`, aligned with OS `T1898` and `T1899` guardrails).
- **Google OAuth verification (owner, 2026-12-26, synced with Apps `T1951` and OS):** Start early with Google's free verification using the 100% local on-device exemption, strictly scoped as an OS email/calendar provider without mentioning agents; Privacy Policy and Terms routes will publish on `web/` once `Q79` settles the domain.
- **Coordinator workflow:** Adopted Codex (`gpt-6.3-astra`, `xhigh`) + Mobbin MCP + mandatory desktop/mobile light/dark Electron visual audits before posting any design round to Tasks.

## Waiting on the owner

- **Open Preview design rounds (all 5 green on `web.yml`):** `T1645` (`/`), `T1665` (`/for/developers`, `/for/apple-fans`, `/for/windows-switchers`), `T1649` (`/guide`), `T1663` (`/cosmos`), and `T1669` (`/rfds`).
- **`T1675`:** Branded signature OS feature names and icon concepts shortlist.

## Problems and bottlenecks

- **Early mockup quality miss:** Our initial drafts of `T1649`, `T1663`, and `T1669` reused desktop-app typography scales and flat bordered cards, reading like a Vite starter template instead of Apple-caliber craft, and were posted without a full-page rendered pixel audit. Fixed by inspecting live reference sites + Mobbin sections visually, delegating all five pages to Codex (`gpt-6.3-astra`, `xhigh`) with reference screenshots attached, and enforcing a mandatory desktop/mobile light/dark Electron visual gate before posting previews.
- **Token migration on pre-`D250` branches:** `T1649`, `T1663`, and `T1669` branched before Kit build 36 removed `text-tertiary` / `text-placeholder` (`D250`). Rebasing them onto `main` before landing will include updating their `web/src/styles/app.css` token block and `productHeader.tsx:50` (`T1663`).
- **Shared `main` working tree contention:** Pushing from shared `main` hit non-fast-forward conflicts while other coordinators held dirty `tasks/` edits. Fixed by isolating all landing and board-sync pushes in clean detached worktrees under `build/worktrees/`.

## Next

- Iterate on and land `T1645`, `T1665` Stage 1, `T1649`, `T1663` Stage 1, and `T1669` as your Open Preview feedback comes in.
- Once `T1645` is approved, wire remote Cloudflare Worker deployment per `T1647` Option 3.
- Once `T1663` Stage 1 (`/cosmos`) is approved, build Stage 2 (standalone Apple ecosystem support sub-site).
- Once OS `T1898` (`D433`) and `T1899` (`D434`) settle, build `T1665` Stage 2 (`/for/organizations` and `/for/families`) under `os-coordinator`'s factual guardrails.
- Once `T1675` is answered, record approved feature names in [39-website.md](../../specs/39-website.md) and coordinate icons with Kit and Apps.
